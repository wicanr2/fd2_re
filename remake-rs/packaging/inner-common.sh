# shellcheck shell=bash
# 容器內腳本共用函式。由 inner-*.sh 以 source 載入；只在建置容器內使用。
pk=/repo/remake-rs/packaging
version="$(tr -d '\r\n' < /repo/VERSION)"
out="$pk/dist/$version"
export FD2_BUILD_VERSION="$version"
mkdir -p /tmp/fd2-home

# cargo_build <額外 cargo 參數> -- <額外 rustc 參數>：只重連 fd2 這支執行檔，依賴 crate 與一般建置共用快取。
cargo_build() {
  (cd /src && cargo rustc --offline --locked --release -p fd2-app --bin fd2 "$@")
}

# negative_check <標籤> <執行檔與前置參數...>
# 反例：呼叫端已備好缺資產的組包副本；在空目錄執行封包自檢，必須結束碼 1 並印出失敗原因。
negative_check() {
  local label="$1"
  shift
  local rc=0 empty
  empty="$(mktemp -d)"
  (cd "$empty" && env FD2_PACKAGE_SELF_CHECK=1 XDG_DATA_HOME="$empty/xdg" timeout 240s "$@") \
    >"$empty/out.log" 2>"$empty/err.log" || rc=$?
  echo "[反例 $label] 結束碼 $rc"
  cat "$empty/out.log" "$empty/err.log"
  if [[ "$rc" != 1 ]] || ! grep -q "封裝自我檢查失敗" "$empty/err.log"; then
    echo "反例 $label 沒有照預期失敗（要結束碼 1 並印出『封裝自我檢查失敗』）" >&2
    return 1
  fi
}
