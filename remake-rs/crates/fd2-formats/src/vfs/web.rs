//! wasm32 後端：全域的 [`MemVfs`]，可寫層存進 `localStorage`，唯讀層是 JavaScript 端交來的資產包。
//!
//! 啟動順序：網頁將基礎包和本機 HD 包組成分段唯讀的 `fd2Pak`，再載入
//! wasm；wasm 的 `main` 呼叫 [`install_js_pak`] 解析索引。包的位元組留在 JavaScript 端，只在讀到某個檔案時才複製那一段，
//! 不把整個包搬進 wasm 記憶體。可寫層在第一次用到檔案系統時從 `localStorage` 全部讀進記憶體。

use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use wasm_bindgen::{JsCast, JsValue};

use super::mem::{MemDirEntry, MemFile, MemFileType, MemMetadata, MemOpenOptions, MemReadDir, MemVfs, Store};
use super::pak::{Pak, PakBytes};

/// 網頁設定資產包的全域變數名稱（提供 length 與 subarray）。
pub const PAK_GLOBAL: &str = "fd2Pak";

/// 可寫層的持久儲存：`window.localStorage`。不持有任何 JavaScript 物件，每次操作重新取得，所以可以放進全域的檔案系統。
struct LocalStorage;

impl LocalStorage {
    fn storage() -> Option<web_sys::Storage> {
        web_sys::window()?.local_storage().ok().flatten()
    }
}

impl Store for LocalStorage {
    fn keys(&self) -> Vec<String> {
        let Some(storage) = Self::storage() else { return Vec::new() };
        let count = storage.length().unwrap_or(0);
        (0..count).filter_map(|index| storage.key(index).ok().flatten()).collect()
    }

    fn get(&self, key: &str) -> Option<String> {
        Self::storage()?.get_item(key).ok().flatten()
    }

    fn set(&self, key: &str, value: &str) -> bool {
        Self::storage().is_some_and(|storage| storage.set_item(key, value).is_ok())
    }

    fn remove(&self, key: &str) {
        if let Some(storage) = Self::storage() {
            let _ = storage.remove_item(key);
        }
    }
}

/// 留在 JavaScript 端的資產包（全域 `fd2Pak`）。
struct JsPak(usize);

impl JsPak {
    fn source() -> Option<JsValue> {
        js_sys::Reflect::get(&js_sys::global(), &JsValue::from_str(PAK_GLOBAL)).ok()
    }
}

impl PakBytes for JsPak {
    fn len(&self) -> usize {
        self.0
    }

    fn read(&self, start: usize, len: usize) -> Option<Vec<u8>> {
        let end = start.checked_add(len).filter(|end| *end <= self.0)?;
        let source = Self::source()?;
        let slice: js_sys::Function = js_sys::Reflect::get(&source, &"subarray".into()).ok()?.dyn_into().ok()?;
        let bytes: js_sys::Uint8Array =
            slice.call2(&source, &(start as u32).into(), &(end as u32).into()).ok()?.dyn_into().ok()?;
        (bytes.length() as usize == len).then(|| bytes.to_vec())
    }
}

static VFS: LazyLock<MemVfs> = LazyLock::new(|| MemVfs::new(Some(Box::new(LocalStorage))));

/// 解析全域 `fd2Pak` 並掛成唯讀層，回傳包內檔案數。魔術字、索引或任何一段超出範圍都回錯誤（失敗即關閉）。
pub fn install_js_pak() -> Result<usize, String> {
    let source = JsPak::source().ok_or("找不到網頁資產包")?;
    let size = js_sys::Reflect::get(&source, &"length".into())
        .ok()
        .and_then(|n| n.as_f64())
        .filter(|n| n.fract() == 0.0 && (12.0..=u32::MAX as f64).contains(n))
        .ok_or("網頁資產包長度錯誤")?;
    let pak = Pak::open(Box::new(JsPak(size as usize)))?;
    Ok(VFS.set_pak(pak))
}

/// 檔案控制代碼（`std::fs::File` 的對應）。
#[derive(Debug)]
pub struct File(MemFile);

impl File {
    /// `std::fs::File::open`。
    pub fn open<P: AsRef<Path>>(path: P) -> io::Result<File> {
        MemFile::open(&VFS, path.as_ref()).map(File)
    }

    /// `std::fs::File::create`。
    pub fn create<P: AsRef<Path>>(path: P) -> io::Result<File> {
        MemFile::create(&VFS, path.as_ref()).map(File)
    }

    /// `std::fs::File::sync_all`。
    pub fn sync_all(&self) -> io::Result<()> {
        self.0.sync_all()
    }

    /// `std::fs::File::sync_data`。
    pub fn sync_data(&self) -> io::Result<()> {
        self.0.sync_data()
    }

    /// `std::fs::File::metadata`。
    pub fn metadata(&self) -> io::Result<Metadata> {
        self.0.metadata()
    }
}

impl Read for File {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.0.read(buf)
    }
}

impl Write for File {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.0.write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.0.flush()
    }
}

impl Seek for File {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        self.0.seek(pos)
    }
}

/// `std::fs::OpenOptions` 的對應。
#[derive(Debug, Clone, Default)]
pub struct OpenOptions(MemOpenOptions);

impl OpenOptions {
    /// 全部旗標關閉。
    pub fn new() -> Self {
        Self::default()
    }

    /// 讀。
    pub fn read(&mut self, read: bool) -> &mut Self {
        self.0.read(read);
        self
    }

    /// 寫。
    pub fn write(&mut self, write: bool) -> &mut Self {
        self.0.write(write);
        self
    }

    /// 附加。
    pub fn append(&mut self, append: bool) -> &mut Self {
        self.0.append(append);
        self
    }

    /// 開檔時清空。
    pub fn truncate(&mut self, truncate: bool) -> &mut Self {
        self.0.truncate(truncate);
        self
    }

    /// 不存在就建立。
    pub fn create(&mut self, create: bool) -> &mut Self {
        self.0.create(create);
        self
    }

    /// 必須是新檔。
    pub fn create_new(&mut self, create_new: bool) -> &mut Self {
        self.0.create_new(create_new);
        self
    }

    /// 開檔。
    pub fn open<P: AsRef<Path>>(&self, path: P) -> io::Result<File> {
        self.0.open_in(&VFS, path.as_ref()).map(File)
    }
}

/// `std::fs::Metadata` 的對應。
pub type Metadata = MemMetadata;
/// `std::fs::ReadDir` 的對應。
pub type ReadDir = MemReadDir;
/// `std::fs::DirEntry` 的對應。
pub type DirEntry = MemDirEntry;
/// `std::fs::FileType` 的對應。
pub type FileType = MemFileType;

/// `std::fs::read`。
pub fn read<P: AsRef<Path>>(path: P) -> io::Result<Vec<u8>> {
    VFS.read(path.as_ref())
}

/// `std::fs::read_to_string`。
pub fn read_to_string<P: AsRef<Path>>(path: P) -> io::Result<String> {
    VFS.read_to_string(path.as_ref())
}

/// `std::fs::write`。
pub fn write<P: AsRef<Path>, C: AsRef<[u8]>>(path: P, contents: C) -> io::Result<()> {
    VFS.write(path.as_ref(), contents.as_ref())
}

/// `std::fs::create_dir_all`。
pub fn create_dir_all<P: AsRef<Path>>(path: P) -> io::Result<()> {
    VFS.create_dir_all(path.as_ref())
}

/// `std::fs::rename`。
pub fn rename<P: AsRef<Path>, Q: AsRef<Path>>(from: P, to: Q) -> io::Result<()> {
    VFS.rename(from.as_ref(), to.as_ref())
}

/// `std::fs::remove_file`。
pub fn remove_file<P: AsRef<Path>>(path: P) -> io::Result<()> {
    VFS.remove_file(path.as_ref())
}

/// `std::fs::metadata`。
pub fn metadata<P: AsRef<Path>>(path: P) -> io::Result<Metadata> {
    VFS.metadata(path.as_ref())
}

/// `std::fs::canonicalize`。
pub fn canonicalize<P: AsRef<Path>>(path: P) -> io::Result<PathBuf> {
    VFS.canonicalize(path.as_ref())
}

/// `std::fs::read_dir`。
pub fn read_dir<P: AsRef<Path>>(path: P) -> io::Result<ReadDir> {
    VFS.read_dir(path.as_ref())
}
