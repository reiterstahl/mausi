# Entorno para compilar Mouser hacia Windows desde Linux.
FROM rust:1-trixie@sha256:d8efef4176c256ac3b3a94cb964ce570e37906df5a818b4e8a0993a886b5932f
RUN apt-get update && apt-get install -y --no-install-recommends gcc-mingw-w64-x86-64 nsis \
    && rm -rf /var/lib/apt/lists/*
RUN rustup target add x86_64-pc-windows-gnu && rustup component add clippy rustfmt
ENV CARGO_HOME=/cache/cargo CARGO_TARGET_DIR=/src/target/windows
WORKDIR /src
