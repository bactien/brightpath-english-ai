use crate::models::{AiSettings, NativeVoiceInfo};
use futures_util::{SinkExt, StreamExt};
use sha2::{Digest, Sha256};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::time::timeout;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::http::HeaderValue;
use tokio_tungstenite::tungstenite::Message;
use uuid::Uuid;

const TRUSTED_CLIENT_TOKEN: &str = "6A5AA1D4EAFF4E9FB37E23D68491D6F4";
const WIN_EPOCH_OFFSET: u64 = 11_644_473_600;
const CHROMIUM_VERSIONS: &[&str] = &["143.0.3650.75", "130.0.2849.68"];

fn nv(
    id: &str,
    name: &str,
    locale: &str,
    accent_label: &str,
    gender: &str,
    recommended_level: &str,
    description_vi: &str,
    featured: bool,
) -> NativeVoiceInfo {
    NativeVoiceInfo {
        id: id.to_string(),
        name: name.to_string(),
        locale: locale.to_string(),
        accent_label: accent_label.to_string(),
        gender: gender.to_string(),
        recommended_level: recommended_level.to_string(),
        description_vi: description_vi.to_string(),
        featured,
    }
}

/// Curated catalog of 14 native neural voices (US, UK, AU English + Vietnamese Neural fallback).
pub fn preset_native_voices() -> Vec<NativeVoiceInfo> {
    vec![
        nv(
            "en-US-AnaNeural",
            "Ana (US • Kids Friendly)",
            "en-US",
            "Anh - Mỹ",
            "Nữ",
            "cap1",
            "Giọng ấm áp, tươi sáng, phát âm rõ từng âm — lý tưởng cho Cấp 1",
            true,
        ),
        nv(
            "en-US-JennyNeural",
            "Jenny (US • Teacher)",
            "en-US",
            "Anh - Mỹ",
            "Nữ",
            "cap1",
            "Giọng cô giáo Mỹ thân thiện, nhịp điệu đều dễ bắt chước",
            true,
        ),
        nv(
            "en-US-AriaNeural",
            "Aria (US • Conversational)",
            "en-US",
            "Anh - Mỹ",
            "Nữ",
            "cap2",
            "Giọng Mỹ tự nhiên, năng động — tuyệt vời cho giao tiếp THCS",
            true,
        ),
        nv(
            "en-US-GuyNeural",
            "Guy (US • Warm Male)",
            "en-US",
            "Anh - Mỹ",
            "Nam",
            "cap2",
            "Giọng nam Anh-Mỹ thân thiện, rõ âm cuối",
            true,
        ),
        nv(
            "en-US-AvaMultilingualNeural",
            "Ava (US • Native Pro)",
            "en-US",
            "Anh - Mỹ",
            "Nữ",
            "cap3",
            "Giọng nữ bản xứ thế hệ mới siêu tự nhiên — hợp Cấp 2–3 & IELTS",
            true,
        ),
        nv(
            "en-US-AndrewMultilingualNeural",
            "Andrew (US • Executive)",
            "en-US",
            "Anh - Mỹ",
            "Nam",
            "cap3",
            "Giọng nam bản xứ chuyên nghiệp — lý tưởng phỏng vấn & thuyết trình THPT",
            true,
        ),
        nv(
            "en-GB-MaisieNeural",
            "Maisie (UK • Young)",
            "en-GB",
            "Anh - Anh",
            "Nữ",
            "cap1",
            "Giọng Anh-Anh tươi vui, thân thiện cho học sinh Tiểu học",
            true,
        ),
        nv(
            "en-GB-SoniaNeural",
            "Sonia (UK • Modern RP)",
            "en-GB",
            "Anh - Anh",
            "Nữ",
            "cap2",
            "Giọng Anh-Anh chuẩn hiện đại, sắc nét — hợp luyện nghe THCS",
            true,
        ),
        nv(
            "en-GB-RyanNeural",
            "Ryan (UK • Clear Male)",
            "en-GB",
            "Anh - Anh",
            "Nam",
            "cap2",
            "Giọng nam Anh-Anh điềm đạm, chuẩn Cambridge",
            true,
        ),
        nv(
            "en-GB-LibbyNeural",
            "Libby (UK • Academic)",
            "en-GB",
            "Anh - Anh",
            "Nữ",
            "cap3",
            "Giọng Anh-Anh thanh lịch, rõ trọng âm — hợp đọc hiểu học thuật THPT",
            true,
        ),
        nv(
            "en-AU-NatashaNeural",
            "Natasha (AU • Friendly)",
            "en-AU",
            "Anh - Úc",
            "Nữ",
            "cap2",
            "Giọng Anh-Úc thân thiện, giúp làm quen đa dạng ngữ âm quốc tế",
            true,
        ),
        nv(
            "en-AU-WilliamNeural",
            "William (AU • Natural)",
            "en-AU",
            "Anh - Úc",
            "Nam",
            "cap3",
            "Giọng nam Anh-Úc tự nhiên, tốc độ rõ ràng",
            false,
        ),
        nv(
            "vi-VN-HoaiMyNeural",
            "Hoài My (Việt • Neural)",
            "vi-VN",
            "Tiếng Việt",
            "Nữ",
            "all",
            "Giọng nữ Tiếng Việt Neural mượt mà — dự phòng siêu nhanh khi chưa bật VieNeu-TTS",
            true,
        ),
        nv(
            "vi-VN-NamMinhNeural",
            "Nam Minh (Việt • Neural)",
            "vi-VN",
            "Tiếng Việt",
            "Nam",
            "all",
            "Giọng nam Tiếng Việt Neural chuẩn mực",
            false,
        ),
    ]
}

/// Selects the optimal native neural voice based on language, accent, school role, and user override.
pub fn select_native_voice(
    settings: &AiSettings,
    lang: Option<&str>,
    accent: &str,
    voice_role: Option<&str>,
) -> String {
    if lang == Some("vi") {
        return match voice_role {
            Some("academic") => "vi-VN-NamMinhNeural".to_string(),
            _ => "vi-VN-HoaiMyNeural".to_string(),
        };
    }

    let configured = settings.native_voice_en.trim();
    if let Some(explicit) = voice_role {
        if explicit.contains("Neural") {
            return explicit.to_string();
        }
    }
    if !configured.is_empty() && !configured.eq_ignore_ascii_case("auto") {
        return configured.to_string();
    }

    match (accent, voice_role) {
        ("en-GB", Some("kid_friendly")) => "en-GB-MaisieNeural".to_string(),
        ("en-GB", Some("academic")) => "en-GB-LibbyNeural".to_string(),
        ("en-GB", _) => "en-GB-SoniaNeural".to_string(),
        ("en-AU", _) => "en-AU-NatashaNeural".to_string(),
        (_, Some("kid_friendly")) => "en-US-AnaNeural".to_string(),
        (_, Some("academic")) => "en-US-AndrewMultilingualNeural".to_string(),
        _ => "en-US-AriaNeural".to_string(),
    }
}

/// Assigns distinct native Edge Neural voices across dialogue speakers (`en-US`, `en-GB`, `en-AU`).
pub fn select_dialogue_voice(
    speaker_name: &str,
    default_accent: &str,
    speaker_index: usize,
) -> String {
    let lower = speaker_name.trim().to_lowercase();
    let is_male = [
        "tom", "nam", "minh", "hung", "phong", "ryan", "guy", "ben", "alex", "david", "john",
        "mr.", "dad", "father", "brother", "grandpa", "uncle", "peter", "nick", "tony", "leo",
        "william", "andrew",
    ]
    .iter()
    .any(|hint| lower == *hint || lower.starts_with(hint) || lower.contains(&format!(" {}", hint)));

    if is_male {
        match (default_accent, speaker_index % 3) {
            ("en-GB", 0) => "en-GB-RyanNeural".to_string(),
            ("en-GB", 1) => "en-US-GuyNeural".to_string(),
            ("en-GB", _) => "en-AU-WilliamNeural".to_string(),
            (_, 0) => "en-US-GuyNeural".to_string(),
            (_, 1) => "en-GB-RyanNeural".to_string(),
            _ => "en-US-AndrewMultilingualNeural".to_string(),
        }
    } else {
        match (default_accent, speaker_index % 4) {
            ("en-GB", 0) => "en-GB-SoniaNeural".to_string(),
            ("en-GB", 1) => "en-US-AriaNeural".to_string(),
            ("en-GB", 2) => "en-GB-LibbyNeural".to_string(),
            ("en-GB", _) => "en-AU-NatashaNeural".to_string(),
            (_, 0) => "en-US-AriaNeural".to_string(),
            (_, 1) => "en-GB-SoniaNeural".to_string(),
            (_, 2) => "en-US-JennyNeural".to_string(),
            _ => "en-AU-NatashaNeural".to_string(),
        }
    }
}

/// Builds clean Edge Neural SSML with prosody rate percentage (default `+0%`).
pub fn build_edge_ssml(text: &str, voice_short_name: &str, rate_percent: i32) -> String {
    let locale = locale_from_voice(voice_short_name);
    let clamped = rate_percent.clamp(-40, 40);
    let rate_str = if clamped >= 0 {
        format!("+{}%", clamped)
    } else {
        format!("{}%", clamped)
    };
    format!(
        "<speak version='1.0' xmlns='http://www.w3.org/2001/10/synthesis' xml:lang='{}'><voice name='{}'><prosody pitch='+0Hz' rate='{}' volume='+0%'>{}</prosody></voice></speak>",
        locale,
        voice_short_name,
        rate_str,
        escape_xml(text)
    )
}

/// Generates Microsoft Edge Read Aloud `Sec-MS-GEC` SHA-256 token for a given Unix timestamp (seconds).
pub fn generate_sec_ms_gec(unix_seconds: u64) -> String {
    let mut ticks = unix_seconds + WIN_EPOCH_OFFSET;
    ticks -= ticks % 300;
    let ticks_100ns = ticks.saturating_mul(10_000_000);
    let payload = format!("{}{}", ticks_100ns, TRUSTED_CLIENT_TOKEN);
    let mut hasher = Sha256::new();
    hasher.update(payload.as_bytes());
    format!("{:X}", hasher.finalize())
}

fn escape_xml(input: &str) -> String {
    input
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

fn locale_from_voice(voice_short_name: &str) -> String {
    let parts: Vec<&str> = voice_short_name.split('-').collect();
    if parts.len() >= 2 {
        format!("{}-{}", parts[0], parts[1])
    } else {
        "en-US".to_string()
    }
}

/// Synthesizes native neural MP3 audio via Microsoft Edge Neural TTS WebSocket (free, no API key).
/// Always generates at standard 1.0x rate so one cached MP3 smoothly serves 0.75x / 1.0x / 1.25x.
pub async fn synthesize_mp3_bytes(text: &str, voice_short_name: &str) -> Result<Vec<u8>, String> {
    let clean = text.trim();
    if clean.is_empty() {
        return Err("Nội dung đọc trống.".to_string());
    }

    let now_secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);

    let mut last_err = String::new();
    for version in CHROMIUM_VERSIONS {
        match timeout(
            Duration::from_secs(12),
            synthesize_once(clean, voice_short_name, version, now_secs),
        )
        .await
        {
            Ok(Ok(bytes)) if !bytes.is_empty() => return Ok(bytes),
            Ok(Ok(_)) => last_err = "Edge Neural TTS trả về luồng âm thanh rỗng.".to_string(),
            Ok(Err(e)) => last_err = e,
            Err(_) => last_err = "Edge Neural TTS quá thời gian phản hồi (timeout 12s).".to_string(),
        }
    }

    Err(last_err)
}

async fn synthesize_once(
    text: &str,
    voice_short_name: &str,
    chromium_version: &str,
    unix_secs: u64,
) -> Result<Vec<u8>, String> {
    let conn_id = Uuid::new_v4().simple().to_string();
    let muid = Uuid::new_v4().simple().to_string().to_uppercase();
    let sec_ms_gec = generate_sec_ms_gec(unix_secs);
    let sec_ms_gec_version = format!("1-{}", chromium_version);
    let major = chromium_version.split('.').next().unwrap_or("143");

    let url = format!(
        "wss://speech.platform.bing.com/consumer/speech/synthesize/readaloud/edge/v1?TrustedClientToken={}&Sec-MS-GEC={}&Sec-MS-GEC-Version={}&ConnectionId={}",
        TRUSTED_CLIENT_TOKEN, sec_ms_gec, sec_ms_gec_version, conn_id
    );

    let mut req = url
        .into_client_request()
        .map_err(|e| format!("Lỗi tạo yêu cầu WebSocket Edge TTS: {}", e))?;

    let ua = format!(
        "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/{}.0.0.0 Safari/537.36 Edg/{}.0.0.0",
        major, major
    );
    let headers = req.headers_mut();
    headers.insert("Pragma", HeaderValue::from_static("no-cache"));
    headers.insert("Cache-Control", HeaderValue::from_static("no-cache"));
    headers.insert(
        "Origin",
        HeaderValue::from_static("chrome-extension://jdiccldimpdaibmpdkjnbmckianbfold"),
    );
    headers.insert(
        "User-Agent",
        HeaderValue::from_str(&ua).map_err(|e| e.to_string())?,
    );
    headers.insert(
        "Cookie",
        HeaderValue::from_str(&format!("muid={};", muid)).map_err(|e| e.to_string())?,
    );

    let (mut ws, _) = tokio_tungstenite::connect_async(req)
        .await
        .map_err(|e| format!("Lỗi kết nối Edge Neural TTS: {}", e))?;

    let config_msg = "Content-Type:application/json; charset=utf-8\r\nPath:speech.config\r\n\r\n{\"context\":{\"synthesis\":{\"audio\":{\"metadataoptions\":{\"sentenceBoundaryEnabled\":\"false\",\"wordBoundaryEnabled\":\"false\"},\"outputFormat\":\"audio-24khz-48kbitrate-mono-mp3\"}}}}";
    ws.send(Message::Text(config_msg.to_string()))
        .await
        .map_err(|e| format!("Lỗi gửi speech.config: {}", e))?;

    let req_id = Uuid::new_v4().simple().to_string();
    let ssml = build_edge_ssml(text, voice_short_name, 0);
    let ssml_msg = format!(
        "X-RequestId:{}\r\nContent-Type:application/ssml+xml\r\nPath:ssml\r\n\r\n{}",
        req_id, ssml
    );
    ws.send(Message::Text(ssml_msg))
        .await
        .map_err(|e| format!("Lỗi gửi SSML: {}", e))?;

    let mut audio_bytes: Vec<u8> = Vec::with_capacity(16384);
    while let Some(frame) = ws.next().await {
        match frame {
            Ok(Message::Binary(bin)) => {
                if bin.len() > 2 {
                    let header_len = u16::from_be_bytes([bin[0], bin[1]]) as usize;
                    let data_start = 2 + header_len;
                    if data_start < bin.len() {
                        let header_str = String::from_utf8_lossy(&bin[2..data_start]);
                        if header_str.contains("Path:audio") {
                            audio_bytes.extend_from_slice(&bin[data_start..]);
                        }
                    }
                }
            }
            Ok(Message::Text(txt)) => {
                if txt.contains("Path:turn.end") {
                    break;
                }
            }
            Ok(Message::Close(_)) => break,
            Err(e) => return Err(format!("Lỗi đọc luồng Edge TTS: {}", e)),
            _ => {}
        }
    }

    let _ = ws.close(None).await;
    Ok(audio_bytes)
}

pub async fn test_connection(settings: &AiSettings) -> Result<String, String> {
    let voice = select_native_voice(settings, Some("en"), &settings.default_accent, None);
    let bytes = synthesize_mp3_bytes("Hello! Ready to practice English.", &voice).await?;
    Ok(format!(
        "Giọng Bản Xứ Edge Neural ({}) sẵn sàng! ({} KB MP3 HD)",
        voice,
        (bytes.len() / 1024).max(1)
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalogs_at_least_12_native_english_voices_plus_vietnamese() {
        let voices = preset_native_voices();
        assert!(voices.len() >= 14);
        assert!(voices.iter().any(|v| v.id == "en-US-AnaNeural"));
        assert!(voices.iter().any(|v| v.id == "en-US-AndrewMultilingualNeural"));
        assert!(voices.iter().any(|v| v.id == "en-GB-SoniaNeural"));
        assert!(voices.iter().any(|v| v.id == "en-AU-NatashaNeural"));
        assert!(voices.iter().any(|v| v.id == "vi-VN-HoaiMyNeural"));
    }

    #[test]
    fn selects_native_voice_by_lang_accent_role_and_override() {
        let mut s = AiSettings::default();
        s.native_voice_en = "auto".to_string();
        assert_eq!(
            select_native_voice(&s, Some("en"), "en-US", Some("kid_friendly")),
            "en-US-AnaNeural"
        );
        assert_eq!(
            select_native_voice(&s, Some("en"), "en-US", Some("academic")),
            "en-US-AndrewMultilingualNeural"
        );
        assert_eq!(
            select_native_voice(&s, Some("en"), "en-GB", Some("kid_friendly")),
            "en-GB-MaisieNeural"
        );
        assert_eq!(
            select_native_voice(&s, Some("en"), "en-GB", None),
            "en-GB-SoniaNeural"
        );
        assert_eq!(
            select_native_voice(&s, Some("vi"), "en-US", None),
            "vi-VN-HoaiMyNeural"
        );

        s.native_voice_en = "en-AU-NatashaNeural".to_string();
        assert_eq!(
            select_native_voice(&s, Some("en"), "en-US", Some("kid_friendly")),
            "en-AU-NatashaNeural"
        );
    }

    #[test]
    fn generates_64_char_uppercase_hex_sec_ms_gec() {
        let t1 = generate_sec_ms_gec(1_700_000_105);
        let t2 = generate_sec_ms_gec(1_700_000_250);
        assert_eq!(t1.len(), 64);
        assert!(t1.chars().all(|c| c.is_ascii_hexdigit() && !c.is_ascii_lowercase()));
        assert_eq!(t1, t2);
    }

    #[test]
    fn supports_explicit_neural_voice_multi_speaker_dialogue_and_ssml_prosody() {
        let s = AiSettings::default();
        assert_eq!(
            select_native_voice(&s, Some("en"), "en-US", Some("en-GB-RyanNeural")),
            "en-GB-RyanNeural"
        );
        let female_us = select_dialogue_voice("Emma", "en-US", 0);
        let male_gb = select_dialogue_voice("Tom", "en-US", 1);
        assert_eq!(female_us, "en-US-AriaNeural");
        assert_eq!(male_gb, "en-GB-RyanNeural");

        let ssml = build_edge_ssml("Hello & welcome!", "en-GB-SoniaNeural", -15);
        assert!(ssml.contains("xml:lang='en-GB'"));
        assert!(ssml.contains("rate='-15%'"));
        assert!(ssml.contains("Hello &amp; welcome!"));
    }
}

