//! 桌面後端：直接重新匯出 `std::fs`，行為與錯誤訊息和直接呼叫標準函式庫完全相同。

pub use std::fs::{
    DirEntry, File, Metadata, OpenOptions, ReadDir, canonicalize, create_dir_all, metadata, read, read_dir,
    read_to_string, remove_file, rename, write,
};
