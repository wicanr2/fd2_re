# fd2-rust-web：Rust 改寫的網頁版（wasm32-unknown-unknown）建置映像（R7，docs/goal/119）。
# 以 fd2-rust 為底（Rust 1.99.1、wasm32-unknown-unknown 目標已裝），多裝 wasm-bindgen 命令列工具。
# 命令列工具的版本要等於 remake-rs/Cargo.lock 的 wasm-bindgen（0.2.130），否則 wasm 與膠水 JS 的介面對不上。
# 建置（需要網路下載 crate）：
#   docker build -f tools/docker/fd2-rust-web.Dockerfile -t fd2-rust-web:1.99.1-r1 tools/docker
FROM fd2-rust:1.99.1-r3
ARG WASM_BINDGEN_VERSION=0.2.130
RUN cargo install --locked --version "=${WASM_BINDGEN_VERSION}" wasm-bindgen-cli \
    && rm -rf /usr/local/cargo/registry /usr/local/cargo/git \
    && wasm-bindgen --version
ENV CARGO_TERM_COLOR=never
WORKDIR /src
