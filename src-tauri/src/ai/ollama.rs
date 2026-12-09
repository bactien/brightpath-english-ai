use reqwest::Client;
use serde_json::{json, Value};

pub async fn test_tags(client: &Client, base_url: &str, model: &str) -> Result<String, String> {
    let url = format!("{}/api/tags", base_url.trim_end_matches('/'));
    let resp = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("Không kết nối được Ollama tại {}: {}", base_url, e))?;

    if !resp.status().is_success() {
        return Err(format!("Ollama trả về mã lỗi {}", resp.status()));
    }

    let body: Value = resp
        .json()
        .await
        .map_err(|e| format!("Lỗi đọc danh sách model Ollama: {}", e))?;

    let models: Vec<&str> = body["models"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|m| m["name"].as_str())
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();

    if models.is_empty() {
        return Err("Ollama đang chạy nhưng chưa có model nào được pull (ví dụ: ollama pull llama3.1:8b).".to_string());
    }

    if models.iter().any(|m| m.starts_with(model.trim())) {
        Ok(format!("Kết nối Ollama thành công! Model '{}' đã sẵn sàng.", model))
    } else {
        Ok(format!(
            "Đã kết nối Ollama (có các model: {}). Lưu ý model '{}' chưa thấy trong danh sách.",
            models.join(", "),
            model
        ))
    }
}

pub async fn chat(
    client: &Client,
    base_url: &str,
    model: &str,
    system_prompt: &str,
    user_prompt: &str,
    json_mode: bool,
) -> Result<String, String> {
    let url = format!("{}/api/chat", base_url.trim_end_matches('/'));
    let mut body = json!({
        "model": model.trim(),
        "stream": false,
        "messages": [
            { "role": "system", "content": system_prompt },
            { "role": "user", "content": user_prompt }
        ]
    });
    if json_mode {
        body["format"] = json!("json");
    }

    let resp = client
        .post(&url)
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("Lỗi kết nối Ollama: {}", e))?;

    let status = resp.status();
    let payload: Value = resp
        .json()
        .await
        .map_err(|e| format!("Lỗi đọc phản hồi Ollama: {}", e))?;

    if !status.is_success() {
        return Err(format!("Ollama API ({}): {}", status, payload));
    }

    payload["message"]["content"]
        .as_str()
        .map(|s| s.to_string())
        .ok_or_else(|| "Ollama không trả về nội dung.".to_string())
}

