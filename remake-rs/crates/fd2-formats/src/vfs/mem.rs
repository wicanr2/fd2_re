//! 可攜的記憶體虛擬檔案系統核心（網頁版 `vfs` 的實作；所有目標都編譯，測試在桌面跑）。
//!
//! 結構照 Go 網頁版 `remake/web/index.html`：
//!
//! - **資產包層**（唯讀）：[`Pak`]，由 `tools/build_asset_pak.py` 產生，路徑前綴 `assets/`（`remake/assets`）與
//!   `pack/`（`FD2_ASSET_PACK` 的分離素材）。
//! - **可寫層**：存檔、設定與暫存檔。每個檔案同步存進 [`Store`]（網頁版是 `localStorage`），key 是
//!   [`STORAGE_PREFIX`]（`fd2fs:`）加上去掉開頭斜線的路徑，值是 `btoa` 的標準 base64。與 Go 版同一個瀏覽器來源
//!   的存檔因此互通。
//! - 讀取順序：可寫層，再資產包。寫過的路徑蓋過資產包同名檔。
//!
//! 與 Go 的差異（Go 的轉接層只服務 `os.ReadFile`／`os.WriteFile`，Rust 的呼叫端還會列目錄與查目錄屬性）：
//!
//! - 目錄由檔案路徑推得：某目錄底下有檔案（資產包或可寫層），或曾被 `create_dir_all` 建立，就是目錄。Go 的
//!   `mkdir` 一律成功、`stat` 一律回「不是目錄」。
//! - 資產包內的檔案不能刪除或改名（唯讀），回 `PermissionDenied`；Go 的 `unlink` 對包內檔案靜默成功卻沒有效果。
//! - 寫入 `localStorage` 失敗（配額滿）時，可寫層回復成寫入前的內容並回報 `StorageFull`；Go 的 `put` 先更新記憶體
//!   快取再回報失敗，快取與儲存會不一致。
//!
//! 檔案控制代碼（[`MemFile`]）持有工作副本：開檔時複製內容，寫入只改副本，`flush`／`sync_all`／`sync_data`／丟棄時
//! 才寫回可寫層與 [`Store`]（Go 在 `close` 時落地）。以 `create`、`create_new`、`truncate` 開檔會立刻在可寫層建立
//! （或清空）檔案，讓 `create_new` 能擋下同名暫存檔。

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use base64::Engine as _;

use super::pak::Pak;

/// 可寫層在 [`Store`] 裡的 key 前綴（Go `index.html` 的 `writableFS`：`PREFIX = "fd2fs:"`）。
pub const STORAGE_PREFIX: &str = "fd2fs:";

/// 可寫層的持久儲存（網頁版是 `localStorage`）。
pub trait Store: Send + Sync {
    /// 全部 key（含前綴不同的）。
    fn keys(&self) -> Vec<String>;
    /// 讀一個 key。
    fn get(&self, key: &str) -> Option<String>;
    /// 寫一個 key；配額滿等失敗回 `false`。
    fn set(&self, key: &str, value: &str) -> bool;
    /// 刪一個 key。
    fn remove(&self, key: &str);
}

/// 路徑轉成虛擬檔案系統的 key：去掉開頭斜線，並消去空段、`.` 與 `..`（不會跳出根目錄）。
/// 與 Go 版相同：`/.local/a`、`./.local/a`、`.local/a` 都是 `.local/a`；根目錄是空字串。
pub fn normalize(path: &Path) -> String {
    normalize_str(&path.to_string_lossy())
}

/// [`normalize`] 的字串版本。
pub fn normalize_str(text: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for part in text.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            other => parts.push(other),
        }
    }
    parts.join("/")
}

fn err(kind: io::ErrorKind, message: &str) -> io::Error {
    io::Error::new(kind, message)
}

fn not_found() -> io::Error {
    err(io::ErrorKind::NotFound, "No such file or directory")
}

fn is_a_directory() -> io::Error {
    err(io::ErrorKind::IsADirectory, "Is a directory")
}

struct Inner {
    pak: Option<Pak>,
    writable: BTreeMap<String, Vec<u8>>,
    dirs: BTreeSet<String>,
    store: Option<Box<dyn Store>>,
}

impl Inner {
    fn is_file(&self, key: &str) -> bool {
        self.writable.contains_key(key) || self.pak.as_ref().is_some_and(|pak| pak.len_of(key).is_some())
    }

    fn file_len(&self, key: &str) -> Option<usize> {
        match self.writable.get(key) {
            Some(data) => Some(data.len()),
            None => self.pak.as_ref()?.len_of(key),
        }
    }

    fn read_file(&self, key: &str) -> Option<Vec<u8>> {
        match self.writable.get(key) {
            Some(data) => Some(data.clone()),
            None => self.pak.as_ref()?.read(key),
        }
    }

    fn is_dir(&self, key: &str) -> bool {
        if key.is_empty() || self.dirs.contains(key) || self.pak.as_ref().is_some_and(|pak| pak.is_dir(key)) {
            return true;
        }
        let prefix = format!("{key}/");
        self.writable.range(prefix.clone()..).next().is_some_and(|(name, _)| name.starts_with(&prefix))
    }

    fn put(&mut self, key: &str, data: Vec<u8>) -> io::Result<()> {
        if let Some(store) = &self.store {
            let encoded = base64::engine::general_purpose::STANDARD.encode(&data);
            if !store.set(&format!("{STORAGE_PREFIX}{key}"), &encoded) {
                return Err(err(io::ErrorKind::StorageFull, "No space left on device"));
            }
        }
        self.writable.insert(key.to_string(), data);
        Ok(())
    }

    fn remove_writable(&mut self, key: &str) -> bool {
        let existed = self.writable.remove(key).is_some();
        if existed && let Some(store) = &self.store {
            store.remove(&format!("{STORAGE_PREFIX}{key}"));
        }
        existed
    }

    /// 目錄的子項（名稱 → 是否為目錄），合併資產包、可寫層與 `create_dir_all` 建立的目錄。
    fn list(&self, key: &str) -> Option<BTreeMap<String, bool>> {
        if !self.is_dir(key) {
            return None;
        }
        let mut out: BTreeMap<String, bool> = BTreeMap::new();
        if let Some(children) = self.pak.as_ref().and_then(|pak| pak.list(key)) {
            out.extend(children.iter().map(|(name, &dir)| (name.clone(), dir)));
        }
        let prefix = if key.is_empty() { String::new() } else { format!("{key}/") };
        let below = |name: &str| -> Option<(String, bool)> {
            let rest = name.strip_prefix(prefix.as_str())?;
            if rest.is_empty() {
                return None;
            }
            match rest.split_once('/') {
                Some((first, _)) => Some((first.to_string(), true)),
                None => Some((rest.to_string(), false)),
            }
        };
        for (name, dir) in self
            .writable
            .range(prefix.clone()..)
            .map_while(|(name, _)| name.starts_with(prefix.as_str()).then(|| below(name)).flatten())
        {
            let entry = out.entry(name).or_insert(dir);
            *entry |= dir;
        }
        for name in &self.dirs {
            if let Some((name, _)) = below(name) {
                out.insert(name, true);
            }
        }
        Some(out)
    }
}

/// 記憶體虛擬檔案系統。複製成本低（內部是 `Arc`），[`MemFile`] 靠它寫回。
#[derive(Clone)]
pub struct MemVfs {
    inner: Arc<Mutex<Inner>>,
}

impl std::fmt::Debug for MemVfs {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let inner = self.lock();
        f.debug_struct("MemVfs")
            .field("pak", &inner.pak)
            .field("writable", &inner.writable.len())
            .field("store", &inner.store.is_some())
            .finish()
    }
}

impl MemVfs {
    /// 建立。有 `store` 時把其中前綴為 [`STORAGE_PREFIX`] 的項目全部讀進可寫層；base64 解不開的項目當成沒有這個檔案。
    pub fn new(store: Option<Box<dyn Store>>) -> MemVfs {
        let mut writable = BTreeMap::new();
        if let Some(store) = &store {
            for key in store.keys() {
                let Some(path) = key.strip_prefix(STORAGE_PREFIX) else { continue };
                let Some(text) = store.get(&key) else { continue };
                if let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(text.as_bytes()) {
                    writable.insert(path.to_string(), bytes);
                }
            }
        }
        MemVfs { inner: Arc::new(Mutex::new(Inner { pak: None, writable, dirs: BTreeSet::new(), store })) }
    }

    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// 掛上（或換掉）資產包，回傳包內檔案數。
    pub fn set_pak(&self, pak: Pak) -> usize {
        let count = pak.file_count();
        self.lock().pak = Some(pak);
        count
    }

    /// 已掛上的資產包內全部檔案路徑。
    pub fn pak_names(&self) -> Vec<String> {
        self.lock().pak.as_ref().map_or_else(Vec::new, |pak| pak.names().map(str::to_string).collect())
    }

    /// 可寫層全部檔案路徑。
    pub fn writable_names(&self) -> Vec<String> {
        self.lock().writable.keys().cloned().collect()
    }

    /// `std::fs::read`。
    pub fn read(&self, path: &Path) -> io::Result<Vec<u8>> {
        let key = normalize(path);
        let inner = self.lock();
        match inner.read_file(&key) {
            Some(data) => Ok(data),
            None if inner.is_dir(&key) => Err(is_a_directory()),
            None => Err(not_found()),
        }
    }

    /// `std::fs::read_to_string`。
    pub fn read_to_string(&self, path: &Path) -> io::Result<String> {
        String::from_utf8(self.read(path)?)
            .map_err(|_| err(io::ErrorKind::InvalidData, "stream did not contain valid UTF-8"))
    }

    /// `std::fs::write`：建立或截斷，不要求上層目錄存在（Go 的 `mkdir` 一律成功）。
    pub fn write(&self, path: &Path, contents: &[u8]) -> io::Result<()> {
        let key = normalize(path);
        let mut inner = self.lock();
        if inner.is_dir(&key) && !inner.is_file(&key) {
            return Err(is_a_directory());
        }
        inner.put(&key, contents.to_vec())
    }

    /// `std::fs::create_dir_all`：記下目錄（只存在於本次執行）；路徑上已有檔案時回 `AlreadyExists`。
    pub fn create_dir_all(&self, path: &Path) -> io::Result<()> {
        let key = normalize(path);
        let mut inner = self.lock();
        if inner.is_file(&key) {
            return Err(err(io::ErrorKind::AlreadyExists, "File exists"));
        }
        if !key.is_empty() {
            inner.dirs.insert(key);
        }
        Ok(())
    }

    /// `std::fs::rename`：來源必須在可寫層；目標存在就取代。
    pub fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        let (from, to) = (normalize(from), normalize(to));
        let mut inner = self.lock();
        let Some(data) = inner.writable.get(&from).cloned() else {
            return Err(if inner.is_file(&from) {
                err(io::ErrorKind::PermissionDenied, "Read-only asset pack")
            } else if inner.is_dir(&from) {
                err(io::ErrorKind::Unsupported, "Renaming directories is not supported")
            } else {
                not_found()
            });
        };
        if from == to {
            return Ok(());
        }
        inner.put(&to, data)?;
        inner.remove_writable(&from);
        Ok(())
    }

    /// `std::fs::remove_file`：只能刪可寫層的檔案。
    pub fn remove_file(&self, path: &Path) -> io::Result<()> {
        let key = normalize(path);
        let mut inner = self.lock();
        if inner.remove_writable(&key) {
            return Ok(());
        }
        Err(if inner.is_file(&key) {
            err(io::ErrorKind::PermissionDenied, "Read-only asset pack")
        } else if inner.is_dir(&key) {
            is_a_directory()
        } else {
            not_found()
        })
    }

    /// `std::fs::metadata`。
    pub fn metadata(&self, path: &Path) -> io::Result<MemMetadata> {
        let key = normalize(path);
        let inner = self.lock();
        if let Some(len) = inner.file_len(&key) {
            return Ok(MemMetadata { len: len as u64, dir: false });
        }
        if inner.is_dir(&key) {
            return Ok(MemMetadata { len: 0, dir: true });
        }
        Err(not_found())
    }

    /// `std::fs::canonicalize`：存在的路徑回 `/` 加正規化 key。
    pub fn canonicalize(&self, path: &Path) -> io::Result<PathBuf> {
        let key = normalize(path);
        let inner = self.lock();
        if inner.is_file(&key) || inner.is_dir(&key) { Ok(PathBuf::from(format!("/{key}"))) } else { Err(not_found()) }
    }

    /// `std::fs::read_dir`：子項依名稱升冪，`path()` 是傳入的路徑接上子項名稱。
    pub fn read_dir(&self, path: &Path) -> io::Result<MemReadDir> {
        let key = normalize(path);
        let inner = self.lock();
        if inner.is_file(&key) {
            return Err(err(io::ErrorKind::NotADirectory, "Not a directory"));
        }
        let children = inner.list(&key).ok_or_else(not_found)?;
        let entries = children
            .into_iter()
            .map(|(name, dir)| MemDirEntry { path: path.join(&name), name: OsString::from(name), dir })
            .collect::<Vec<_>>();
        Ok(MemReadDir { entries: entries.into_iter() })
    }

    /// 開檔（見 [`MemOpenOptions::open_in`]）。
    pub fn open(&self, options: &MemOpenOptions, path: &Path) -> io::Result<MemFile> {
        options.open_in(self, path)
    }

    fn commit(&self, key: &str, data: &[u8]) -> io::Result<()> {
        self.lock().put(key, data.to_vec())
    }
}

/// `std::fs::Metadata` 的對應（只提供呼叫端用到的 `len`、`is_dir`、`is_file`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MemMetadata {
    len: u64,
    dir: bool,
}

impl MemMetadata {
    /// 檔案大小；目錄是 0。
    pub fn len(&self) -> u64 {
        self.len
    }

    /// 是否為空。
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// 是否為目錄。
    pub fn is_dir(&self) -> bool {
        self.dir
    }

    /// 是否為一般檔案。
    pub fn is_file(&self) -> bool {
        !self.dir
    }
}

/// `std::fs::FileType` 的對應。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MemFileType {
    dir: bool,
}

impl MemFileType {
    /// 是否為目錄。
    pub fn is_dir(&self) -> bool {
        self.dir
    }

    /// 是否為一般檔案。
    pub fn is_file(&self) -> bool {
        !self.dir
    }
}

/// `std::fs::DirEntry` 的對應。
#[derive(Debug, Clone)]
pub struct MemDirEntry {
    path: PathBuf,
    name: OsString,
    dir: bool,
}

impl MemDirEntry {
    /// 完整路徑（傳給 `read_dir` 的路徑接上名稱）。
    pub fn path(&self) -> PathBuf {
        self.path.clone()
    }

    /// 名稱。
    pub fn file_name(&self) -> OsString {
        self.name.clone()
    }

    /// 類型。
    pub fn file_type(&self) -> io::Result<MemFileType> {
        Ok(MemFileType { dir: self.dir })
    }
}

/// `std::fs::ReadDir` 的對應。
#[derive(Debug)]
pub struct MemReadDir {
    entries: std::vec::IntoIter<MemDirEntry>,
}

impl Iterator for MemReadDir {
    type Item = io::Result<MemDirEntry>;

    fn next(&mut self) -> Option<Self::Item> {
        self.entries.next().map(Ok)
    }
}

/// `std::fs::OpenOptions` 的對應。
#[derive(Debug, Clone, Default)]
pub struct MemOpenOptions {
    read: bool,
    write: bool,
    append: bool,
    truncate: bool,
    create: bool,
    create_new: bool,
}

impl MemOpenOptions {
    /// 全部旗標關閉。
    pub fn new() -> Self {
        Self::default()
    }

    /// 讀。
    pub fn read(&mut self, read: bool) -> &mut Self {
        self.read = read;
        self
    }

    /// 寫。
    pub fn write(&mut self, write: bool) -> &mut Self {
        self.write = write;
        self
    }

    /// 附加（隱含寫）。
    pub fn append(&mut self, append: bool) -> &mut Self {
        self.append = append;
        self
    }

    /// 開檔時清空。
    pub fn truncate(&mut self, truncate: bool) -> &mut Self {
        self.truncate = truncate;
        self
    }

    /// 不存在就建立。
    pub fn create(&mut self, create: bool) -> &mut Self {
        self.create = create;
        self
    }

    /// 必須是新檔，已存在回 `AlreadyExists`。
    pub fn create_new(&mut self, create_new: bool) -> &mut Self {
        self.create_new = create_new;
        self
    }

    /// 在 `vfs` 裡開檔。旗標組合的檢查照 `std::fs::OpenOptions`：沒有任何存取模式，或 `create`／`truncate` 沒有寫入
    /// 權限，回 `InvalidInput`。
    pub fn open_in(&self, vfs: &MemVfs, path: &Path) -> io::Result<MemFile> {
        let writing = self.write || self.append;
        if !self.read && !writing {
            return Err(err(io::ErrorKind::InvalidInput, "Invalid argument"));
        }
        if (self.create || self.create_new || self.truncate) && !writing || self.append && self.truncate {
            return Err(err(io::ErrorKind::InvalidInput, "Invalid argument"));
        }
        let key = normalize(path);
        let existing = {
            let inner = vfs.lock();
            if inner.is_file(&key) {
                Some(
                    inner
                        .read_file(&key)
                        .ok_or_else(|| err(io::ErrorKind::InvalidData, "Asset pack entry is unreadable"))?,
                )
            } else if inner.is_dir(&key) {
                if writing {
                    return Err(is_a_directory());
                }
                return Ok(MemFile::new(vfs, key, Vec::new(), self, true));
            } else {
                None
            }
        };
        let data = match existing {
            Some(_) if self.create_new => return Err(err(io::ErrorKind::AlreadyExists, "File exists")),
            Some(data) if self.truncate => {
                drop(data);
                vfs.commit(&key, &[])?;
                Vec::new()
            }
            Some(data) => data,
            None if self.create || self.create_new => {
                vfs.commit(&key, &[])?;
                Vec::new()
            }
            None => return Err(not_found()),
        };
        Ok(MemFile::new(vfs, key, data, self, false))
    }
}

/// `std::fs::File` 的對應：工作副本，寫入在 `flush`／`sync_all`／`sync_data`／丟棄時寫回。
pub struct MemFile {
    vfs: MemVfs,
    key: String,
    data: Vec<u8>,
    pos: u64,
    readable: bool,
    writable: bool,
    append: bool,
    dirty: AtomicBool,
    directory: bool,
}

impl std::fmt::Debug for MemFile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MemFile")
            .field("key", &self.key)
            .field("len", &self.data.len())
            .field("dirty", &self.dirty.load(Ordering::Relaxed))
            .finish()
    }
}

impl MemFile {
    fn new(vfs: &MemVfs, key: String, data: Vec<u8>, options: &MemOpenOptions, directory: bool) -> MemFile {
        MemFile {
            vfs: vfs.clone(),
            key,
            data,
            pos: 0,
            readable: options.read,
            writable: options.write || options.append,
            append: options.append,
            dirty: AtomicBool::new(false),
            directory,
        }
    }

    /// `File::open`：唯讀。
    pub fn open(vfs: &MemVfs, path: &Path) -> io::Result<MemFile> {
        MemOpenOptions::new().read(true).open_in(vfs, path)
    }

    /// `File::create`：寫入、不存在就建立、存在就截斷。
    pub fn create(vfs: &MemVfs, path: &Path) -> io::Result<MemFile> {
        MemOpenOptions::new().write(true).create(true).truncate(true).open_in(vfs, path)
    }

    fn commit(&self) -> io::Result<()> {
        if self.dirty.swap(false, Ordering::Relaxed)
            && let Err(e) = self.vfs.commit(&self.key, &self.data)
        {
            // 寫回失敗：保留「有未寫回的修改」，之後的 `sync_all` 或丟棄會再試一次。
            self.dirty.store(true, Ordering::Relaxed);
            return Err(e);
        }
        Ok(())
    }

    /// `File::sync_all`：把工作副本寫回可寫層與持久儲存；儲存寫入失敗（配額滿）回 `StorageFull`。
    pub fn sync_all(&self) -> io::Result<()> {
        self.commit()
    }

    /// `File::sync_data`，同 [`MemFile::sync_all`]。
    pub fn sync_data(&self) -> io::Result<()> {
        self.commit()
    }

    /// `File::metadata`。
    pub fn metadata(&self) -> io::Result<MemMetadata> {
        Ok(MemMetadata { len: self.data.len() as u64, dir: self.directory })
    }
}

impl Drop for MemFile {
    fn drop(&mut self) {
        // 與 `std::fs::File` 相同：丟棄時的寫回錯誤無處回報。要知道結果的呼叫端先呼叫 `sync_all`。
        let _ = self.commit();
    }
}

impl Read for MemFile {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if self.directory {
            return Err(is_a_directory());
        }
        if !self.readable {
            return Err(err(io::ErrorKind::PermissionDenied, "File not opened for reading"));
        }
        let start = usize::try_from(self.pos).unwrap_or(usize::MAX).min(self.data.len());
        let n = buf.len().min(self.data.len() - start);
        buf[..n].copy_from_slice(&self.data[start..start + n]);
        self.pos += n as u64;
        Ok(n)
    }
}

impl Write for MemFile {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        if !self.writable {
            return Err(err(io::ErrorKind::PermissionDenied, "File not opened for writing"));
        }
        if self.append {
            self.pos = self.data.len() as u64;
        }
        let start = usize::try_from(self.pos).map_err(|_| err(io::ErrorKind::InvalidInput, "Invalid argument"))?;
        let end = start.checked_add(buf.len()).ok_or_else(|| err(io::ErrorKind::InvalidInput, "Invalid argument"))?;
        if end > self.data.len() {
            self.data.resize(end, 0);
        }
        self.data[start..end].copy_from_slice(buf);
        self.pos = end as u64;
        self.dirty.store(true, Ordering::Relaxed);
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        self.commit()
    }
}

impl Seek for MemFile {
    fn seek(&mut self, from: SeekFrom) -> io::Result<u64> {
        let target = match from {
            SeekFrom::Start(offset) => i128::from(offset),
            SeekFrom::End(delta) => self.data.len() as i128 + i128::from(delta),
            SeekFrom::Current(delta) => i128::from(self.pos) + i128::from(delta),
        };
        if target < 0 {
            return Err(err(io::ErrorKind::InvalidInput, "Invalid argument"));
        }
        self.pos = u64::try_from(target).map_err(|_| err(io::ErrorKind::InvalidInput, "Invalid argument"))?;
        Ok(self.pos)
    }
}
