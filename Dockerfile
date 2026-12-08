# syntax=docker/dockerfile:1
FROM node:22-bookworm-slim AS desktop-build
WORKDIR /src/desktop
COPY desktop/package.json desktop/package-lock.json ./
RUN npm ci
COPY desktop/ ./
COPY scripts/local-config.mjs scripts/local-ports.json /src/scripts/
RUN npm run build

FROM rust:1.99-bookworm AS backend-build
RUN apt-get update && apt-get install -y --no-install-recommends pkg-config libssl-dev libsqlite3-dev \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /src
COPY backend/ backend/
# 編譯時 include_str! 會讀取 Repo 的規格與預設埠號。
COPY docs/api/openapi.json docs/api/openapi.json
COPY scripts/local-ports.json scripts/local-ports.json
WORKDIR /src/backend
RUN cargo build --release --locked --bin pocketpos

FROM debian:bookworm-slim AS backend
RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates libssl3 libsqlite3-0 libstdc++6 curl sqlite3 \
    && rm -rf /var/lib/apt/lists/* \
    && groupadd --gid 10001 pocketpos \
    && useradd --uid 10001 --gid 10001 --no-create-home pocketpos \
    && mkdir -p /data /app/backend/storage/app /app/backend/storage/framework /app/backend/storage/logs \
    && chown -R 10001:10001 /data /app/backend/storage
WORKDIR /app/backend
COPY --from=backend-build /src/backend/target/release/pocketpos /usr/local/bin/pocketpos
COPY deploy/entrypoint.sh /usr/local/bin/pocketpos-entrypoint
ENV APP_ENV=production APP_DEBUG=false LOG_CHANNEL=stderr \
    DATABASE_URL=sqlite:///data/database.sqlite?mode=rwc
USER 10001:10001
EXPOSE 8080
# 後端只接受 APP_URL 的主機名稱，健康檢查需帶相同 Host，否則回 400。
HEALTHCHECK --interval=30s --timeout=5s --start-period=20s --retries=3 \
    CMD ["/bin/sh", "-c", "host=${APP_URL#*://}; host=${host%%/*}; curl --fail --silent --output /dev/null -H \"Host: $host\" http://127.0.0.1:8080/api/version || exit 1"]
ENTRYPOINT ["/bin/sh", "/usr/local/bin/pocketpos-entrypoint"]
CMD ["serve", "--host", "0.0.0.0", "--port", "8080"]

FROM caddy:2-alpine AS web
COPY --from=desktop-build /src/desktop/dist /srv
COPY deploy/Caddyfile /etc/caddy/Caddyfile
ENV XDG_CONFIG_HOME=/tmp/caddy-config XDG_DATA_HOME=/tmp/caddy-data
USER 10001:10001
EXPOSE 8080
# 只檢查 Caddy 本身與靜態檔；後端健康由 app 容器負責（代理到後端需正式 Host）。
HEALTHCHECK --interval=30s --timeout=5s --start-period=10s --retries=3 \
    CMD wget -q -O /dev/null http://127.0.0.1:8080/ || exit 1
