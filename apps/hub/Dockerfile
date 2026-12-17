# Build from the repository root:
#   docker build -f apps/hub/Dockerfile -t household-hub .
FROM node:24-slim AS frontend
WORKDIR /app
COPY apps/hub/package.json apps/hub/package-lock.json ./
RUN npm ci
COPY apps/hub/vite.config.ts apps/hub/tsconfig.json ./
COPY apps/hub/resources ./resources
RUN npm run build

FROM rust:1-slim-bookworm AS build
WORKDIR /src
COPY . .
RUN cargo build --release --locked -p hub

FROM debian:bookworm-slim
# HTTPS to the household servers for their domain checks needs the system's CA certificates.
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --no-create-home app
# The Hub reads its pages and built frontend from the directory it starts in.
WORKDIR /srv/hub
COPY --from=build /src/target/release/hub /usr/local/bin/hub
COPY --from=build /src/apps/hub/resources/views ./resources/views
COPY --from=frontend /app/public ./public
RUN mkdir -p storage/app storage/logs && chown -R app storage
USER app
ENV SERVER_HOST=0.0.0.0 SERVER_PORT=8090
EXPOSE 8090
HEALTHCHECK --interval=10s --timeout=3s CMD ["hub", "--health-check"]
STOPSIGNAL SIGTERM
# The migrations are part of the binary and run before the Hub starts.
# APP_KEY comes from the environment: `hub key:generate --show` makes one.
ENTRYPOINT ["sh", "-c", "hub migrate --force && exec hub"]
