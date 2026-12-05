# fd2-rust-mingw — Rust 版 Windows x86_64（x86_64-pc-windows-gnu）本機建置映像（docs/goal/119 R7）。
# 以 fd2-rust:1.99.1-r3 為基礎，加 mingw-w64 連結器、Wine＋Xvfb（空白目錄執行封裝自我檢查）與 PE 檢查工具。
# Rust 的 Windows runtime 載入 bcryptprimitives.dll；trixie 的 Wine 10 有，bookworm 的 Wine 8.0 沒有，所以基底必須是 trixie。
# 建置：docker build -f tools/docker/fd2-rust-mingw.Dockerfile -t fd2-rust-mingw:1.99.1-r1 tools/docker
FROM fd2-rust:1.99.1-r3
RUN apt-get update -qq && apt-get install -y -qq --no-install-recommends \
        gcc-mingw-w64-x86-64-posix g++-mingw-w64-x86-64-posix binutils-mingw-w64-x86-64 wine wine64 zip \
    && rm -rf /var/lib/apt/lists/* \
    && update-alternatives --set x86_64-w64-mingw32-gcc /usr/bin/x86_64-w64-mingw32-gcc-posix \
    && update-alternatives --set x86_64-w64-mingw32-g++ /usr/bin/x86_64-w64-mingw32-g++-posix
RUN rustup target add x86_64-pc-windows-gnu
WORKDIR /src
