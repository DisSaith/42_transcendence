FROM docker.io/owasp/modsecurity-crs:nginx
RUN openssl req -x509 -nodes -newkey rsa:2048 -days 365 -keyout /etc/nginx/conf/dessin_rapide.key -out /etc/nginx/conf/dessin_rapide.crt -subj "/CN=localhost" -addext "subjectAltName=DNS:localhost"
COPY REQUEST-900-EXCLUSION-RULES-BEFORE-CRS.conf /etc/modsecurity.d/owasp-crs/rules/REQUEST-900-EXCLUSION-RULES-BEFORE-CRS.conf
