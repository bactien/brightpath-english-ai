use crate::models::{AiSettings, VieneuVoiceInfo};
use base64::{engine::general_purpose::STANDARD, Engine};
use reqwest::Client;
use serde_json::{json, Value};
use std::net::{SocketAddr, TcpStream};
use std::path::PathBuf;
#[cfg(not(mobile))]
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;
use std::time::Duration;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

pub const VIENEU_CLOUD_BASE_URL: &str = "https://api.vieneu.io/api/v1";

fn v(id: &str, region: &str, gender: &str, desc: &str, featured: bool) -> VieneuVoiceInfo {
    VieneuVoiceInfo {
        id: id.to_string(),
        name: id.to_string(),
        region: region.to_string(),
        gender: gender.to_string(),
        description: desc.to_string(),
        featured,
    }
}

/// All 25 built-in preset voices shipped with VieNeu-TTS v3 Turbo (48 kHz bilingual).
pub fn preset_voices() -> Vec<VieneuVoiceInfo> {
    vec![
        v("Mai Anh", "Bắc", "Nữ", "Ấm áp, thân thiện — hợp giảng bài & Cấp 1", true),
        v("Hải Đăng", "Bắc", "Nam", "Chuẩn mực, rõ ràng — giọng mặc định & Cấp 3", true),
        v("Ngọc Huyền", "Bắc", "Nữ", "Dịu dàng, truyền cảm — hợp giải thích tiếng Việt", true),
        v("Thùy Dung", "Nam", "Nữ", "Ngọt ngào miền Nam — thân thiện học sinh", true),
        v("Trúc Ly", "Nam", "Nữ", "Tươi sáng, rõ âm — hợp đọc hội thoại", true),
        v("Thiện Minh", "Bắc", "Nam", "Trầm ấm, tự tin — hợp thuyết trình & Cấp 2–3", true),
        v("Quang Sơn", "Trung", "Nam", "Tròn vành rõ chữ — giọng miền Trung chuẩn", true),
        v("Ngọc Trân", "Trung", "Nữ", "Nhẹ nhàng, tự nhiên — giọng nữ miền Trung", true),
        v("Thiền Tâm Đức", "Bắc", "Nam", "Điềm tĩnh, chậm rãi — hợp đọc bài đọc hiểu", true),
        v("Adam bựa", "Nam", "Nam", "Hài hước, sôi nổi — hợp kịch bản vui nhộn", true),
        v("Minh Đức", "Bắc", "Nam", "Thanh niên năng động miền Bắc", false),
        v("Phạm Tuyên", "Bắc", "Nam", "Giọng kể chuyện truyền thống", false),
        v("Xuân Vĩnh", "Bắc", "Nam", "Chững chạc, rõ ràng", false),
        v("Thanh Bình", "Bắc", "Nam", "Trầm ổn, dễ nghe", false),
        v("Ngọc Linh", "Bắc", "Nữ", "Trẻ trung, trong trẻo", false),
        v("Đoan Trang", "Bắc", "Nữ", "Thanh lịch, chuẩn phát âm", false),
        v("Quỳnh Anh", "Bắc", "Nữ", "Tự nhiên, linh hoạt", false),
        v("Quốc Tuấn", "Bắc", "Nam", "Giọng nam hiện đại", false),
        v("Adam", "Nam", "Nam", "Nam miền Nam khỏe khoắn", false),
        v("Thái Sơn", "Nam", "Nam", "Gần gũi, tự nhiên", false),
        v("Thục Đoan", "Nam", "Nữ", "Êm ái, dễ tiếp thu", false),
        v("Minh Triết", "Nam", "Nam", "Rõ ràng, mạch lạc", false),
        v("Mỹ Duyên", "Nam", "Nữ", "Tươi tắn, sinh động", false),
        v("Đức Trí", "Nam", "Nam", "Trẻ trung, năng lượng", false),
        v("Kim Thanh", "Nam", "Nữ", "Nhẹ nhàng, thân thiện", false),
    ]
}

/// Patches streaming WAV headers (`0xFFFFFFFF` RIFF/data placeholder sizes from apps/openai_speech.py)
/// so Chromium/WebView2 `<audio>` elements decode duration and seek cleanly.
pub fn fix_streaming_wav_header(mut bytes: Vec<u8>) -> Vec<u8> {
    if bytes.len() < 44 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return bytes;
    }
    let total_len = bytes.len();
    if bytes[4..8] == [0xFF, 0xFF, 0xFF, 0xFF] {
        let riff_size = (total_len - 8) as u32;
        bytes[4..8].copy_from_slice(&riff_size.to_le_bytes());
    }

    // Locate the "data" subchunk in the header (usually at offset 36)
    let search_limit = total_len.min(128);
    if search_limit >= 8 {
        for pos in 12..=(search_limit - 8) {
            if &bytes[pos..pos + 4] == b"data" {
                let sz_pos = pos + 4;
                if bytes[sz_pos..sz_pos + 4] == [0xFF, 0xFF, 0xFF, 0xFF] {
                    let data_size = (total_len - (sz_pos + 4)) as u32;
                    bytes[sz_pos..sz_pos + 4].copy_from_slice(&data_size.to_le_bytes());
                }
                break;
            }
        }
    }
    bytes
}

pub fn select_voice(settings: &AiSettings, lang: Option<&str>, voice_role: Option<&str>) -> String {
    if lang == Some("vi") {
        let vi = settings.vieneu_voice_vi.trim();
        if !vi.is_empty() {
            return vi.to_string();
        }
        return "Ngọc Huyền".to_string();
    }

    let en = settings.vieneu_voice_en.trim();
    if !en.is_empty() {
        return en.to_string();
    }

    match voice_role {
        Some("kid_friendly") => "Mai Anh".to_string(),
        Some("academic") => "Hải Đăng".to_string(),
        _ => "Thùy Dung".to_string(),
    }
}

pub async fn fetch_voices(
    client: &Client,
    base_url: &str,
    api_key: &str,
) -> Vec<VieneuVoiceInfo> {
    let url = format!("{}/voices", base_url.trim_end_matches('/'));
    let mut req = client.get(&url).timeout(Duration::from_secs(4));
    if !api_key.trim().is_empty() {
        req = req.bearer_auth(api_key.trim());
    }

    if let Ok(resp) = req.send().await {
        if resp.status().is_success() {
            if let Ok(val) = resp.json::<Value>().await {
                if let Some(arr) = val["data"].as_array() {
                    let parsed: Vec<VieneuVoiceInfo> = arr
                        .iter()
                        .filter_map(|v| {
                            let id = v["id"].as_str().or_else(|| v["name"].as_str())?;
                            let name = v["name"].as_str().unwrap_or(id);
                            Some(VieneuVoiceInfo {
                                id: id.to_string(),
                                name: name.to_string(),
                                region: v["region"].as_str().unwrap_or("Việt-Anh").to_string(),
                                gender: v["gender"].as_str().unwrap_or("").to_string(),
                                description: v["description"].as_str().unwrap_or("").to_string(),
                                featured: v["featured"].as_bool().unwrap_or(false),
                            })
                        })
                        .collect();
                    if !parsed.is_empty() {
                        return parsed;
                    }
                }
            }
        }
    }

    preset_voices()
}

pub async fn test_connection(
    client: &Client,
    base_url: &str,
    api_key: &str,
    is_cloud: bool,
) -> Result<String, String> {
    let trimmed = base_url.trim().trim_end_matches('/');
    if is_cloud {
        if api_key.trim().is_empty() {
            return Err("Vui lòng nhập VieNeu Cloud API Key (tại vieneu.io) trước khi kiểm tra.".to_string());
        }
        let voices_url = format!("{}/voices", trimmed);
        let resp = client
            .get(&voices_url)
            .bearer_auth(api_key.trim())
            .timeout(Duration::from_secs(10))
            .send()
            .await
            .map_err(|e| format!("Lỗi kết nối VieNeu Cloud: {}", e))?;
        if !resp.status().is_success() {
            return Err(format!("VieNeu Cloud trả về mã lỗi {}", resp.status()));
        }
        return Ok("Kết nối VieNeu Cloud API thành công!".to_string());
    }

    let root = trimmed.strip_suffix("/v1").unwrap_or(trimmed);
    let health_url = format!("{}/health", root);
    let resp = client
        .get(&health_url)
        .timeout(Duration::from_secs(5))
        .send()
        .await
        .map_err(|e| {
            format!(
                "Chưa kết nối được VieNeu-TTS Local tại {} ({}). Hãy bấm nút 'Khởi động VieNeu-TTS Server' hoặc chạy `uv run python -m apps.openai_speech`.",
                trimmed, e
            )
        })?;

    if !resp.status().is_success() {
        return Err(format!("VieNeu-TTS /health trả về lỗi {}", resp.status()));
    }
    let body: Value = resp.json().await.map_err(|e| e.to_string())?;
    let backend = body["backend"].as_str().unwrap_or("onnx");
    let sr = body["sample_rate"].as_i64().unwrap_or(48000);
    Ok(format!(
        "VieNeu-TTS Local sẵn sàng! Engine: {} • Tần số: {} Hz (48kHz HD).",
        backend, sr
    ))
}

pub async fn synthesize_raw_bytes(
    client: &Client,
    base_url: &str,
    api_key: &str,
    text: &str,
    voice: &str,
    is_cloud: bool,
) -> Result<(Vec<u8>, String), String> {
    let endpoint = format!("{}/audio/speech", base_url.trim_end_matches('/'));
    let fmt = if is_cloud { "mp3" } else { "wav" };
    let body = json!({
        "model": "vieneu-v3-turbo",
        "input": text,
        "voice": voice,
        "response_format": fmt
    });

    let mut req = client.post(&endpoint).timeout(Duration::from_secs(30)).json(&body);
    if !api_key.trim().is_empty() {
        req = req.bearer_auth(api_key.trim());
    }

    let resp = req
        .send()
        .await
        .map_err(|e| format!("Lỗi gọi VieNeu-TTS: {}", e))?;

    let status = resp.status();
    if !status.is_success() {
        let err_txt = resp.text().await.unwrap_or_default();
        return Err(format!("VieNeu-TTS ({}): {}", status, err_txt));
    }

    let raw = resp
        .bytes()
        .await
        .map_err(|e| format!("Lỗi đọc audio VieNeu-TTS: {}", e))?
        .to_vec();

    if fmt == "wav" {
        Ok((fix_streaming_wav_header(raw), "audio/wav".to_string()))
    } else {
        Ok((raw, "audio/mpeg".to_string()))
    }
}

pub async fn synthesize_wav_base64(
    client: &Client,
    base_url: &str,
    api_key: &str,
    text: &str,
    voice: &str,
    is_cloud: bool,
) -> Result<(String, String), String> {
    let (bytes, mime) = synthesize_raw_bytes(client, base_url, api_key, text, voice, is_cloud).await?;
    Ok((STANDARD.encode(&bytes), mime))
}

pub fn is_port_open(base_url: &str) -> bool {
    let trimmed = base_url
        .trim()
        .trim_start_matches("http://")
        .trim_start_matches("https://");
    let host_port = trimmed.split('/').next().unwrap_or("127.0.0.1:8000");
    let normalized = if host_port.starts_with("localhost:") {
        host_port.replacen("localhost:", "127.0.0.1:", 1)
    } else {
        host_port.to_string()
    };
    if let Ok(addr) = normalized.parse::<SocketAddr>() {
        return TcpStream::connect_timeout(&addr, Duration::from_millis(350)).is_ok();
    }
    false
}

/// Resolves the VieNeu-TTS repository directory from user settings, `D:\VieNeu-TTS`, or `<exe_dir>\vieneu-tts`.
pub fn resolve_vieneu_repo_path(configured: &str) -> Option<PathBuf> {
    let candidates: Vec<PathBuf> = [
        Some(PathBuf::from(configured.trim())),
        Some(PathBuf::from(r"D:\VieNeu-TTS")),
        std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.join("vieneu-tts"))),
    ]
    .into_iter()
    .flatten()
    .filter(|p| !p.as_os_str().is_empty())
    .collect();

    for cand in candidates {
        if cand.join("pyproject.toml").exists() || cand.join("apps").exists() {
            return Some(cand);
        }
    }
    None
}

pub async fn warmup_local_server(client: &Client, base_url: &str, voice: &str) {
    let root = base_url.trim().trim_end_matches('/');
    let root = root.strip_suffix("/v1").unwrap_or(root);
    let health_url = format!("{}/health", root);

    for _ in 0..20 {
        if let Ok(resp) = client
            .get(&health_url)
            .timeout(Duration::from_secs(2))
            .send()
            .await
        {
            if resp.status().is_success() {
                let _ = synthesize_raw_bytes(client, base_url, "", "Xin chào.", voice, false).await;
                break;
            }
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
}

/// Starts the local VieNeu-TTS OpenAI-compatible speech server (`uv run python -m apps.openai_speech`)
/// in the background, storing the Child handle so it shuts down cleanly when the desktop app closes.
#[cfg(not(mobile))]
pub fn start_managed_server(
    repo_path: &str,
    base_url: &str,
    child_slot: &Mutex<Option<Child>>,
) -> Result<String, String> {
    if is_port_open(base_url) {
        return Ok("VieNeu-TTS Server đang chạy sẵn sàng!".to_string());
    }

    if let Ok(mut guard) = child_slot.lock() {
        if let Some(ref mut ch) = *guard {
            if matches!(ch.try_wait(), Ok(None)) {
                return Ok("VieNeu-TTS Server đang được nạp trong nền...".to_string());
            }
            *guard = None;
        }
    }

    let repo = resolve_vieneu_repo_path(repo_path).ok_or_else(|| {
        format!(
            "Không tìm thấy thư mục VieNeu-TTS tại '{}' hoặc D:\\VieNeu-TTS. Hãy kiểm tra lại đường dẫn trong Cài đặt.",
            repo_path.trim()
        )
    })?;

    let mut cmd = Command::new("uv");
    cmd.arg("run")
        .arg("python")
        .arg("-m")
        .arg("apps.openai_speech")
        .current_dir(&repo)
        .env("VIENEU_BACKEND", "onnx")
        .stdout(Stdio::null())
        .stderr(Stdio::null());

    #[cfg(windows)]
    {
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    let child = cmd
        .spawn()
        .map_err(|e| format!("Không khởi chạy được `uv run` cho VieNeu-TTS: {}", e))?;

    if let Ok(mut guard) = child_slot.lock() {
        *guard = Some(child);
    }

    Ok("Đang khởi động VieNeu-TTS Server ở chế độ nền (tự động nạp sẵn model 48kHz và tự tắt khi đóng app).".to_string())
}

#[cfg(not(mobile))]
pub fn shutdown_managed_server(child_slot: &Mutex<Option<Child>>) {
    if let Ok(mut guard) = child_slot.lock() {
        if let Some(mut child) = guard.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

#[cfg(not(mobile))]
pub fn start_local_server(repo_path: &str, base_url: &str) -> Result<String, String> {
    let slot = Mutex::new(None);
    let res = start_managed_server(repo_path, base_url, &slot);
    if let Ok(mut guard) = slot.lock() {
        let _ = guard.take();
    }
    res
}

#[cfg(mobile)]
pub fn start_local_server(_repo_path: &str, _base_url: &str) -> Result<String, String> {
    Err("Trên thiết bị di động không chạy server Python cục bộ. Hãy chọn VieNeu Cloud hoặc nhập địa chỉ IP LAN của máy tính chạy VieNeu-TTS (ví dụ http://192.168.1.x:8000/v1).".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn patches_streaming_wav_placeholder_sizes() {
        let mut wav = Vec::new();
        wav.extend_from_slice(b"RIFF");
        wav.extend_from_slice(&[0xFF, 0xFF, 0xFF, 0xFF]);
        wav.extend_from_slice(b"WAVEfmt ");
        wav.extend_from_slice(&16u32.to_le_bytes());
        wav.extend_from_slice(&1u16.to_le_bytes());
        wav.extend_from_slice(&1u16.to_le_bytes());
        wav.extend_from_slice(&48000u32.to_le_bytes());
        wav.extend_from_slice(&96000u32.to_le_bytes());
        wav.extend_from_slice(&2u16.to_le_bytes());
        wav.extend_from_slice(&16u16.to_le_bytes());
        wav.extend_from_slice(b"data");
        wav.extend_from_slice(&[0xFF, 0xFF, 0xFF, 0xFF]);
        wav.extend_from_slice(&[0u8; 400]); // 400 bytes PCM payload

        let fixed = fix_streaming_wav_header(wav);
        assert_eq!(fixed.len(), 444);
        assert_eq!(u32::from_le_bytes(fixed[4..8].try_into().unwrap()), 436);
        assert_eq!(u32::from_le_bytes(fixed[40..44].try_into().unwrap()), 400);
    }

    #[test]
    fn lists_all_25_preset_voices() {
        let voices = preset_voices();
        assert_eq!(voices.len(), 25);
        assert!(voices.iter().any(|v| v.id == "Mai Anh" && v.featured));
        assert!(voices.iter().any(|v| v.id == "Hải Đăng" && v.featured));
        assert!(voices.iter().any(|v| v.id == "Ngọc Huyền" && v.featured));
    }

    #[test]
    fn selects_voice_by_language_and_role() {
        let mut s = AiSettings::default();
        assert_eq!(select_voice(&s, Some("vi"), None), "Ngọc Huyền");
        assert_eq!(select_voice(&s, Some("en"), None), "Mai Anh");

        s.vieneu_voice_en = String::new();
        assert_eq!(select_voice(&s, Some("en"), Some("academic")), "Hải Đăng");
    }
}

