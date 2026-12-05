//! 虛擬檔案系統核心的單元測試（桌面執行；網頁後端用同一份核心，只多一層 `localStorage` 與 JavaScript 資產包的膠水）。
//!
//! 對照 Go 網頁版 `remake/web/index.html` 的 `writableFS`／`assetPak`：key 命名、base64 編碼、讀取順序、
//! 存檔流程（建立暫存檔、寫、關、rename、讀回）。Go 沒有的操作（列目錄、查目錄屬性、`create_new`）依標準函式庫語意。

use std::collections::BTreeMap;
use std::io::{ErrorKind, Read, Seek, SeekFrom, Write};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use super::mem::{MemFile, MemOpenOptions, MemVfs, STORAGE_PREFIX, Store, normalize};
use super::pak::{MAGIC, Pak};

/// 測試用的 `localStorage`：以共用的 map 模擬，可以讓寫入失敗（配額滿）。
#[derive(Clone, Default)]
struct MapStore {
    map: Arc<Mutex<BTreeMap<String, String>>>,
    full: Arc<AtomicBool>,
}

impl Store for MapStore {
    fn keys(&self) -> Vec<String> {
        self.map.lock().unwrap().keys().cloned().collect()
    }

    fn get(&self, key: &str) -> Option<String> {
        self.map.lock().unwrap().get(key).cloned()
    }

    fn set(&self, key: &str, value: &str) -> bool {
        if self.full.load(Ordering::Relaxed) {
            return false;
        }
        self.map.lock().unwrap().insert(key.to_string(), value.to_string());
        true
    }

    fn remove(&self, key: &str) {
        self.map.lock().unwrap().remove(key);
    }
}

/// 照 `tools/build_asset_pak.py` 的格式組一個包。
fn build_pak(files: &[(&str, &[u8])]) -> Vec<u8> {
    let mut index = BTreeMap::new();
    let mut offset = 0usize;
    for (name, data) in files {
        index.insert((*name).to_string(), [offset, data.len()]);
        offset += data.len();
    }
    let payload = serde_json::to_vec(&serde_json::json!({ "files": index })).unwrap();
    let mut out = MAGIC.to_vec();
    out.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    out.extend_from_slice(&payload);
    for (_, data) in files {
        out.extend_from_slice(data);
    }
    out
}

fn sample_pak() -> Pak {
    Pak::open(Box::new(build_pak(&[
        ("assets/maps/map0.json", b"{\"map\":0}"),
        ("assets/sprites/a.png", b"png-a"),
        ("assets/sprites/b.png", b"png-b"),
        ("pack/sprites/a.png", b"pack-a"),
        ("assets/empty.bin", b""),
    ])))
    .unwrap()
}

fn vfs_with(store: &MapStore) -> MemVfs {
    let vfs = MemVfs::new(Some(Box::new(store.clone())));
    vfs.set_pak(sample_pak());
    vfs
}

#[test]
fn normalize_matches_go_key_rules() {
    // Go 的 fs 轉接層把開頭斜線全部去掉；Rust 的相對路徑帶 `./` 或重複斜線時也得到同一個 key。
    for text in
        ["/.local/share/fd2_re/x", "//.local/share/fd2_re/x", "./.local/share/fd2_re/x", ".local/share/fd2_re/x"]
    {
        assert_eq!(normalize(Path::new(text)), ".local/share/fd2_re/x", "{text}");
    }
    assert_eq!(normalize(Path::new("")), "");
    assert_eq!(normalize(Path::new("/")), "");
    assert_eq!(normalize(Path::new(".")), "");
    assert_eq!(normalize(Path::new("a/./b//c/")), "a/b/c");
    assert_eq!(normalize(Path::new("a/b/../c")), "a/c");
    assert_eq!(normalize(Path::new("../../a")), "a", "不會跳出根目錄");
}

#[test]
fn pak_rejects_malformed_packages() {
    let good = build_pak(&[("assets/a", b"abc")]);
    assert!(Pak::open(Box::new(good.clone())).is_ok());

    let mut bad_magic = good.clone();
    bad_magic[0] = b'X';
    assert!(Pak::open(Box::new(bad_magic)).unwrap_err().contains("不是資產包"));

    assert!(Pak::open(Box::new(good[..6].to_vec())).unwrap_err().contains("太短"));

    // 索引長度超出包的大小。
    let mut long_index = good.clone();
    long_index[8..12].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(Pak::open(Box::new(long_index)).unwrap_err().contains("超出包的大小"));

    // 檔案範圍超出資料區：截掉資料的最後一個位元組。
    let truncated = good[..good.len() - 1].to_vec();
    assert!(Pak::open(Box::new(truncated)).unwrap_err().contains("超出資料區"));

    // 路徑不是正規化的相對路徑。
    for name in ["/assets/a", "assets//a", "assets/../a", "./a", ""] {
        let pak = build_pak(&[(name, b"abc")]);
        assert!(Pak::open(Box::new(pak)).unwrap_err().contains("正規化"), "{name:?}");
    }
}

#[test]
fn pak_reads_and_lists() {
    let pak = sample_pak();
    assert_eq!(pak.file_count(), 5);
    assert_eq!(pak.read("assets/sprites/b.png").unwrap(), b"png-b");
    assert_eq!(pak.len_of("assets/empty.bin"), Some(0));
    assert_eq!(pak.read("assets/nope"), None);
    assert!(pak.is_dir("") && pak.is_dir("assets") && pak.is_dir("assets/sprites"));
    assert!(!pak.is_dir("assets/sprites/a.png") && !pak.is_dir("assets/spr"));
    let top: Vec<_> = pak.list("").unwrap().iter().map(|(n, d)| (n.as_str(), *d)).collect();
    assert_eq!(top, [("assets", true), ("pack", true)]);
    let sprites: Vec<_> = pak.list("assets/sprites").unwrap().keys().map(String::as_str).collect();
    assert_eq!(sprites, ["a.png", "b.png"]);
}

#[test]
fn read_prefers_writable_layer_over_pak() {
    let store = MapStore::default();
    let vfs = vfs_with(&store);
    assert_eq!(vfs.read(Path::new("assets/sprites/a.png")).unwrap(), b"png-a");
    assert_eq!(vfs.read(Path::new("/assets/sprites/a.png")).unwrap(), b"png-a");
    assert_eq!(vfs.read(Path::new("pack/sprites/a.png")).unwrap(), b"pack-a", "兩個前綴的同名檔互不覆蓋");
    vfs.write(Path::new("assets/sprites/a.png"), b"edited").unwrap();
    assert_eq!(vfs.read(Path::new("assets/sprites/a.png")).unwrap(), b"edited");
    assert_eq!(vfs.read(Path::new("pack/sprites/a.png")).unwrap(), b"pack-a");
    assert_eq!(vfs.read(Path::new("assets/missing")).unwrap_err().kind(), ErrorKind::NotFound);
    assert_eq!(vfs.read(Path::new("assets/sprites")).unwrap_err().kind(), ErrorKind::IsADirectory);
    assert_eq!(vfs.read_to_string(Path::new("assets/maps/map0.json")).unwrap(), "{\"map\":0}");
    vfs.write(Path::new("bin"), &[0xff, 0xfe]).unwrap();
    assert_eq!(vfs.read_to_string(Path::new("bin")).unwrap_err().kind(), ErrorKind::InvalidData);
}

/// Go 的存檔流程（`save.go` 的 `writeSaveFile`）：建立暫存檔、寫、同步、關、改名、讀回。
#[test]
fn save_flow_persists_across_reload() {
    let store = MapStore::default();
    let vfs = vfs_with(&store);
    let dir = Path::new("./.local/share/fd2_re");
    vfs.create_dir_all(dir).unwrap();
    let tmp_path = dir.join(".fd2-save-0");
    let mut options = MemOpenOptions::new();
    options.write(true).create_new(true);
    let mut tmp = vfs.open(&options, &tmp_path).unwrap();
    // 暫存檔在 `create_new` 當下就存在，第二次建立同名檔會被擋下。
    assert_eq!(options.open_in(&vfs, &tmp_path).unwrap_err().kind(), ErrorKind::AlreadyExists);
    tmp.write_all(b"{\"slot\":1}").unwrap();
    tmp.sync_all().unwrap();
    drop(tmp);
    let target = dir.join("fd2_save.json");
    vfs.rename(&tmp_path, &target).unwrap();
    assert_eq!(vfs.read(&target).unwrap(), b"{\"slot\":1}");
    assert_eq!(vfs.read(&tmp_path).unwrap_err().kind(), ErrorKind::NotFound);

    // Go `writableFS` 的 key 命名與編碼：`fd2fs:` + 去掉開頭斜線的路徑，值是 `btoa`（標準 base64，含填充）。
    let map = store.map.lock().unwrap().clone();
    assert_eq!(map.keys().map(String::as_str).collect::<Vec<_>>(), ["fd2fs:.local/share/fd2_re/fd2_save.json"]);
    assert_eq!(map["fd2fs:.local/share/fd2_re/fd2_save.json"], "eyJzbG90IjoxfQ==");

    // 重新載入頁面：新的檔案系統（同一份儲存）仍讀得到，包括 Go 版寫進同一個 key 的內容。
    drop(vfs);
    store.map.lock().unwrap().insert(format!("{STORAGE_PREFIX}fd2_settings.json"), "aGVsbG8=".into());
    let reloaded = vfs_with(&store);
    assert_eq!(reloaded.read(Path::new(".local/share/fd2_re/fd2_save.json")).unwrap(), b"{\"slot\":1}");
    assert_eq!(reloaded.read(Path::new("/fd2_settings.json")).unwrap(), b"hello");
    assert_eq!(reloaded.writable_names(), [".local/share/fd2_re/fd2_save.json", "fd2_settings.json"]);
}

#[test]
fn corrupt_and_foreign_storage_entries_are_ignored() {
    let store = MapStore::default();
    {
        let mut map = store.map.lock().unwrap();
        map.insert(format!("{STORAGE_PREFIX}good"), "YWJj".into());
        map.insert(format!("{STORAGE_PREFIX}bad"), "***not base64***".into());
        map.insert("other-app:key".into(), "YWJj".into());
    }
    let vfs = MemVfs::new(Some(Box::new(store)));
    assert_eq!(vfs.read(Path::new("good")).unwrap(), b"abc");
    assert_eq!(vfs.read(Path::new("bad")).unwrap_err().kind(), ErrorKind::NotFound);
    assert_eq!(vfs.read(Path::new("other-app:key")).unwrap_err().kind(), ErrorKind::NotFound);
}

#[test]
fn drop_and_flush_commit_but_unsynced_handle_keeps_working_copy() {
    let store = MapStore::default();
    let vfs = vfs_with(&store);
    let mut file = MemFile::create(&vfs, Path::new("out/a.txt")).unwrap();
    assert_eq!(vfs.read(Path::new("out/a.txt")).unwrap(), b"", "create 當下就建立空檔");
    file.write_all(b"abc").unwrap();
    assert_eq!(vfs.read(Path::new("out/a.txt")).unwrap(), b"", "寫入在 flush、sync 或丟棄前只在工作副本");
    file.flush().unwrap();
    assert_eq!(vfs.read(Path::new("out/a.txt")).unwrap(), b"abc");
    file.write_all(b"def").unwrap();
    drop(file);
    assert_eq!(vfs.read(Path::new("out/a.txt")).unwrap(), b"abcdef");
    assert_eq!(store.get(&format!("{STORAGE_PREFIX}out/a.txt")).unwrap(), "YWJjZGVm");
}

#[test]
fn open_options_follow_std_semantics() {
    let vfs = vfs_with(&MapStore::default());
    let path = Path::new("log/run.log");

    // 沒有存取模式、或 create／truncate 沒有寫入權限都是 InvalidInput。
    assert_eq!(MemOpenOptions::new().open_in(&vfs, path).unwrap_err().kind(), ErrorKind::InvalidInput);
    assert_eq!(
        MemOpenOptions::new().read(true).create(true).open_in(&vfs, path).unwrap_err().kind(),
        ErrorKind::InvalidInput
    );
    assert_eq!(MemOpenOptions::new().write(true).open_in(&vfs, path).unwrap_err().kind(), ErrorKind::NotFound);
    assert_eq!(
        MemOpenOptions::new().append(true).truncate(true).open_in(&vfs, path).unwrap_err().kind(),
        ErrorKind::InvalidInput
    );

    // run_log 的開法：create＋write＋truncate。
    let mut file = MemOpenOptions::new().create(true).write(true).truncate(true).open_in(&vfs, path).unwrap();
    file.write_all(b"first\n").unwrap();
    drop(file);
    // input_audit_trace 的開法：create＋append。
    let mut file = MemOpenOptions::new().create(true).append(true).open_in(&vfs, path).unwrap();
    file.write_all(b"second\n").unwrap();
    drop(file);
    assert_eq!(vfs.read_to_string(path).unwrap(), "first\nsecond\n");
    // 再以 truncate 開檔：開檔當下內容就被清空。
    let file = MemOpenOptions::new().write(true).truncate(true).open_in(&vfs, path).unwrap();
    assert_eq!(vfs.read(path).unwrap(), b"");
    drop(file);

    // 唯讀控制代碼不能寫，只寫控制代碼不能讀。
    let mut reader = MemFile::open(&vfs, Path::new("assets/maps/map0.json")).unwrap();
    assert_eq!(reader.write(b"x").unwrap_err().kind(), ErrorKind::PermissionDenied);
    let mut data = Vec::new();
    reader.read_to_end(&mut data).unwrap();
    assert_eq!(data, b"{\"map\":0}");
    assert_eq!(reader.metadata().unwrap().len(), 9);
    let mut writer = MemFile::create(&vfs, Path::new("w")).unwrap();
    assert_eq!(writer.read(&mut [0u8; 1]).unwrap_err().kind(), ErrorKind::PermissionDenied);

    // 開目錄：讀取時才失敗（與 `std::fs::File::open(dir)` 後讀取的行為相同），寫入開檔直接失敗。
    let mut dir = MemFile::open(&vfs, Path::new("assets/sprites")).unwrap();
    assert!(dir.metadata().unwrap().is_dir());
    assert_eq!(dir.read_to_end(&mut Vec::new()).unwrap_err().kind(), ErrorKind::IsADirectory);
    assert_eq!(MemFile::create(&vfs, Path::new("assets/sprites")).unwrap_err().kind(), ErrorKind::IsADirectory);
}

#[test]
fn seek_and_overwrite() {
    let vfs = vfs_with(&MapStore::default());
    let mut file = MemOpenOptions::new().read(true).write(true).create(true).open_in(&vfs, Path::new("s")).unwrap();
    file.write_all(b"0123456789").unwrap();
    assert_eq!(file.seek(SeekFrom::Start(2)).unwrap(), 2);
    file.write_all(b"AB").unwrap();
    assert_eq!(file.seek(SeekFrom::End(-1)).unwrap(), 9);
    let mut tail = String::new();
    file.read_to_string(&mut tail).unwrap();
    assert_eq!(tail, "9");
    assert_eq!(file.seek(SeekFrom::Current(-100)).unwrap_err().kind(), ErrorKind::InvalidInput);
    // 跳過尾端再寫入，中間補 0。
    file.seek(SeekFrom::Start(12)).unwrap();
    file.write_all(b"Z").unwrap();
    drop(file);
    assert_eq!(vfs.read(Path::new("s")).unwrap(), b"01AB456789\0\0Z");
}

#[test]
fn metadata_and_directories_are_derived_from_files() {
    let vfs = vfs_with(&MapStore::default());
    let meta = vfs.metadata(Path::new("assets/sprites/a.png")).unwrap();
    assert!(meta.is_file() && !meta.is_dir());
    assert_eq!(meta.len(), 5);
    assert!(vfs.metadata(Path::new("assets/sprites")).unwrap().is_dir());
    assert!(vfs.metadata(Path::new("")).unwrap().is_dir());
    assert_eq!(vfs.metadata(Path::new("assets/sprites/zzz")).unwrap_err().kind(), ErrorKind::NotFound);

    // 可寫層的檔案讓上層目錄成立；`create_dir_all` 建立的空目錄也成立。
    assert_eq!(vfs.metadata(Path::new(".local")).unwrap_err().kind(), ErrorKind::NotFound);
    vfs.write(Path::new(".local/share/x"), b"1").unwrap();
    assert!(vfs.metadata(Path::new(".local/share")).unwrap().is_dir());
    vfs.create_dir_all(Path::new("./empty/dir")).unwrap();
    assert!(vfs.metadata(Path::new("empty/dir")).unwrap().is_dir());
    assert_eq!(vfs.create_dir_all(Path::new("assets/sprites/a.png")).unwrap_err().kind(), ErrorKind::AlreadyExists);

    assert_eq!(vfs.canonicalize(Path::new("./assets/sprites/../maps")).unwrap(), Path::new("/assets/maps"));
    assert_eq!(vfs.canonicalize(Path::new("nope")).unwrap_err().kind(), ErrorKind::NotFound);
}

#[test]
fn read_dir_merges_pak_writable_and_created_directories() {
    let vfs = vfs_with(&MapStore::default());
    vfs.write(Path::new("assets/sprites/c.png"), b"new").unwrap();
    vfs.write(Path::new("assets/sprites/a.png"), b"override").unwrap();
    vfs.write(Path::new("assets/sprites/deep/d.png"), b"deep").unwrap();
    vfs.create_dir_all(Path::new("assets/sprites/made")).unwrap();
    let entries: Vec<_> = vfs
        .read_dir(Path::new("assets/sprites"))
        .unwrap()
        .map(|e| {
            let e = e.unwrap();
            (e.file_name().into_string().unwrap(), e.file_type().unwrap().is_dir(), e.path())
        })
        .collect();
    let names: Vec<_> = entries.iter().map(|(n, d, _)| (n.as_str(), *d)).collect();
    assert_eq!(names, [("a.png", false), ("b.png", false), ("c.png", false), ("deep", true), ("made", true)]);
    assert_eq!(entries[0].2, Path::new("assets/sprites/a.png"), "path() 是傳入路徑接上名稱");
    let root: Vec<_> =
        vfs.read_dir(Path::new("")).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    assert_eq!(root, ["assets", "pack"]);
    assert_eq!(vfs.read_dir(Path::new("nope")).unwrap_err().kind(), ErrorKind::NotFound);
    assert_eq!(vfs.read_dir(Path::new("assets/sprites/a.png")).unwrap_err().kind(), ErrorKind::NotADirectory);
}

#[test]
fn pak_files_are_read_only() {
    let store = MapStore::default();
    let vfs = vfs_with(&store);
    assert_eq!(vfs.remove_file(Path::new("assets/sprites/a.png")).unwrap_err().kind(), ErrorKind::PermissionDenied);
    assert_eq!(
        vfs.rename(Path::new("assets/sprites/a.png"), Path::new("x")).unwrap_err().kind(),
        ErrorKind::PermissionDenied
    );
    assert_eq!(vfs.remove_file(Path::new("assets/sprites")).unwrap_err().kind(), ErrorKind::IsADirectory);
    assert_eq!(vfs.remove_file(Path::new("missing")).unwrap_err().kind(), ErrorKind::NotFound);
    assert_eq!(vfs.rename(Path::new("missing"), Path::new("x")).unwrap_err().kind(), ErrorKind::NotFound);
    assert!(store.map.lock().unwrap().is_empty());

    // 寫進可寫層後可以刪除；刪掉之後又看得到資產包同名檔。
    vfs.write(Path::new("assets/sprites/a.png"), b"edited").unwrap();
    vfs.remove_file(Path::new("assets/sprites/a.png")).unwrap();
    assert_eq!(vfs.read(Path::new("assets/sprites/a.png")).unwrap(), b"png-a");
    assert!(store.map.lock().unwrap().is_empty(), "刪除也同步到儲存");
}

#[test]
fn storage_full_fails_closed_and_keeps_previous_content() {
    let store = MapStore::default();
    let vfs = vfs_with(&store);
    vfs.write(Path::new("fd2_save.json"), b"old").unwrap();
    store.full.store(true, Ordering::Relaxed);

    assert_eq!(vfs.write(Path::new("fd2_save.json"), b"new").unwrap_err().kind(), ErrorKind::StorageFull);
    assert_eq!(vfs.read(Path::new("fd2_save.json")).unwrap(), b"old", "寫入失敗時回復成寫入前的內容");

    let mut file = MemOpenOptions::new().write(true).open_in(&vfs, Path::new("fd2_save.json")).unwrap();
    file.write_all(b"NEW").unwrap();
    assert_eq!(file.sync_all().unwrap_err().kind(), ErrorKind::StorageFull);
    assert_eq!(vfs.read(Path::new("fd2_save.json")).unwrap(), b"old");
    // 空間恢復後，同一個控制代碼再同步一次就寫得進去。
    store.full.store(false, Ordering::Relaxed);
    file.sync_all().unwrap();
    assert_eq!(vfs.read(Path::new("fd2_save.json")).unwrap(), b"NEW");

    // rename 目標寫不進去時，來源保持原狀。
    store.full.store(true, Ordering::Relaxed);
    assert_eq!(vfs.rename(Path::new("fd2_save.json"), Path::new("moved")).unwrap_err().kind(), ErrorKind::StorageFull);
    assert_eq!(vfs.read(Path::new("fd2_save.json")).unwrap(), b"NEW");
    assert_eq!(vfs.read(Path::new("moved")).unwrap_err().kind(), ErrorKind::NotFound);
}

#[test]
fn without_a_store_the_writable_layer_still_works_in_memory() {
    let vfs = MemVfs::new(None);
    vfs.write(Path::new("a"), b"1").unwrap();
    assert_eq!(vfs.read(Path::new("a")).unwrap(), b"1");
    assert_eq!(vfs.read(Path::new("assets/x")).unwrap_err().kind(), ErrorKind::NotFound, "沒有掛資產包時一律找不到");
}
