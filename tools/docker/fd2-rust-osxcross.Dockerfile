# fd2-rust-osxcross — Rust 版 macOS（x86_64、arm64）本機交叉建置映像（docs/goal/119 R7）。
# 以 fd2-rust:1.99.1-r3 為基礎，加 osxcross（SDK 15.5，預編工具鏈 crazymax/osxcross:15.5-debian）與兩個 Apple Rust 目標。
# Apple SDK 只在這個本機映像內使用；映像與 SDK 不得推送、匯出或隨任何交付物散布。
# 預編工具鏈以 trixie 建置，需要 glibc 2.38；fd2-rust 基底是 trixie（glibc 2.41）。
# 建置：docker build -f tools/docker/fd2-rust-osxcross.Dockerfile -t fd2-rust-osxcross:1.99.1-sdk15.5-r1 tools/docker
FROM crazymax/osxcross:15.5-debian AS osxcross

FROM fd2-rust:1.99.1-r3
RUN apt-get update -qq && apt-get install -y -qq --no-install-recommends \
        llvm python3-pil zip libssl-dev liblzma-dev libxml2-dev zlib1g-dev \
    && rm -rf /var/lib/apt/lists/*
COPY --from=osxcross /osxcross /osxcross
# ld64 依賴 /osxcross/lib 的 libxar；少了這行連結時只報 unable to execute command。
RUN echo /osxcross/lib > /etc/ld.so.conf.d/osxcross.conf && ldconfig
RUN rustup target add x86_64-apple-darwin aarch64-apple-darwin
ENV PATH="/osxcross/bin:${PATH}"
WORKDIR /src
