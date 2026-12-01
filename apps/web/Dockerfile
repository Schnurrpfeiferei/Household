# syntax=docker/dockerfile:1
# The web app behind nginx, which also forwards the API to a host named
# `server`. Build from the repository root:
#   docker build -f apps/web/Dockerfile -t household-web .
FROM rust:1-slim-bookworm AS wasm
# Cargo reads every workspace manifest, including the desktop app's git
# dependencies, so git is needed even though only the web core is built.
RUN apt-get update && apt-get install -y --no-install-recommends git ca-certificates
WORKDIR /src
COPY . .
RUN cargo xtask wasm --release

FROM node:24-slim AS bundle
WORKDIR /web
COPY apps/web/package.json apps/web/package-lock.json ./
RUN npm ci
COPY apps/web ./
COPY --from=wasm /src/apps/web/src/pkg ./src/pkg
COPY --from=wasm /src/apps/web/src/generated ./src/generated
COPY --from=wasm /src/apps/web/public ./public
RUN npm run build

FROM nginx:1.29-alpine
COPY --from=bundle /web/dist /usr/share/nginx/html
COPY <<"EOF" /etc/nginx/conf.d/default.conf
server {
    listen 80;
    root /usr/share/nginx/html;

    # The server counts one proxy hop (PROXY_HOPS in compose.yaml) and reads
    # the client address nginx appends here.
    proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;

    location /api/ {
        proxy_pass http://server:8080;
        # A 5 MB profile picture in base64, with room to spare.
        client_max_body_size 8m;
    }
    location = /health {
        proxy_pass http://server:8080;
    }
    location = /ws {
        proxy_pass http://server:8080;
        proxy_http_version 1.1;
        proxy_set_header Upgrade $http_upgrade;
        proxy_set_header Connection "upgrade";
        # Longer than the server's own 90 s idle timeout.
        proxy_read_timeout 120s;
    }
    location / {
        try_files $uri /index.html;
    }
}
EOF
