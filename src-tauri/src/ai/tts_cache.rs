use base64::{engine::general_purpose::STANDARD, Engine};
use sha2::{Digest, Sha256};
use std::collections::VecDeque;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::SystemTime;

const RAM_LRU_CAPACITY: usize = 64;
const DEFAULT_MAX_DISK_BYTES: u64 = 150 * 1024 * 1024; // 150 MB

#[derive(Clone)]
struct CachedEntry {
    key: String,
    audio_base64: String,
    mime_type: String,
}

/// 2-Layer TTS Audio Cache:
/// - Layer 1: In-memory LRU (up to 64 entries) for < 2ms repeat playback.
/// - Layer 2: Persistent disk cache (`AppData/tts_cache/`) with 150 MB LRU eviction.
pub struct TtsCache {
    dir: Option<PathBuf>,
    max_disk_bytes: u64,
    ram: Mutex<VecDeque<CachedEntry>>,
}

impl TtsCache {
    pub fn new(dir: PathBuf) -> Self {
        let _ = fs::create_dir_all(&dir);
        Self {
            dir: Some(dir),
            max_disk_bytes: DEFAULT_MAX_DISK_BYTES,
            ram: Mutex::new(VecDeque::with_capacity(RAM_LRU_CAPACITY)),
        }
    }

    pub fn in_memory_only() -> Self {
        Self {
            dir: None,
            max_disk_bytes: DEFAULT_MAX_DISK_BYTES,
            ram: Mutex::new(VecDeque::with_capacity(RAM_LRU_CAPACITY)),
        }
    }

    #[cfg(test)]
    pub fn with_dir_and_limit(dir: PathBuf, max_disk_bytes: u64) -> Self {
        let _ = fs::create_dir_all(&dir);
        Self {
            dir: Some(dir),
            max_disk_bytes,
            ram: Mutex::new(VecDeque::with_capacity(RAM_LRU_CAPACITY)),
        }
    }

    /// Normalizes text & hashes `(engine, voice, lang, text)` into a stable SHA-256 hex cache key.
    /// Speed is intentionally excluded so 1 cached file serves 0.75x / 1.0x / 1.25x in 0ms via playbackRate.
    pub fn make_key(engine: &str, voice: &str, lang: &str, text: &str) -> String {
        let normalized_text: String = text
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .trim()
            .to_string();
        let mut hasher = Sha256::new();
        hasher.update(engine.trim().to_lowercase().as_bytes());
        hasher.update(b"|");
        hasher.update(voice.trim().to_lowercase().as_bytes());
        hasher.update(b"|");
        hasher.update(lang.trim().to_lowercase().as_bytes());
        hasher.update(b"|");
        hasher.update(normalized_text.as_bytes());
        format!("{:x}", hasher.finalize())
    }

    pub fn get(&self, key: &str) -> Option<(String, String)> {
        if let Ok(mut guard) = self.ram.lock() {
            if let Some(pos) = guard.iter().position(|e| e.key == key) {
                if let Some(entry) = guard.remove(pos) {
                    let res = (entry.audio_base64.clone(), entry.mime_type.clone());
                    guard.push_front(entry);
                    return Some(res);
                }
            }
        }

        let dir = self.dir.as_ref()?;
        let candidates = [
            (dir.join(format!("{}.mp3", key)), "audio/mpeg"),
            (dir.join(format!("{}.wav", key)), "audio/wav"),
        ];
        for (path, mime) in candidates {
            if path.exists() {
                if let Ok(bytes) = fs::read(&path) {
                    if !bytes.is_empty() {
                        let b64 = STANDARD.encode(&bytes);
                        self.insert_ram(key, &b64, mime);
                        return Some((b64, mime.to_string()));
                    }
                }
            }
        }
        None
    }

    pub fn put_bytes(&self, key: &str, raw_bytes: &[u8], mime_type: &str) -> String {
        let b64 = STANDARD.encode(raw_bytes);
        self.insert_ram(key, &b64, mime_type);

        if let Some(ref dir) = self.dir {
            let _ = fs::create_dir_all(dir);
            let ext = if mime_type.contains("wav") { "wav" } else { "mp3" };
            let target = dir.join(format!("{}.{}", key, ext));
            let tmp = dir.join(format!("{}.{}.tmp", key, ext));
            if fs::write(&tmp, raw_bytes).is_ok() {
                if fs::rename(&tmp, &target).is_err() {
                    let _ = fs::write(&target, raw_bytes);
                    let _ = fs::remove_file(&tmp);
                }
            }
            self.evict_disk_if_needed(dir);
        }
        b64
    }

    pub fn stats(&self) -> (usize, f64) {
        if let Some(ref dir) = self.dir {
            let mut count = 0usize;
            let mut bytes = 0u64;
            if let Ok(rd) = fs::read_dir(dir) {
                for entry in rd.flatten() {
                    let path = entry.path();
                    if is_audio_cache_file(&path) {
                        count += 1;
                        if let Ok(meta) = entry.metadata() {
                            bytes += meta.len();
                        }
                    }
                }
            }
            let mb = (bytes as f64) / (1024.0 * 1024.0);
            return (count, (mb * 100.0).round() / 100.0);
        }

        let count = self.ram.lock().map(|g| g.len()).unwrap_or(0);
        (count, 0.0)
    }

    pub fn clear(&self) -> Result<usize, String> {
        if let Ok(mut guard) = self.ram.lock() {
            guard.clear();
        }
        let mut removed = 0usize;
        if let Some(ref dir) = self.dir {
            if dir.exists() {
                let rd =
                    fs::read_dir(dir).map_err(|e| format!("Không đọc được thư mục cache: {}", e))?;
                for entry in rd.flatten() {
                    let path = entry.path();
                    if is_audio_cache_file(&path) && fs::remove_file(&path).is_ok() {
                        removed += 1;
                    }
                }
            }
        }
        Ok(removed)
    }

    fn insert_ram(&self, key: &str, audio_base64: &str, mime_type: &str) {
        if let Ok(mut guard) = self.ram.lock() {
            if let Some(pos) = guard.iter().position(|e| e.key == key) {
                guard.remove(pos);
            }
            while guard.len() >= RAM_LRU_CAPACITY {
                guard.pop_back();
            }
            guard.push_front(CachedEntry {
                key: key.to_string(),
                audio_base64: audio_base64.to_string(),
                mime_type: mime_type.to_string(),
            });
        }
    }

    fn evict_disk_if_needed(&self, dir: &Path) {
        let mut files: Vec<(PathBuf, u64, SystemTime)> = Vec::new();
        let mut total: u64 = 0;

        if let Ok(rd) = fs::read_dir(dir) {
            for entry in rd.flatten() {
                let path = entry.path();
                if is_audio_cache_file(&path) {
                    if let Ok(meta) = entry.metadata() {
                        let len = meta.len();
                        let mtime = meta.modified().unwrap_or(SystemTime::UNIX_EPOCH);
                        total += len;
                        files.push((path, len, mtime));
                    }
                }
            }
        }

        if total <= self.max_disk_bytes {
            return;
        }

        files.sort_by_key(|(_, _, mtime)| *mtime);
        for (path, len, _) in files {
            if total <= self.max_disk_bytes {
                break;
            }
            if fs::remove_file(&path).is_ok() {
                total = total.saturating_sub(len);
            }
        }
    }
}

fn is_audio_cache_file(path: &Path) -> bool {
    matches!(
        path.extension().and_then(|e| e.to_str()),
        Some("mp3") | Some("wav")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_whitespace_in_cache_key() {
        let k1 = TtsCache::make_key("edge_native", "en-US-AriaNeural", "en", "Hello   world!");
        let k2 = TtsCache::make_key("EDGE_NATIVE", "en-us-arianeural", "EN", "  Hello world!  ");
        assert_eq!(k1, k2);
        assert_eq!(k1.len(), 64);
    }

    #[test]
    fn caches_to_ram_and_disk_and_evicts_oldest_when_over_limit() {
        let tmp_dir =
            std::env::temp_dir().join(format!("bp_tts_cache_test_{}", uuid::Uuid::new_v4()));
        let cache = TtsCache::with_dir_and_limit(tmp_dir.clone(), 500);

        let k1 = TtsCache::make_key("edge_native", "en-US-AnaNeural", "en", "First phrase");
        let b64_1 = cache.put_bytes(&k1, &vec![1u8; 300], "audio/mpeg");
        assert_eq!(
            cache.get(&k1),
            Some((b64_1.clone(), "audio/mpeg".to_string()))
        );

        let cache2 = TtsCache::with_dir_and_limit(tmp_dir.clone(), 500);
        assert_eq!(cache2.get(&k1), Some((b64_1, "audio/mpeg".to_string())));

        std::thread::sleep(std::time::Duration::from_millis(25));
        let k2 = TtsCache::make_key("edge_native", "en-US-AnaNeural", "en", "Second phrase");
        let _ = cache2.put_bytes(&k2, &vec![2u8; 300], "audio/mpeg");
        let (count, _mb) = cache2.stats();
        assert_eq!(count, 1);

        let cleared = cache2.clear().unwrap();
        assert_eq!(cleared, 1);
        let _ = fs::remove_dir_all(&tmp_dir);
    }
}

