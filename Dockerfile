# One image serves the API and the built web app. Cloud Run sets PORT.
# docs/en/van-hanh/2026/10/2026-10-17-deploy-gcp.md shows how to build and run it on Google Cloud.

FROM node:26-slim AS build
WORKDIR /app
RUN npm install --global pnpm@12.10.0
COPY . .
RUN pnpm install --frozen-lockfile \
 && pnpm --filter @monsport/web build \
 && pnpm --filter @monsport/api build

FROM rust:1.100-slim-bookworm AS rust-build
WORKDIR /src
COPY apps/api-rs/Cargo.toml apps/api-rs/Cargo.lock ./
COPY apps/api-rs/src ./src
RUN cargo build --release --locked

FROM node:26-slim
# The Prisma schema engine for `migrate deploy` needs OpenSSL.
RUN apt-get update \
 && apt-get install --yes --no-install-recommends openssl ca-certificates \
 && rm -rf /var/lib/apt/lists/*
ENV NODE_ENV=production WEB_DIST=/app/apps/web/dist PORT=8080 RUST_HOST=0.0.0.0 RUST_POOL_MAX=6 RUST_HEALTH_POOL_MAX=2
COPY --from=build /app /app
COPY --from=rust-build /src/target/release/monsport-api /app/bin/monsport-api
WORKDIR /app/apps/api
USER node
EXPOSE 8080
# Migrations run in dist/migrate.js when pending before Rust starts. Prisma takes an advisory lock; if it fails, the container exits and Cloud Run restarts it.
CMD ["sh", "-c", "node dist/migrate.js && exec /app/bin/monsport-api"]
