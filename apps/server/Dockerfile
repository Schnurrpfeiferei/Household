# Build from the repository root:
#   docker build -f apps/server/Dockerfile -t household-server .
FROM node:24-slim AS frontend
WORKDIR /app
COPY apps/server/package.json apps/server/package-lock.json ./
RUN npm ci
COPY apps/server/vite.config.ts apps/server/tsconfig.json ./
COPY apps/server/resources ./resources
RUN npm run build

FROM rust:1-slim-bookworm AS build
WORKDIR /src
COPY . .
RUN cargo build --release --locked -p server

FROM debian:bookworm-slim
# HTTPS to recipe sites and to the AI provider needs the system's CA certificates.
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --no-create-home app
# The server reads its pages and built frontend from the directory it starts in.
WORKDIR /srv/household
COPY --from=build /src/target/release/server /usr/local/bin/server
COPY --from=build /src/apps/server/resources/views ./resources/views
COPY --from=frontend /app/public ./public
RUN mkdir -p storage/app storage/logs /data/documents && chown -R app storage /data/documents
USER app
ENV SERVER_HOST=0.0.0.0 SERVER_PORT=8080
EXPOSE 8080
HEALTHCHECK --interval=10s --timeout=3s CMD ["server", "--health-check"]
# Requests in progress finish on SIGTERM.
STOPSIGNAL SIGTERM
# The migrations are part of the binary and run before the server starts. With
# several instances, run `server migrate --force` from one of them only.
# APP_KEY comes from the environment: `server key:generate --show` makes one.
ENTRYPOINT ["sh", "-c", "server migrate --force && exec server"]
