#!/bin/sh
set -eu

VAULT_ADDR="${VAULT_ADDR:-http://vault:8200}"
DB_HOST="${DB_HOST:-postgresql}"
DB_PORT="${DB_PORT:-5432}"

ROLE_ID="$(cat /vault-creds/role_id)"
SECRET_ID="$(cat /vault-creds/secret_id)"

# Login AppRole (réessaie tant que Vault ne répond pas)
until TOKEN="$(printf '{"role_id":"%s","secret_id":"%s"}' "$ROLE_ID" "$SECRET_ID" \
    | curl -sf -X POST -d @- "$VAULT_ADDR/v1/auth/approle/login" \
    | jq -er '.auth.client_token')"; do
  echo "Vault indisponible ou login refusé, nouvel essai..." >&2
  sleep 2
done

# Lecture du secret PostgreSQL (KV v2 : les champs sont sous .data.data)
SECRET="$(curl -sf -H "X-Vault-Token: $TOKEN" \
    "$VAULT_ADDR/v1/secret/data/dessin_rapide/postgres")"

DB_USER="$(printf '%s' "$SECRET" | jq -er '.data.data.user')"
DB_PASS="$(printf '%s' "$SECRET" | jq -er '.data.data.password')"
DB_NAME="$(printf '%s' "$SECRET" | jq -er '.data.data.db')"

export DATABASE_URL="postgres://${DB_USER}:${DB_PASS}@${DB_HOST}:${DB_PORT}/${DB_NAME}"
unset TOKEN ROLE_ID SECRET_ID SECRET DB_PASS

exec "$@"
