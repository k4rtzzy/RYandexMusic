use std::fs;
use std::path::PathBuf;
use std::time::SystemTime;

const DEFAULT_MAX_BYTES: u64 = 500 * 1024 * 1024; // 500 MB

#[derive(Debug, Clone)]
pub struct TrackCache {
    dir: PathBuf,
    max_bytes: u64,
}

impl TrackCache {
    pub fn default_location() -> Self {
        #[cfg(windows)]
        let base = std::env::var_os("LOCALAPPDATA")
            .or_else(|| std::env::var_os("APPDATA"))
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));
        #[cfg(not(windows))]
        let base = std::env::var_os("XDG_CACHE_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cache")))
            .unwrap_or_else(|| PathBuf::from("."));
        Self {
            dir: base.join("ryandex-native").join("cache"),
            max_bytes: DEFAULT_MAX_BYTES,
        }
    }

    #[cfg(test)]
    pub fn with_dir(dir: PathBuf, max_bytes: u64) -> Self {
        Self { dir, max_bytes }
    }

    fn path_for(&self, track_id: &str) -> PathBuf {
        let safe: String = track_id
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
            .collect();
        self.dir.join(format!("{safe}.audio"))
    }

    pub fn get(&self, track_id: &str) -> Option<Vec<u8>> {
        let p = self.path_for(track_id);
        let bytes = fs::read(&p).ok()?;
        // Touch mtime so eviction behaves as true LRU (frequently played tracks stay cached).
        if let Ok(file) = fs::OpenOptions::new().write(true).open(&p) {
            let _ = file.set_modified(SystemTime::now());
        }
        Some(bytes)
    }

    pub fn put(&self, track_id: &str, bytes: &[u8]) {
        let _ = fs::create_dir_all(&self.dir);
        let p = self.path_for(track_id);
        let _ = fs::write(p, bytes);
        self.evict_if_needed();
    }

    pub fn total_bytes(&self) -> u64 {
        let Ok(rd) = fs::read_dir(&self.dir) else {
            return 0;
        };
        rd.flatten()
            .filter_map(|e| e.metadata().ok().map(|m| m.len()))
            .sum()
    }

    pub fn file_count(&self) -> usize {
        let Ok(rd) = fs::read_dir(&self.dir) else {
            return 0;
        };
        rd.flatten().count()
    }

    pub fn clear(&self) {
        let Ok(rd) = fs::read_dir(&self.dir) else {
            return;
        };
        for entry in rd.flatten() {
            let _ = fs::remove_file(entry.path());
        }
    }

    fn evict_if_needed(&self) {
        let Ok(rd) = fs::read_dir(&self.dir) else {
            return;
        };
        let mut files: Vec<(PathBuf, u64, SystemTime)> = rd
            .flatten()
            .filter_map(|e| {
                let meta = e.metadata().ok()?;
                if !meta.is_file() {
                    return None;
                }
                let modified = meta.modified().unwrap_or(SystemTime::UNIX_EPOCH);
                Some((e.path(), meta.len(), modified))
            })
            .collect();

        let mut total: u64 = files.iter().map(|(_, s, _)| *s).sum();
        if total <= self.max_bytes {
            return;
        }
        // Oldest first
        files.sort_by_key(|(_, _, t)| *t);
        for (path, size, _) in files {
            if total <= self.max_bytes {
                break;
            }
            if fs::remove_file(path).is_ok() {
                total = total.saturating_sub(size);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stores_reads_and_evicts_oldest() {
        let dir = std::env::temp_dir().join(format!("ryandex_cache_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let cache = TrackCache::with_dir(dir.clone(), 12);
        cache.put("t1", b"123456");
        std::thread::sleep(std::time::Duration::from_millis(25));
        cache.put("t2", b"abcdef");
        assert_eq!(cache.file_count(), 2);
        // Touch t1 via get() so t2 becomes the least-recently-used entry.
        std::thread::sleep(std::time::Duration::from_millis(25));
        assert!(cache.get("t1").is_some());
        std::thread::sleep(std::time::Duration::from_millis(25));
        cache.put("t3", b"xyz123");
        assert!(cache.total_bytes() <= 12);
        assert!(cache.get("t1").is_some(), "LRU-touched t1 should remain cached");
        assert!(cache.get("t2").is_none(), "oldest untouched t2 should be evicted");
        assert!(cache.get("t3").is_some());
        cache.clear();
        assert_eq!(cache.file_count(), 0);
        let _ = fs::remove_dir_all(&dir);
    }
}
