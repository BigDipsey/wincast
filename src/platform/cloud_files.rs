use std::fs::Metadata;

#[cfg(windows)]
pub fn is_online_only(file: &Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;

    const RECALL_ON_DATA_ACCESS: u32 = 0x0040_0000;
    file.file_attributes() & RECALL_ON_DATA_ACCESS != 0
}

#[cfg(not(windows))]
pub fn is_online_only(_: &Metadata) -> bool {
    false
}
