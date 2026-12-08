# One image serves the API and the built web app. Cloud Run sets PORT.
# docs/en/van-hanh/2026/10/2026-10-17-deploy-gcp.md shows how to build and run it on Google Cloud.

FROM node:26-slim AS build
WORKDIR /app
RUN npm install --global pnpm@12.3.4
COPY . .
RUN pnpm install --frozen-lockfile \
 && pnpm --filter @monsport/web build \
 && pnpm --filter @monsport/mobile build \
 && pnpm --filter @monsport/api build

FROM rust:1.100-slim-bookworm AS rust-build
WORKDIR /src
COPY apps/api-rs/Cargo.toml apps/api-rs/Cargo.lock ./
COPY apps/api-rs/src ./src
RUN cargo build --release --locked

# Standalone stage used only to measure Rust alone via --target.
FROM debian:bookworm-slim AS rust-standalone
COPY --from=rust-build /src/target/release/monsport-api /usr/local/bin/
COPY --from=build /app/apps/web/dist /app/web
COPY --from=build /app/apps/mobile/dist /app/mobile
ENV NODE_ENV=production RUST_HOST=0.0.0.0 RUST_PORT=8080
USER nobody
EXPOSE 8080
CMD ["/usr/local/bin/monsport-api"]

FROM node:26-slim
# The Prisma schema engine for `migrate deploy` needs OpenSSL.
RUN apt-get update \
 && apt-get install --yes --no-install-recommends openssl ca-certificates \
 && rm -rf /var/lib/apt/lists/*
ENV NODE_ENV=production WEB_DIST=/app/apps/web/dist MOBILE_DIST=/app/apps/mobile/dist PORT=8080 RUST_BIN=/app/bin/monsport-api
COPY --from=build /app /app
COPY --from=rust-build /src/target/release/monsport-api /app/bin/monsport-api
WORKDIR /app/apps/api
USER node
EXPOSE 8080
# Migrations run before the server starts. Prisma takes an advisory lock. An instance that waits too long for it fails, and Cloud Run starts it again.
CMD ["sh", "-c", "node_modules/.bin/prisma migrate deploy && exec node dist/main.js"]
