//! Go 來源：`remake/cmd/fd2/native_current_save.go`（157 行）。
//!
//! Go 檔的函式已移植。

use super::*;

/// Go：`native_current_save.go:14`，`func nativeCurrentSavePath() string`
pub(crate) fn native_current_save_path() -> String {
    // Writes require an explicit writable overlay. Never infer the pristine
    // original directory from FDOTHER and overwrite research input.
    std::env::var("FD2_NATIVE_SAVE").unwrap_or_default()
}

impl Game {
    /// buildNativeCurrentSaveStored builds the complete replacement in memory. It
    /// performs no filesystem mutation; the confirmation owner may therefore
    /// preflight all raw state and indexed assets before closing the nested menu.
    ///
    /// Go：`native_current_save.go:23`，`func (g *Game) buildNativeCurrentSaveStored() (string, []byte, error)`
    pub(crate) fn build_native_current_save_stored(&self) -> Result<(String, Vec<u8>)> {
        if self.native_end_turn_recovery.is_some() {
            return Err(GameError::new("原版目前戰況存檔：END 回復尚未發布完成"));
        }
        let (Some(st), Some(sc)) = (self.st.as_ref(), self.sc.as_ref()) else {
            return Err(GameError::new("原版目前戰況存檔：缺少 CONTINUE raw baseline"));
        };
        if self.native_current_save_plain.len() != fdsave::FILE_SIZE {
            return Err(GameError::new("原版目前戰況存檔：缺少 CONTINUE raw baseline"));
        }
        let path = native_current_save_path();
        if path.is_empty() {
            return Err(GameError::new("原版目前戰況存檔：找不到 FD2.SAV 路徑"));
        }
        let baseline = fdsave::inspect_current_snapshot(&self.native_current_save_plain)
            .map_err(|err| game_err!("原版目前戰況存檔：baseline：{err}"))?;
        if sc.chapter != i64::from(baseline.header.chapter) + 1
            || !st.has_native_field_control_state
            || st.native_field_control_raw.len() != fdsave::CURRENT_FIELD_CONTROL_SIZE
            || !st.has_native_map_view_state
            || !(0..=0xff).contains(&st.native_round_counter)
            || !(0..=i64::from(u32::MAX)).contains(&self.gold)
        {
            return Err(GameError::new("原版目前戰況存檔：章節、field、view、回合或金幣來源不一致"));
        }
        let records = campaign::build_native_current_runtime_records(Some(st))?;
        let join_table =
            campaign::load_native_join_constructor_table(&asset_path("assets/data/native_join_constructor.json"))
                .map_err(|err| game_err!("原版目前戰況存檔：JOIN constructor：{err}"))?;
        let item_rows =
            battle::load_native_item_effect_row_prefix(&asset_path("assets/data/native_item_effect_rows.json"))
                .map_err(|err| game_err!("原版目前戰況存檔：item rows：{err}"))?;
        let (persistent, persistent_count) =
            campaign::build_native_current_persistent_records(Some(st), &baseline, &join_table, &item_rows)?;
        let view = st.native_map_view_state;
        for value in
            [view.camera_x, view.camera_y, view.cursor_x, view.cursor_y, view.visible_cursor_x, view.visible_cursor_y]
        {
            if !(0..=0xff).contains(&value) {
                return Err(GameError::new("原版目前戰況存檔：map view 超出 byte 範圍"));
            }
        }
        if view.visible_cursor_x != view.cursor_x - view.camera_x
            || view.visible_cursor_y != view.cursor_y - view.camera_y
            || self.cur_x != view.cursor_x
            || self.cur_y != view.cursor_y
        {
            return Err(GameError::new("原版目前戰況存檔：游標與 native view 不一致"));
        }
        let options = self.current_native_system_options();
        options.validate().map_err(|err| game_err!("原版目前戰況存檔：系統設定：{err}"))?;

        let mut snapshot = baseline;
        snapshot.native_field_control.copy_from_slice(&st.native_field_control_raw);
        snapshot.native_event_state = st.native_event_state;
        snapshot.header.runtime_count = records.len() as u8;
        snapshot.runtime_records = records;
        snapshot.persistent_records = persistent;
        let header = &mut snapshot.header;
        header.turn_counter = st.native_round_counter as u8;
        header.persistent_count = persistent_count;
        (header.camera_x, header.camera_y) = (view.camera_x as u8, view.camera_y as u8);
        (header.cursor_x, header.cursor_y) = (view.cursor_x as u8, view.cursor_y as u8);
        (header.visible_cursor_x, header.visible_cursor_y) = (view.visible_cursor_x as u8, view.visible_cursor_y as u8);
        header.currency = self.gold as u32;
        header.raw_53af9 = options.raw_53af9;
        header.hud_gate_a = options.raw_51aab;
        header.raw_51e61 = options.raw_51e61;
        header.raw_51e62 = options.raw_51e62;
        let plain = fdsave::write_current_snapshot(&self.native_current_save_plain, &snapshot)
            .map_err(|err| game_err!("原版目前戰況存檔：寫入 plaintext：{err}"))?;
        let stored = fdsave::encode(&plain).map_err(|err| game_err!("原版目前戰況存檔：編碼：{err}"))?;
        Ok((path, stored))
    }
}

/// Go：`native_current_save.go:115`，`func replaceNativeCurrentSaveAtomic(path string, stored []byte) error`
pub(crate) fn replace_native_current_save_atomic(path: &str, stored: &[u8]) -> Result<()> {
    use std::io::Write as _;
    if path.is_empty() || stored.len() != fdsave::FILE_SIZE {
        return Err(game_err!("原版目前戰況存檔：原子寫入輸入無效"));
    }
    let wrap = |prefix: &'static str| move |err: std::io::Error| GameError::new(err.to_string()).wrap(prefix);
    let info = fd2_formats::vfs::metadata(path).map_err(wrap("原版目前戰況存檔：讀取目標屬性："))?;
    // Go `filepath.Dir`：沒有目錄部分時是 "."。
    let dir = match std::path::Path::new(path).parent() {
        Some(p) if !p.as_os_str().is_empty() => p.to_path_buf(),
        _ => std::path::PathBuf::from("."),
    };
    let (mut tmp, tmp_path) = create_temp_in(&dir, ".FD2.SAV.tmp-").map_err(wrap("原版目前戰況存檔：建立暫存檔："))?;
    // Go 的 defer：改名成功前離開都移除暫存檔。
    struct RemoveUnlessKept {
        path: std::path::PathBuf,
        remove: bool,
    }
    impl Drop for RemoveUnlessKept {
        fn drop(&mut self) {
            if self.remove {
                let _ = fd2_formats::vfs::remove_file(&self.path);
            }
        }
    }
    let mut guard = RemoveUnlessKept { path: tmp_path.clone(), remove: true };
    chmod_file(&tmp, file_mode_perm(&info)).map_err(wrap("原版目前戰況存檔：套用權限："))?;
    tmp.write_all(stored).map_err(wrap("原版目前戰況存檔：寫入暫存檔："))?;
    tmp.sync_all().map_err(wrap("原版目前戰況存檔：同步暫存檔："))?;
    drop(tmp);
    fd2_formats::vfs::rename(&tmp_path, path).map_err(wrap("原版目前戰況存檔：取代目標："))?;
    guard.remove = false;
    sync_dir(&dir);
    Ok(())
}

/// Go `info.Mode().Perm()`。非 Unix 平台 `chmod_file` 不使用這個值。
fn file_mode_perm(info: &fd2_formats::vfs::Metadata) -> u32 {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        info.permissions().mode() & 0o777
    }
    #[cfg(not(unix))]
    {
        let _ = info;
        0o644
    }
}

#[cfg(test)]
mod native_current_save_test;
