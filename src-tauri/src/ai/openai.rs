use base64::{engine::general_purpose::STANDARD, Engine};
use reqwest::multipart::{Form, Part};
use reqwest::Client;
use serde_json::{json, Value};

pub async fn chat_completion(
    client: &Client,
    base_url: &str,
    api_key: &str,
    model: &str,
    system_prompt: &str,
    user_prompt: &str,
    json_mode: bool,
) -> Result<String, String> {
    let endpoint = format!("{}/chat/completions", base_url.trim_end_matches('/'));
    let mut body = json!({
        "model": model.trim(),
        "temperature": 0.4,
        "messages": [
            { "role": "system", "content": system_prompt },
            { "role": "user", "content": user_prompt }
        ]
    });
    if json_mode {
        body["response_format"] = json!({ "type": "json_object" });
    }

    let resp = client
        .post(&endpoint)
        .bearer_auth(api_key.trim())
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("Lỗi kết nối OpenAI: {}", e))?;

    let status = resp.status();
    let payload: Value = resp
        .json()
        .await
        .map_err(|e| format!("Lỗi đọc phản hồi OpenAI: {}", e))?;

    if !status.is_success() {
        let msg = payload["error"]["message"]
            .as_str()
            .unwrap_or("Không rõ lỗi OpenAI API");
        return Err(format!("OpenAI API ({}): {}", status, msg));
    }

    payload["choices"][0]["message"]["content"]
        .as_str()
        .map(|s| s.to_string())
        .ok_or_else(|| "OpenAI không trả về nội dung.".to_string())
}

pub async fn transcribe_wav(
    client: &Client,
    base_url: &str,
    api_key: &str,
    audio_base64: &str,
) -> Result<String, String> {
    let bytes = STANDARD
        .decode(audio_base64)
        .map_err(|e| format!("Audio base64 không hợp lệ: {}", e))?;

    let part = Part::bytes(bytes)
        .file_name("recording.wav")
        .mime_str("audio/wav")
        .map_err(|e| format!("MIME audio lỗi: {}", e))?;

    let form = Form::new()
        .part("file", part)
        .text("model", "whisper-1")
        .text("language", "en");

    let endpoint = format!("{}/audio/transcriptions", base_url.trim_end_matches('/'));
    let resp = client
        .post(&endpoint)
        .bearer_auth(api_key.trim())
        .multipart(form)
        .send()
        .await
        .map_err(|e| format!("Lỗi kết nối Whisper STT: {}", e))?;

    let status = resp.status();
    let payload: Value = resp
        .json()
        .await
        .map_err(|e| format!("Lỗi đọc phản hồi Whisper STT: {}", e))?;

    if !status.is_success() {
        let msg = payload["error"]["message"]
            .as_str()
            .unwrap_or("Không thể nhận dạng giọng nói");
        return Err(format!("Whisper STT ({}): {}", status, msg));
    }

    Ok(payload["text"].as_str().unwrap_or("").trim().to_string())
}

pub async fn generate_speech_mp3(
    client: &Client,
    base_url: &str,
    api_key: &str,
    text: &str,
    accent: &str,
    speed: f64,
    voice_role: Option<&str>,
) -> Result<String, String> {
    let endpoint = format!("{}/audio/speech", base_url.trim_end_matches('/'));
    let voice = match (accent, voice_role) {
        ("en-GB", _) => "fable",
        (_, Some("kid_friendly")) => "nova",
        (_, Some("academic")) => "onyx",
        _ => "alloy",
    };
    let clamped_speed = speed.clamp(0.6, 1.5);

    let body = json!({
        "model": "tts-1",
        "input": text,
        "voice": voice,
        "speed": clamped_speed,
        "response_format": "mp3"
    });

    let resp = client
        .post(&endpoint)
        .bearer_auth(api_key.trim())
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("Lỗi kết nối OpenAI TTS: {}", e))?;

    let status = resp.status();
    if !status.is_success() {
        let err_txt = resp.text().await.unwrap_or_default();
        return Err(format!("OpenAI TTS ({}): {}", status, err_txt));
    }

    let bytes = resp
        .bytes()
        .await
        .map_err(|e| format!("Lỗi tải audio TTS: {}", e))?;
    Ok(STANDARD.encode(&bytes))
}

