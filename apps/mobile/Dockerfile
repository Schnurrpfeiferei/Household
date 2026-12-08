# syntax=docker/dockerfile:1
# The mobile app's web build behind nginx, which also forwards the API to a
# host named `server`. Build from the repository root:
#   docker build -f apps/mobile/Dockerfile -t household-web .
FROM oven/bun:1 AS bundle
WORKDIR /app
COPY apps/mobile/package.json apps/mobile/bun.lock ./
RUN bun install --frozen-lockfile
COPY apps/mobile ./
RUN bunx expo export --platform web

FROM nginx:1.29-alpine
COPY --from=bundle /app/dist /usr/share/nginx/html
COPY <<"EOF2" /etc/nginx/conf.d/default.conf
server {
    listen 80;
    root /usr/share/nginx/html;

    # The server trusts this proxy (TRUSTED_PROXIES in compose.yaml) and reads
    # the client address nginx appends here.
    proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
    # The server checks the host against APP_URL, so it must see the one the
    # browser used, not `server:8080`.
    proxy_set_header Host $host;

    location /api/ {
        proxy_pass http://server:8080;
        # A 5 MB profile picture in base64, with room to spare.
        client_max_body_size 8m;
    }
    # The admin dashboard is a page of the server itself, with its own assets.
    location /admin {
        proxy_pass http://server:8080;
    }
    location /build/ {
        proxy_pass http://server:8080;
    }
    location = /health {
        proxy_pass http://server:8080;
    }
    # Invite links such as /join#token and /invite#token open the app.
    location / {
        try_files $uri /index.html;
    }
}
EOF2
