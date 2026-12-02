# Build from the repository root:
#   docker build -f apps/server/Dockerfile -t household-server .
FROM rust:1-slim-bookworm AS build
# Cargo reads every workspace manifest, including the desktop app's git
# dependencies, so git is needed even though only the server is built.
RUN apt-get update && apt-get install -y --no-install-recommends git ca-certificates
WORKDIR /src
COPY . .
RUN cargo build --release --locked -p server

FROM debian:bookworm-slim
RUN useradd --system --no-create-home app
COPY --from=build /src/target/release/server /usr/local/bin/server
USER app
ENV SERVER_HOST=0.0.0.0 SERVER_PORT=8080
EXPOSE 8080
HEALTHCHECK --interval=10s --timeout=3s CMD ["server", "--health-check"]
# Requests in progress finish on SIGTERM.
STOPSIGNAL SIGTERM
# The migrations are part of the binary and run before the server starts. With
# several instances, run `server migrate --force` from one of them only.
ENTRYPOINT ["sh", "-c", "server migrate --force && exec server"]
