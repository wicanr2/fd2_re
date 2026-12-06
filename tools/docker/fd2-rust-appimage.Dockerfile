# fd2-rust-appimage — Rust 版 Linux x86_64 AppImage 打包映像（docs/goal/119 R7）。
# 以 fd2-rust:1.99.1-r3 為基礎（Rust、Bevy 的 Linux 相依、Mesa lavapipe、Xvfb 已備），再加 AppImage 工具。
# 工具只在映像建置階段下載並驗證雜湊（與 remake/packaging/Dockerfile.appimage 同一組版本與雜湊）；
# 正式封包命令關閉網路。
# 內附的 libudev 取自 Debian 12（bookworm，下方第一個階段）：Debian 13 的 libudev 與它帶進來的 libcap 需要 glibc 2.38，
# Debian 12 的 libudev 只要 2.34、也不連結 libcap，整包的最低 glibc 因此回到執行檔本身的 2.35（Ubuntu 22.04、Debian 12）。
# 使用者 2026-12-06 決定支援 Debian 12 與 Ubuntu 22.04。inner-appimage.sh 讓 linuxdeploy 從 /opt/fd2-oldlibs 取 libudev，
# release.py system-licenses 依 manifest.json 核對原檔雜湊、以 build ID 認出 AppDir 那一份，並附這個套件版本的授權文字。
# 建置：docker build -f tools/docker/fd2-rust-appimage.Dockerfile -t fd2-rust-appimage:1.99.1-r2 tools/docker
FROM debian:bookworm@sha256:1d04200c2ece1d4d75a2a6f8e11ebce7d86a2ae28b34bb2c9cbb3ee9f4953e75 AS bookworm-libs
RUN set -eu; mkdir -p /opt/fd2-oldlibs; \
    lib=$(readlink -f /usr/lib/x86_64-linux-gnu/libudev.so.1); \
    cp "$lib" /opt/fd2-oldlibs/libudev.so.1; \
    cp /usr/share/doc/libudev1/copyright /opt/fd2-oldlibs/libudev1-copyright; \
    version=$(dpkg-query -W -f='${Version}' libudev1); \
    sha=$(sha256sum /opt/fd2-oldlibs/libudev.so.1 | cut -d' ' -f1); \
    printf '{"libudev.so.1": {"package": "libudev1", "version": "%s", "distribution": "Debian 12 (bookworm)", "source_file": "%s", "sha256": "%s", "copyright": "libudev1-copyright"}}\n' \
      "$version" "$lib" "$sha" > /opt/fd2-oldlibs/manifest.json; \
    cat /opt/fd2-oldlibs/manifest.json

FROM fd2-rust:1.99.1-r3

ARG LINUXDEPLOY_SHA256=c20cd71e3a4e3b80c3483cef793cda3f4e990aca14014d23c544ca3ce1270b4d
ARG APPIMAGETOOL_SHA256=ed4ce84f0d9caff66f50bcca6ff6f35aae54ce8135408b3fa33abfc3cb384eb0
ARG APPIMAGE_RUNTIME_SHA256=2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d
ARG LINUXDEPLOY_URL=https://github.com/linuxdeploy/linuxdeploy/releases/download/1-alpha-20251107-1/linuxdeploy-x86_64.AppImage
ARG APPIMAGETOOL_URL=https://github.com/AppImage/appimagetool/releases/download/1.9.1/appimagetool-x86_64.AppImage
ARG APPIMAGE_RUNTIME_URL=https://github.com/AppImage/type2-runtime/releases/download/20251108/runtime-x86_64

RUN apt-get update -qq && apt-get install -y -qq --no-install-recommends \
        curl patchelf desktop-file-utils \
    && rm -rf /var/lib/apt/lists/* \
    && mkdir -p /opt/appimage-tools \
    && curl -fL --retry 3 -o /opt/appimage-tools/linuxdeploy.AppImage "$LINUXDEPLOY_URL" \
    && curl -fL --retry 3 -o /opt/appimage-tools/appimagetool.AppImage "$APPIMAGETOOL_URL" \
    && curl -fL --retry 3 -o /opt/appimage-tools/runtime-x86_64 "$APPIMAGE_RUNTIME_URL" \
    && echo "$LINUXDEPLOY_SHA256  /opt/appimage-tools/linuxdeploy.AppImage" | sha256sum -c - \
    && echo "$APPIMAGETOOL_SHA256  /opt/appimage-tools/appimagetool.AppImage" | sha256sum -c - \
    && echo "$APPIMAGE_RUNTIME_SHA256  /opt/appimage-tools/runtime-x86_64" | sha256sum -c - \
    && chmod 0755 /opt/appimage-tools/*.AppImage
COPY --from=bookworm-libs /opt/fd2-oldlibs /opt/fd2-oldlibs
WORKDIR /src
