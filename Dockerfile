# One image serves the API and the built web app. Cloud Run sets PORT.
# docs/en/van-hanh/2026/10/2026-10-17-deploy-gcp.md shows how to build and run it on Google Cloud.

FROM node:26-slim AS web-build
WORKDIR /app
RUN npm install --global pnpm@12.10.0
COPY . .
RUN pnpm install --frozen-lockfile --filter @monsport/web... \
 && pnpm --filter @monsport/web build

FROM rust:1.100-slim-bookworm AS rust-build
WORKDIR /src
COPY apps/api-rs/Cargo.toml apps/api-rs/Cargo.lock ./
RUN mkdir -p src/bin \
 && : > src/lib.rs \
 && printf 'fn main() {}\n' > src/main.rs \
 && printf 'fn main() {}\n' > src/bin/seed.rs \
 && cargo build --release --locked --bin monsport-api --bin seed \
 && cargo clean --release -p monsport-api \
 && rm -rf src target/release/monsport-api target/release/seed
COPY apps/api-rs/migrations ./migrations
COPY apps/api-rs/src ./src
RUN cargo build --release --locked --bin monsport-api --bin seed

FROM debian:bookworm-slim
RUN apt-get update \
 && apt-get install --yes --no-install-recommends ca-certificates \
 && rm -rf /var/lib/apt/lists/* \
 && groupadd --system --gid 1001 monsport \
 && useradd --system --uid 1001 --gid monsport --no-create-home monsport
ENV NODE_ENV=production WEB_DIST=/app/apps/web/dist PORT=8080 RUST_POOL_MAX=6 RUST_HEALTH_POOL_MAX=2 PATH="/app/bin:${PATH}"
WORKDIR /app
COPY --from=web-build /app/apps/web/dist /app/apps/web/dist
COPY --from=rust-build /src/target/release/monsport-api /app/bin/monsport-api
COPY --from=rust-build /src/target/release/seed /app/bin/seed
USER monsport
EXPOSE 8080
CMD ["sh", "-c", "monsport-api migrate && exec monsport-api serve"]
