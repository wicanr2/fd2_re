//! 資產包（`FD2PAK01`）的解析，格式與 `tools/build_asset_pak.py`、Go 網頁版 `remake/web/index.html` 的 `assetPak` 相同：
//!
//! ```text
//! magic  8 bytes  "FD2PAK01"
//! u32    索引長度（小端）
//! 索引    JSON：{"files": {"相對路徑": [offset, length]}}，offset 從資料區起算
//! 資料    各檔案內容依索引順序連續排列
//! ```
//!
//! 包的位元組由 [`PakBytes`] 提供：測試用 `Vec<u8>`，網頁版用留在 JavaScript 端的 `Uint8Array`（只在讀到某個檔案時
//! 才複製該段，不把整個包搬進 wasm 記憶體）。失敗即關閉：魔術字、索引或任何一段超出範圍都拒收整個包。

use std::collections::BTreeMap;

use super::mem::normalize_str;

/// 包的魔術字。
pub const MAGIC: &[u8; 8] = b"FD2PAK01";

/// 包的位元組來源。
pub trait PakBytes: Send + Sync {
    /// 總長度。
    fn len(&self) -> usize;

    /// 取 `start..start + len`；超出範圍回 `None`。
    fn read(&self, start: usize, len: usize) -> Option<Vec<u8>>;

    /// 是否為空。
    fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl PakBytes for Vec<u8> {
    fn len(&self) -> usize {
        <[u8]>::len(self)
    }

    fn read(&self, start: usize, len: usize) -> Option<Vec<u8>> {
        self.get(start..start.checked_add(len)?).map(<[u8]>::to_vec)
    }
}

#[derive(serde::Deserialize)]
struct Index {
    files: BTreeMap<String, (u64, u64)>,
}

/// 已解析的資產包。
pub struct Pak {
    bytes: Box<dyn PakBytes>,
    data_start: usize,
    files: BTreeMap<String, (usize, usize)>,
    /// 目錄 → 子項名稱（值為 `true` 表示子項是目錄）。根目錄的 key 是空字串。
    children: BTreeMap<String, BTreeMap<String, bool>>,
}

impl std::fmt::Debug for Pak {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Pak").field("files", &self.files.len()).field("bytes", &self.bytes.len()).finish()
    }
}

impl Pak {
    /// 解析包。魔術字不符、索引不是合法 JSON、路徑不是正規化的相對路徑、任一檔案超出資料區都回錯誤。
    pub fn open(bytes: Box<dyn PakBytes>) -> Result<Pak, String> {
        let total = bytes.len();
        let head = bytes.read(0, 12).ok_or_else(|| format!("資產包太短：{total} 位元組"))?;
        if &head[..8] != MAGIC {
            return Err(format!("不是資產包（magic={:?}）", String::from_utf8_lossy(&head[..8])));
        }
        let index_len = u32::from_le_bytes([head[8], head[9], head[10], head[11]]) as usize;
        let data_start = 12usize
            .checked_add(index_len)
            .filter(|end| *end <= total)
            .ok_or_else(|| format!("資產包索引長度 {index_len} 超出包的大小 {total}"))?;
        let raw = bytes.read(12, index_len).ok_or("讀不到資產包索引")?;
        let index: Index = serde_json::from_slice(&raw).map_err(|e| format!("資產包索引不是合法 JSON：{e}"))?;
        let data_len = total - data_start;
        let mut files = BTreeMap::new();
        let mut children: BTreeMap<String, BTreeMap<String, bool>> = BTreeMap::new();
        for (name, (offset, length)) in index.files {
            let key = normalize_str(&name);
            if key.is_empty() || key != name {
                return Err(format!("資產包路徑不是正規化的相對路徑：{name:?}"));
            }
            let (offset, length) = (usize::try_from(offset).ok(), usize::try_from(length).ok());
            let (Some(offset), Some(length)) = (offset, length) else {
                return Err(format!("資產包 {name} 的範圍超出位址空間"));
            };
            if offset.checked_add(length).is_none_or(|end| end > data_len) {
                return Err(format!("資產包 {name} 的範圍 {offset}+{length} 超出資料區 {data_len}"));
            }
            let mut dir = String::new();
            let parts: Vec<&str> = key.split('/').collect();
            for (i, part) in parts.iter().enumerate() {
                let is_dir = i + 1 < parts.len();
                children.entry(dir.clone()).or_default().insert((*part).to_string(), is_dir);
                if is_dir {
                    if !dir.is_empty() {
                        dir.push('/');
                    }
                    dir.push_str(part);
                }
            }
            files.insert(key, (offset, length));
        }
        Ok(Pak { bytes, data_start, files, children })
    }

    /// 檔案數。
    pub fn file_count(&self) -> usize {
        self.files.len()
    }

    /// 全部檔案路徑（升冪）。
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.files.keys().map(String::as_str)
    }

    /// 檔案大小；不是包內檔案回 `None`。
    pub fn len_of(&self, key: &str) -> Option<usize> {
        self.files.get(key).map(|&(_, length)| length)
    }

    /// 讀出檔案內容的副本。
    pub fn read(&self, key: &str) -> Option<Vec<u8>> {
        let &(offset, length) = self.files.get(key)?;
        self.bytes.read(self.data_start + offset, length)
    }

    /// 是否為（隱含的）目錄；空字串是根目錄。
    pub fn is_dir(&self, key: &str) -> bool {
        self.children.contains_key(key)
    }

    /// 目錄的子項（名稱 → 是否為目錄）。
    pub fn list(&self, dir: &str) -> Option<&BTreeMap<String, bool>> {
        self.children.get(dir)
    }
}
