use std::time::SystemTime;
pub struct CachedEtag {
    pub etag: String,
    pub file_size: u64,
    pub modified_time: SystemTime,
}
