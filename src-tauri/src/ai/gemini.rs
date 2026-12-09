use reqwest::Client;
use serde_json::{json, Value};

pub async fn generate_text(
    client: &Client,
    api_key: &str,
    model: &str,
    system_prompt: &str,
    user_prompt: &str,
    json_mode: bool,
) -> Result<String, String> {
    let url = format!(
        "https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent?key={}",
        model.trim(),
        api_key.trim()
    );

    let mut generation_config = json!({
        "temperature": 0.4
    });
    if json_mode {
        generation_config["responseMimeType"] = json!("application/json");
    }

    let body = json!({
        "systemInstruction": {
            "parts": [{ "text": system_prompt }]
        },
        "contents": [{
            "role": "user",
            "parts": [{ "text": user_prompt }]
        }],
        "generationConfig": generation_config
    });

    let resp = client
        .post(&url)
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("Lỗi mạng Gemini: {}", e))?;

    let status = resp.status();
    let payload: Value = resp
        .json()
        .await
        .map_err(|e| format!("Lỗi đọc phản hồi Gemini: {}", e))?;

    if !status.is_success() {
        let msg = payload["error"]["message"]
            .as_str()
            .unwrap_or("Không rõ lỗi từ Gemini API");
        return Err(format!("Gemini API ({}): {}", status, msg));
    }

    payload["candidates"][0]["content"]["parts"][0]["text"]
        .as_str()
        .map(|s| s.to_string())
        .ok_or_else(|| "Gemini không trả về nội dung văn bản.".to_string())
}

pub async fn generate_with_audio(
    client: &Client,
    api_key: &str,
    model: &str,
    system_prompt: &str,
    user_prompt: &str,
    audio_base64: &str,
    mime_type: &str,
) -> Result<String, String> {
    let url = format!(
        "https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent?key={}",
        model.trim(),
        api_key.trim()
    );

    let body = json!({
        "systemInstruction": {
            "parts": [{ "text": system_prompt }]
        },
        "contents": [{
            "role": "user",
            "parts": [
                { "text": user_prompt },
                {
                    "inlineData": {
                        "mimeType": mime_type,
                        "data": audio_base64
                    }
                }
            ]
        }],
        "generationConfig": {
            "temperature": 0.2,
            "responseMimeType": "application/json"
        }
    });

    let resp = client
        .post(&url)
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("Lỗi mạng Gemini Audio: {}", e))?;

    let status = resp.status();
    let payload: Value = resp
        .json()
        .await
        .map_err(|e| format!("Lỗi đọc phản hồi Gemini Audio: {}", e))?;

    if !status.is_success() {
        let msg = payload["error"]["message"]
            .as_str()
            .unwrap_or("Không rõ lỗi từ Gemini Audio API");
        return Err(format!("Gemini Audio API ({}): {}", status, msg));
    }

    payload["candidates"][0]["content"]["parts"][0]["text"]
        .as_str()
        .map(|s| s.to_string())
        .ok_or_else(|| "Gemini không trả về kết quả phân tích âm thanh.".to_string())
}

