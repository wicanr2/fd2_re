//! Go 來源：`remake/cmd/fd2/native_system_info_locale.go`（75 行）。
//!
//! 骨架：Go 檔的 3 個函式中產生 2 個（階段 0 清單），其餘標 `r8`，見 `PORTING.json`。#331 第二片移植 `localizeSystemInfo`。

use super::*;

/// Go：`native_system_info_locale.go:12`
pub(crate) static SYSTEM_INFO_CAPTION_KEYS: LazyLock<[String; 8]> = LazyLock::new(|| {
    [
        String::from("map"),
        String::from("turn"),
        String::from("enemy"),
        String::from("friend"),
        String::from("npc"),
        String::from("currency"),
        String::from("victory"),
        String::from("defeat"),
    ]
});

/// Go：`native_system_info_locale.go:14`，`func init()`
///
/// Go 的 `init()` 在套件初始化時把 68 個 `battle.info.*` 鍵補進 `officialLocaleContract`。Rust 沒有套件
/// 初始化階段：A 組在 `OFFICIAL_LOCALE_CONTRACT` 的 `LazyLock` 初始式直接併入
/// [`system_info_locale_contract`]，所以第一次讀契約時就已含這些鍵。本函式保留 Go 的寫法（覆寫同名鍵），
/// 重複呼叫結果不變。
pub(crate) fn init_native_system_info_locale() {
    let mut contract = OFFICIAL_LOCALE_CONTRACT.write().unwrap();
    for (key, entry) in system_info_locale_contract() {
        contract.insert(key, entry);
    }
}

/// Go：`native_system_info_locale.go:20`，`func systemInfoLocaleContract() map[string]localeEntryContract`
pub(crate) fn system_info_locale_contract() -> BTreeMap<String, LocaleEntryContract> {
    let mut out = BTreeMap::new();
    for key in SYSTEM_INFO_CAPTION_KEYS.iter() {
        out.insert(
            format!("battle.info.{key}"),
            LocaleEntryContract { variables: Vec::new(), source_id: format!("FDOTHER_005/system-info/{key}") },
        );
    }
    for index in 597..657 {
        out.insert(
            format!("battle.info.condition.{index:04}"),
            LocaleEntryContract { variables: Vec::new(), source_id: format!("FDTXT_000/string_{index:04}") },
        );
    }
    out
}

impl Game {
    /// The index comes from the original producer, including chapter16's party
    /// branch. Check the frozen words before looking up a translation by that ID.
    ///
    /// Go：`native_system_info_locale.go:33`，`func (g *Game) localizeSystemInfo(p *modernHDSystemInfo, index int, catalog *localization.Catalog) error`
    ///
    /// 簽名改寫：`catalog` 由呼叫端傳入 `g.localeCatalog`（Go 同樣是呼叫端傳入）。
    pub(crate) fn localize_system_info(
        &self,
        p: &mut ModernHDSystemInfo,
        index: i64,
        catalog: Option<&localization::Catalog>,
    ) -> Result<()> {
        let (Some(catalog), Some(assets)) = (catalog, self.native_system_info_assets.as_ref()) else {
            return Err(game_err!("system info locale: incomplete source or catalog"));
        };
        if !(597..=655).contains(&index) || index % 2 != 1 {
            return Err(game_err!("system info locale: incomplete source or catalog"));
        }
        let mut captions: [String; 8] = Default::default();
        let mut lines: [Vec<String>; 2] = Default::default();
        for (key, contract) in system_info_locale_contract() {
            let valid = catalog
                .entries
                .get(&key)
                .is_some_and(|entry| entry.source_string_id == contract.source_id && entry.variables.is_empty());
            if !valid {
                return Err(game_err!("system info locale: invalid provenance for {}", key));
            }
        }
        for (i, key) in SYSTEM_INFO_CAPTION_KEYS.iter().enumerate() {
            let text = catalog.format(&format!("battle.info.{key}"), &[]);
            let text = match text {
                Ok(text) if !text.trim().is_empty() && !text.contains(['\r', '\n']) => text,
                Ok(_) => return Err(game_err!("system info locale: invalid caption {}: <nil>", key)),
                Err(err) => return Err(game_err!("system info locale: invalid caption {}: {}", key, err)),
            };
            captions[i] = text;
        }
        let strings = assets.numbers.strings.as_ref();
        for (i, slot) in lines.iter_mut().enumerate() {
            let words =
                strings.ok_or_else(|| game_err!("system info locale: source words differ")).and_then(|strings| {
                    strings.words(index + i as i64).map_err(|_| game_err!("system info locale: source words differ"))
                })?;
            if words != p.input.lines[i] {
                return Err(game_err!("system info locale: source words differ"));
            }
            let text = catalog.format(&format!("battle.info.condition.{:04}", index + i as i64), &[]);
            let text = match text {
                Ok(text) if !text.trim().is_empty() && !text.contains('\r') => text,
                Ok(_) => {
                    return Err(game_err!("system info locale: invalid condition {}: <nil>", index + i as i64));
                }
                Err(err) => {
                    return Err(game_err!("system info locale: invalid condition {}: {}", index + i as i64, err));
                }
            };
            *slot = text.split('\n').map(str::to_string).collect();
            if slot.len() > 2 {
                return Err(game_err!("system info locale: more than two rows"));
            }
            if slot.iter().any(|row| row.trim().is_empty()) {
                return Err(game_err!("system info locale: empty row"));
            }
        }
        if p.captions != captions || p.lines != lines {
            p.captions = captions;
            p.lines = lines;
            p.picture = None;
        }
        Ok(())
    }
}
