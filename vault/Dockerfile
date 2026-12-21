FROM docker.io/hashicorp/vault:2.2.2
USER root
RUN mkdir -p /vault/data /keys /creds /pg-creds \
    && chown -R vault:vault /vault/data /keys /creds /pg-creds
USER vault
COPY conf/conf.hcl /vault/config/conf.hcl
CMD ["vault", "server", "-config=/vault/config/conf.hcl"]
