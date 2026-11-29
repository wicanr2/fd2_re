#!/bin/bash
# HD 設施場景（#330 第一到第三片）：正式 HD 圖包的清冊載入、雜湊、成對檢查，以及商店、教會、整備與離城轉場以真實場景繪製。
# HD 圖包與原版分離素材包都唯讀掛載。
# Go 版 `TestModernHDFacilitySceneCatalogPublication` 以同一份清冊、同一個圖包驗證 8 個場景與 4 組成功頭像；
# Rust 版在 `modern_hd_facility_scene_test.rs` 的 `real_facility_art_loads_and_matches_catalog`。
# 第三片的 `real_art_*` 測試（商店成功演出、教會、整備名冊與轉場、離城）用同一個圖包畫出每一格。
# 第五片的 `real_art_transitions_draw_over_the_scenes`（服務選單、清單、確認、回覆與成功演出的每一格）要綁定 HD 文字擷取，
# 所以另外掛 Go 黃金用的 Noto Sans CJK（先核對 SHA-256，缺檔即失敗），並設 `FD2_REMAKE_ASSETS`。
# 第六片的 `real_art_ui_icons_load_from_the_private_pack`（50 張面板與服務圖示加內嵌人頭圖，量測載入時間與記憶體）、
# `real_art_item_rows_and_church_fee_use_the_registered_icons` 與 `real_art_preparation_hd_interface_uses_the_registered_icons`
# 也用 `real_art_` 前綴，由同一個過濾條件執行。
# #331 第一片的 `real_art_*` 測試（獎勵訊息與完整獎勵在凍結的 HD 世界上繪製，主題序號改變後世界作廢）也用同一個圖包與同一個過濾條件，
# 它們另外要原版 FLAME2（唯讀掛載，`FD2_FLAME2_DIR`，預設 `org_game/炎龍騎士團/FLAME2`）才能組出第一章的戰場夾具。
# #331 第二片的 `real_art_system_confirmation_draws_over_the_frozen_hd_world`（系統游標選單到確認框，F2 與 F2 加 HD 介面兩種）同樣用這個過濾條件。
# #332 第一片的 `real_art_row_shake_prepares_hd_rows_with_the_registered_terrain`（0x24B4D 列震動的兩個來源列帶 HD 地形）與
# `real_art_hd_interface_ring_and_hud_draw_over_the_hd_world`（HD 介面加 HD 美術：左下 HUD 面板的 HD 地形格、指令環畫在 HD 世界圖上）
# 同樣用 `real_art_` 前綴與同一個過濾條件，另需原版 FLAME2 與系統 Noto CJK。
# #333 第一片的 `real_art_*` 測試（`modern_hd_battle_theme_test.rs`：戰鬥素材清冊載入與按需解碼、狀態欄面板；
# `modern_hd_battle_scroll_test.rs`：第一章弓手對山賊的場景預檢與原生畫格不變）也用同一個過濾條件。清冊載入要原版分離包
# （`FD2_ASSET_PACK`）核對 FIGANI、FDOTHER、BG、TAI 與撞擊音效的原生來源。
# #333 第二片的 `real_art_physical_battle_draws_every_stage_in_hd_and_measures_the_frame_cost`（`modern_hd_battle_scroll_test.rs`：第一章弓手
# 對山賊的前奏、出發捲動與本體每一格走 HD 戰鬥世界，量每格合成時間）也用同一個過濾條件；要看優化建置的時間，把 `cargo test` 換成
# `cargo test --release`。
# #334 A 片的 `real_art_*` 測試（`modern_hd_compound_map_test.rs`：指令 32 到 35 的複合地圖尾段、敵方道具與修飾、玩家修飾八個相位、
# 指令 10 到 12 的結果層與前奏；`modern_hd_map_stage_test.rs`：第 23 章舞台底圖的清冊載入與原生來源核對）也用同一個過濾條件，
# 量場景建立時間、每個畫格的準備與繪製時間與記憶體。指令 10、11、12 的結果層取 B 片載入器載入的登錄圖格（`map_overlays`）。
# #334 B 片的 `real_art_*` 測試（`modern_hd_map_overlay_assets_test.rs`：十組覆蓋層圖格載入；`modern_hd_death_test.rs`：死亡演出 26 幀；
# `native_ch20_sky_key_hd_test.rs`：天空之鑰整段序列；`modern_hd_player9_map_test.rs`：玩家指令 9 整組幀）也用同一個過濾條件。
# 用法：bash tools/rust_r6_facility.sh
#   FD2_MODERN_THEME_PACK  HD 圖包（預設在工作區旁的 fd2-assets-private）
#   FD2_ASSET_PACK         原版分離素材包（預設 remake/generated-assets/fd2-original-b97caf22）
#   FD2_REMAKE_ASSETS      remake/assets（含產生過的 fonts／data；在工作樹副本中執行時指向主工作區的）
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd -P)"
source "$root/tools/rust_ttf_font.sh"
hd="${FD2_MODERN_THEME_PACK:-$root/../fd2-assets-private/packs/fd2-modern-handpainted-a}"
orig="${FD2_ASSET_PACK:-$root/remake/generated-assets/fd2-original-b97caf22}"
assets="${FD2_REMAKE_ASSETS:-$root/remake/assets}"
flame="${FD2_FLAME2_DIR:-$root/org_game/炎龍騎士團/FLAME2}"
build="${FD2_RUST_BUILD:-$root/work/rust-build}"
target="${FD2_RUST_TARGET:-target}"
for dir in "$hd" "$orig" "$assets" "$flame" "$build/cargo" "$root/remake-rs"; do
  test -d "$dir" || { echo "找不到 $dir" >&2; exit 2; }
done
test -f "$root/remake/assets/themes/modern/catalog.json"
test -f "$root/LICENSE"
mkdir -p "$build/$target"
hd="$(cd "$hd" && pwd -P)"
orig="$(cd "$orig" && pwd -P)"
timeout 1500s docker run --rm --network none --memory 6g --cpus 4 --pids-limit 512 \
  --log-opt max-size=10m --log-opt max-file=3 --user "$(id -u):$(id -g)" \
  "${ttf_mounts[@]}" \
  --mount "type=bind,source=$hd,target=/hd,readonly" \
  --mount "type=bind,source=$orig,target=/pack,readonly" \
  --mount "type=bind,source=$root/remake/assets/themes/modern,target=/catalog,readonly" \
  --mount "type=bind,source=$assets,target=/assets,readonly" \
  --mount "type=bind,source=$flame,target=/flame2,readonly" \
  --mount "type=bind,source=$root/remake-rs,target=/src,readonly" \
  --mount "type=bind,source=$root/LICENSE,target=/LICENSE,readonly" \
  --mount "type=bind,source=$build/cargo,target=/build/cargo" \
  --mount "type=bind,source=$build/$target,target=/build/target-x" \
  -e FD2_TEST_OPENING_CATALOG=/catalog/catalog.json -e FD2_TEST_OPENING_PACK=/hd -e FD2_ASSET_PACK=/pack -e FD2_REMAKE_ASSETS=/assets -e FD2_FLAME2_DIR=/flame2 \
  -e CARGO_HOME=/build/cargo -e CARGO_TARGET_DIR=/build/target-x -e HOME=/tmp/h -w /src \
  fd2-rust:1.99.1-r3 bash -euo pipefail -c '
    cargo test --offline --locked -p fd2-game --lib -- --ignored --nocapture --test-threads=1 \
      real_facility_art_loads_and_matches_catalog real_art_
  '
