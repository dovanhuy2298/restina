# Usage: docker build --output=dist .
FROM rust:1-slim AS build
RUN apt-get update \
 && apt-get install -y --no-install-recommends gcc-mingw-w64-x86-64 \
 && rm -rf /var/lib/apt/lists/* \
 && rustup target add x86_64-pc-windows-gnu
WORKDIR /app
COPY Cargo.toml Cargo.lock build.rs ./
COPY assets ./assets
COPY src ./src
RUN cargo test --lib --locked \
 && cargo build --release --locked --target x86_64-pc-windows-gnu

FROM scratch
COPY --from=build /app/target/x86_64-pc-windows-gnu/release/restina.exe /
