# fd2-rust-appimage — Rust 版 Linux x86_64 AppImage 打包映像（docs/goal/119 R7）。
# 以 fd2-rust:1.99.1-r3 為基礎（Rust、Bevy 的 Linux 相依、Mesa lavapipe、Xvfb 已備），再加 AppImage 工具。
# 工具只在映像建置階段下載並驗證雜湊（與 remake/packaging/Dockerfile.appimage 同一組版本與雜湊）；
# 正式封包命令關閉網路。
# 建置：docker build -f tools/docker/fd2-rust-appimage.Dockerfile -t fd2-rust-appimage:1.99.1-r1 tools/docker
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
WORKDIR /src
