#!/bin/sh
set -eu

export VAULT_ADDR="http://vault:8200"
KEYS=/keys/init.txt
CREDS=/creds
PGDIR=/pg-creds

rm -f "$CREDS/ready"

until vault status >/dev/null 2>&1 || [ $? -eq 2 ]; do sleep 2; done

is_init()   { vault status 2>/dev/null | awk '/^Initialized/ {print $2}'; }
is_sealed() { vault status 2>/dev/null | awk '/^Sealed/ {print $2}'; }

if [ "$(is_init)" = "false" ]; then
  umask 077
  vault operator init -key-shares=1 -key-threshold=1 > "$KEYS"
elif [ ! -f "$KEYS" ]; then
  echo "Vault initialisé mais $KEYS absent : lancer 'make fclean'." >&2
  exit 1
fi

unseal() {
  if [ "$(is_sealed)" = "true" ]; then
    vault operator unseal "$(awk '/^Unseal Key 1:/ {print $NF}' "$KEYS")" >/dev/null
  fi
}
unseal

VAULT_TOKEN="$(awk '/^Initial Root Token:/ {print $NF}' "$KEYS")"
export VAULT_TOKEN
until vault token lookup >/dev/null 2>&1; do sleep 1; done

vault secrets list | grep -q '^secret/' || vault secrets enable -path=secret kv-v2
vault auth list    | grep -q '^approle/' || vault auth enable approle

vault policy write backend - <<'EOF'
path "secret/data/dessin_rapide/*" {
  capabilities = ["read"]
}
EOF

vault write auth/approle/role/backend token_policies=backend token_ttl=1h token_max_ttl=4h

if ! vault kv get secret/dessin_rapide/postgres >/dev/null 2>&1; then
  PG_PASSWORD="$(tr -dc 'A-Za-z0-9' < /dev/urandom | head -c 32)"
  vault kv put secret/dessin_rapide/postgres \
    user="$POSTGRES_USER" password="$PG_PASSWORD" db="$POSTGRES_DB" >/dev/null
fi
vault kv get -field=password secret/dessin_rapide/postgres > "$PGDIR/password"
chmod 644 "$PGDIR/password"

vault read -field=role_id auth/approle/role/backend/role-id > "$CREDS/role_id"
vault write -f -field=secret_id auth/approle/role/backend/secret-id > "$CREDS/secret_id"
chmod 644 "$CREDS/role_id" "$CREDS/secret_id"
touch "$CREDS/ready"
echo "Vault prêt"

while true; do sleep 10; unseal || true; done
