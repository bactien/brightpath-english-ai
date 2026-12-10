pub mod gemini;
pub mod native_tts;
pub mod ollama;
pub mod openai;
pub mod tts_cache;
pub mod vieneu;

use crate::grammar::{generate_offline_grammar_drill, offline_explain_grammar_mistake};
use crate::guided_tutor::{evaluate_guided_tutor_turn_offline, parse_guided_tutor_json};
use crate::models::{
    AiSettings, ChatMessageRecord, CreateCustomRoleplayInput, GrammarExercise,
    GrammarMistakeExplainResponse, GuidedTutorStep, GuidedTutorTrack,
    GuidedTutorTurnInput, GuidedTutorTurnResponse, LessonRecord, PronunciationFeedback,
    ReadingWordLookup, RoleplayHint, RoleplaySessionSummary, RoleplayTurnInput,
    RoleplayTurnResponse, TtsAudioResponse, TtsEngineStatus, UsefulPhraseItem,
    WordPronunciationScore, WritingCorrection, WritingCriteria, WritingFeedback,
};
use crate::phonetics::{evaluate_pronunciation_offline, evaluate_writing_offline};
use crate::roleplay_offline::{generate_offline_roleplay_turn, summarize_session_offline};
use crate::safety::{build_tutor_system_prompt, check_child_safety};
use base64::{engine::general_purpose::STANDARD, Engine};
use reqwest::Client;
use serde_json::{json, Value};
use std::sync::Arc;
use std::time::Duration;
use tts_cache::TtsCache;
use uuid::Uuid;

pub struct AiService {
    client: Client,
    tts_cache: Arc<TtsCache>,
}

impl AiService {
    pub fn new() -> Self {
        Self::with_cache(Arc::new(TtsCache::in_memory_only()))
    }

    pub fn with_cache(tts_cache: Arc<TtsCache>) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(45))
            .build()
            .unwrap_or_else(|_| Client::new());
        Self { client, tts_cache }
    }

    pub async fn test_connection(&self, settings: &AiSettings) -> Result<String, String> {
        match settings.provider.as_str() {
            "offline" => Ok(
                "Chế độ Offline Curriculum đang hoạt động bình thường với đầy đủ bài học mẫu Cấp 1–2–3."
                    .to_string(),
            ),
            "gemini" => {
                if settings.gemini_api_key.trim().is_empty() {
                    return Err("Vui lòng nhập Google Gemini API Key trước khi kiểm tra.".to_string());
                }
                let reply = gemini::generate_text(
                    &self.client,
                    &settings.gemini_api_key,
                    &settings.gemini_model,
                    "You are a concise test assistant.",
                    "Reply with exactly: Gemini connection OK",
                    false,
                )
                .await?;
                Ok(format!(
                    "Kết nối Google Gemini ({}) thành công: {}",
                    settings.gemini_model,
                    reply.trim()
                ))
            }
            "openai" => {
                if settings.openai_api_key.trim().is_empty() {
                    return Err("Vui lòng nhập OpenAI API Key trước khi kiểm tra.".to_string());
                }
                let reply = openai::chat_completion(
                    &self.client,
                    &settings.openai_base_url,
                    &settings.openai_api_key,
                    &settings.openai_model,
                    "You are a concise test assistant.",
                    "Reply with exactly: OpenAI connection OK",
                    false,
                )
                .await?;
                Ok(format!(
                    "Kết nối OpenAI ({}) thành công: {}",
                    settings.openai_model,
                    reply.trim()
                ))
            }
            "ollama" => ollama::test_tags(&self.client, &settings.ollama_url, &settings.ollama_model).await,
            other => Err(format!("Nhà cung cấp AI không hợp lệ: {}", other)),
        }
    }

    async fn call_llm_json(
        &self,
        settings: &AiSettings,
        system_prompt: &str,
        user_prompt: &str,
    ) -> Result<(Value, String), String> {
        let raw = match settings.provider.as_str() {
            "gemini" => {
                if settings.gemini_api_key.trim().is_empty() {
                    return Err("Chưa cấu hình Gemini API Key.".to_string());
                }
                (
                    gemini::generate_text(
                        &self.client,
                        &settings.gemini_api_key,
                        &settings.gemini_model,
                        system_prompt,
                        user_prompt,
                        true,
                    )
                    .await?,
                    format!("gemini:{}", settings.gemini_model),
                )
            }
            "openai" => {
                if settings.openai_api_key.trim().is_empty() {
                    return Err("Chưa cấu hình OpenAI API Key.".to_string());
                }
                (
                    openai::chat_completion(
                        &self.client,
                        &settings.openai_base_url,
                        &settings.openai_api_key,
                        &settings.openai_model,
                        system_prompt,
                        user_prompt,
                        true,
                    )
                    .await?,
                    format!("openai:{}", settings.openai_model),
                )
            }
            "ollama" => (
                ollama::chat(
                    &self.client,
                    &settings.ollama_url,
                    &settings.ollama_model,
                    system_prompt,
                    user_prompt,
                    true,
                )
                .await?,
                format!("ollama:{}", settings.ollama_model),
            ),
            _ => return Err("offline".to_string()),
        };

        let parsed = extract_json_value(&raw.0)?;
        Ok((parsed, raw.1))
    }

    pub async fn roleplay_turn(
        &self,
        settings: &AiSettings,
        input: &RoleplayTurnInput,
        history: &[ChatMessageRecord],
    ) -> RoleplayTurnResponse {
        let mut student_text = input.user_message.trim().to_string();

        if !student_text.is_empty() {
            let safety = check_child_safety(&student_text, &input.school_level);
            if !safety.allowed {
                return safety_redirect_response(safety.redirect_message_vi);
            }
        }

        // 1. Gemini direct multimodal WAV audio roleplay in one low-latency turn
        if settings.provider == "gemini" && !settings.gemini_api_key.trim().is_empty() {
            if let Some(ref audio_b64) = input.audio_base64 {
                if !audio_b64.is_empty() {
                    let sys = build_tutor_system_prompt(&input.school_level, "voice_roleplay_conversation");
                    let prompt = build_roleplay_prompt(
                        input,
                        history,
                        if student_text.is_empty() {
                            "[Listen carefully to the student's attached audio recording and transcribe it into userTranscript]"
                        } else {
                            &student_text
                        },
                        true,
                    );

                    match gemini::generate_with_audio(
                        &self.client,
                        &settings.gemini_api_key,
                        &settings.gemini_model,
                        &sys,
                        &prompt,
                        audio_b64,
                        "audio/wav",
                    )
                    .await
                    {
                        Ok(raw) => {
                            if let Ok(val) = extract_json_value(&raw) {
                                let transcript = val["userTranscript"]
                                    .as_str()
                                    .unwrap_or(&student_text)
                                    .trim()
                                    .to_string();
                                let audio_safety = check_child_safety(&transcript, &input.school_level);
                                if !audio_safety.allowed {
                                    return safety_redirect_response(audio_safety.redirect_message_vi);
                                }
                                return parse_roleplay_json(
                                    &val,
                                    &transcript,
                                    &format!("gemini-voice:{}", settings.gemini_model),
                                );
                            }
                        }
                        Err(err) => {
                            let mut local_input = input.clone();
                            local_input.user_message = if student_text.is_empty() {
                                "Hello!".to_string()
                            } else {
                                student_text
                            };
                            return generate_offline_roleplay_turn(&local_input, history, Some(err));
                        }
                    }
                }
            }
        }

        // 2. OpenAI Whisper STT transcription when audio is provided without text
        let mut stt_provider_note: Option<String> = None;
        if settings.provider == "openai"
            && !settings.openai_api_key.trim().is_empty()
            && student_text.is_empty()
        {
            if let Some(ref audio_b64) = input.audio_base64 {
                if !audio_b64.is_empty() {
                    match openai::transcribe_wav(
                        &self.client,
                        &settings.openai_base_url,
                        &settings.openai_api_key,
                        audio_b64,
                    )
                    .await
                    {
                        Ok(transcribed) if !transcribed.trim().is_empty() => {
                            student_text = transcribed;
                            stt_provider_note = Some("whisper".to_string());
                        }
                        Ok(_) => {}
                        Err(e) => {
                            let mut local_input = input.clone();
                            local_input.user_message = "Hello!".to_string();
                            return generate_offline_roleplay_turn(&local_input, history, Some(e));
                        }
                    }
                }
            }
        }

        if !student_text.is_empty() {
            let safety = check_child_safety(&student_text, &input.school_level);
            if !safety.allowed {
                return safety_redirect_response(safety.redirect_message_vi);
            }
        }

        if student_text.is_empty() {
            return RoleplayTurnResponse {
                user_transcript: String::new(),
                reply_en: "I didn't quite hear words clearly—could you speak a bit closer to the microphone or type your message?".to_string(),
                reply_vi: "Gia sư chưa nghe rõ lời bạn nói—bạn hãy nói gần micro hơn hoặc gõ tin nhắn nhé!".to_string(),
                hints: vec![
                    RoleplayHint {
                        en: "Hello! Nice to meet you.".into(),
                        vi: "Xin chào! Rất vui được gặp bạn.".into(),
                    },
                ],
                feedback_vi: Some("Chế độ Offline hoặc Ollama không hỗ trợ tự dịch file WAV nếu trình duyệt không hỗ trợ WebSpeech. Hãy gõ câu trả lời hoặc bật Gemini/OpenAI để chat bằng giọng nói trực tiếp!".to_string()),
                corrected_en: None,
                native_upgrade_en: None,
                pronunciation_note_vi: None,
                newly_completed_goals: vec![],
                safety_flagged: false,
                provider_used: settings.provider.clone(),
            };
        }

        let mut normalized_input = input.clone();
        normalized_input.user_message = student_text.clone();

        if settings.provider == "offline" {
            return generate_offline_roleplay_turn(&normalized_input, history, None);
        }

        let sys = build_tutor_system_prompt(&input.school_level, "roleplay_conversation");
        let user_prompt = build_roleplay_prompt(&normalized_input, history, &student_text, false);

        match self.call_llm_json(settings, &sys, &user_prompt).await {
            Ok((val, used)) => {
                let label = if stt_provider_note.is_some() {
                    format!("whisper+{}", used)
                } else {
                    used
                };
                parse_roleplay_json(&val, &student_text, &label)
            }
            Err(err) => generate_offline_roleplay_turn(&normalized_input, history, Some(err)),
        }
    }

    pub async fn guided_tutor_turn(
        &self,
        settings: &AiSettings,
        input: &GuidedTutorTurnInput,
        track: &GuidedTutorTrack,
    ) -> GuidedTutorTurnResponse {
        let step_idx = (input.step_index.max(1) as usize).min(track.steps.len().max(1));
        let current_step = &track.steps[step_idx - 1];
        let next_step = track.steps.get(step_idx);

        let mut student_text = input.user_message.trim().to_string();
        if !student_text.is_empty() {
            let safety = check_child_safety(&student_text, &input.school_level);
            if !safety.allowed {
                return evaluate_guided_tutor_turn_offline(
                    input,
                    current_step,
                    next_step,
                    "safety-guard",
                );
            }
        }

        // Gemini multimodal direct WAV audio 1-on-1 teacher analysis
        if settings.provider == "gemini" && !settings.gemini_api_key.trim().is_empty() {
            if let Some(ref audio_b64) = input.audio_base64 {
                if !audio_b64.is_empty() {
                    let sys = build_tutor_system_prompt(&input.school_level, "guided_voice_teacher");
                    let prompt = build_guided_tutor_prompt(input, track, current_step, true);
                    let mime = input
                        .audio_mime_type
                        .as_deref()
                        .unwrap_or("audio/wav");

                    match gemini::generate_with_audio(
                        &self.client,
                        &settings.gemini_api_key,
                        &settings.gemini_model,
                        &sys,
                        &prompt,
                        audio_b64,
                        mime,
                    )
                    .await
                    {
                        Ok(raw) => {
                            if let Ok(val) = extract_json_value(&raw) {
                                let transcript = val["transcript"]
                                    .as_str()
                                    .unwrap_or(&student_text)
                                    .trim()
                                    .to_string();
                                if !transcript.is_empty() {
                                    let safety = check_child_safety(&transcript, &input.school_level);
                                    if !safety.allowed {
                                        let mut unsafe_input = input.clone();
                                        unsafe_input.user_message = transcript;
                                        return evaluate_guided_tutor_turn_offline(
                                            &unsafe_input,
                                            current_step,
                                            next_step,
                                            "safety-guard",
                                        );
                                    }
                                }
                                let mut normalized = input.clone();
                                if !transcript.is_empty() {
                                    normalized.user_message = transcript;
                                }
                                let fallback = evaluate_guided_tutor_turn_offline(
                                    &normalized,
                                    current_step,
                                    next_step,
                                    &format!("gemini-voice:{}", settings.gemini_model),
                                );
                                return parse_guided_tutor_json(
                                    &val,
                                    fallback,
                                    current_step,
                                    next_step,
                                    &format!("gemini-voice:{}", settings.gemini_model),
                                );
                            }
                        }
                        Err(_) => {
                            // Fall through to text/offline baseline cleanly
                        }
                    }
                }
            }
        }

        // OpenAI Whisper STT when audio is provided without transcript
        let mut stt_used = false;
        if settings.provider == "openai"
            && !settings.openai_api_key.trim().is_empty()
            && student_text.is_empty()
        {
            if let Some(ref audio_b64) = input.audio_base64 {
                if !audio_b64.is_empty() {
                    if let Ok(transcribed) = openai::transcribe_wav(
                        &self.client,
                        &settings.openai_base_url,
                        &settings.openai_api_key,
                        audio_b64,
                    )
                    .await
                    {
                        if !transcribed.trim().is_empty() {
                            student_text = transcribed;
                            stt_used = true;
                        }
                    }
                }
            }
        }

        let mut normalized_input = input.clone();
        normalized_input.user_message = student_text.clone();

        let fallback = evaluate_guided_tutor_turn_offline(
            &normalized_input,
            current_step,
            next_step,
            &settings.provider,
        );

        if settings.provider == "offline" || student_text.is_empty() {
            return fallback;
        }

        let sys = build_tutor_system_prompt(&input.school_level, "guided_voice_teacher");
        let user_prompt = build_guided_tutor_prompt(&normalized_input, track, current_step, false);

        match self.call_llm_json(settings, &sys, &user_prompt).await {
            Ok((val, used)) => {
                let label = if stt_used {
                    format!("whisper+{}", used)
                } else {
                    used
                };
                parse_guided_tutor_json(&val, fallback, current_step, next_step, &label)
            }
            Err(_) => fallback,
        }
    }

    pub async fn grade_writing(
        &self,
        settings: &AiSettings,
        school_level: &str,
        prompt_title: &str,
        submitted_text: &str,
    ) -> WritingFeedback {
        let safety = check_child_safety(submitted_text, school_level);
        if !safety.allowed {
            return WritingFeedback {
                overall_score: 0,
                criteria: WritingCriteria {
                    task_response: 0,
                    coherence: 0,
                    vocabulary: 0,
                    grammar: 0,
                },
                summary_vi: safety
                    .redirect_message_vi
                    .unwrap_or_else(|| "Nội dung không phù hợp môi trường học đường.".to_string()),
                corrections: vec![],
                paraphrased_version: String::new(),
                vocabulary_upgrades: vec![],
                provider_used: "child-safety-guardrail".to_string(),
            };
        }

        if settings.provider == "offline" || submitted_text.trim().is_empty() {
            return evaluate_writing_offline(submitted_text, school_level, prompt_title);
        }

        let sys = build_tutor_system_prompt(school_level, "writing_assessment");
        let user_prompt = format!(
            r#"Writing prompt: "{}"
Student's submission:
"""
{}
"""

Evaluate carefully and return JSON with exact keys:
{{
  "overallScore": 0-100 integer,
  "criteria": {{
    "taskResponse": 0-100 integer,
    "coherence": 0-100 integer,
    "vocabulary": 0-100 integer,
    "grammar": 0-100 integer
  }},
  "summaryVi": "Overall encouraging evaluation in Vietnamese",
  "corrections": [
    {{
      "original": "exact flawed phrase",
      "corrected": "corrected phrase",
      "errorType": "Grammar | Spelling | Vocabulary | Punctuation",
      "explanationVi": "Clear explanation in Vietnamese"
    }}
  ],
  "paraphrasedVersion": "A polished, natural rewritten version appropriate for this student's grade level",
  "vocabularyUpgrades": ["basic word -> better word (Vietnamese meaning)"]
}}"#,
            prompt_title, submitted_text
        );

        match self.call_llm_json(settings, &sys, &user_prompt).await {
            Ok((val, used)) => {
                let criteria = WritingCriteria {
                    task_response: val["criteria"]["taskResponse"].as_i64().unwrap_or(75) as i32,
                    coherence: val["criteria"]["coherence"].as_i64().unwrap_or(75) as i32,
                    vocabulary: val["criteria"]["vocabulary"].as_i64().unwrap_or(75) as i32,
                    grammar: val["criteria"]["grammar"].as_i64().unwrap_or(75) as i32,
                };
                let corrections = val["corrections"]
                    .as_array()
                    .map(|arr| {
                        arr.iter()
                            .map(|c| WritingCorrection {
                                original: c["original"].as_str().unwrap_or("").to_string(),
                                corrected: c["corrected"].as_str().unwrap_or("").to_string(),
                                error_type: c["errorType"].as_str().unwrap_or("Grammar").to_string(),
                                explanation_vi: c["explanationVi"]
                                    .as_str()
                                    .unwrap_or("")
                                    .to_string(),
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                let upgrades = val["vocabularyUpgrades"]
                    .as_array()
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|u| u.as_str().map(|s| s.to_string()))
                            .collect()
                    })
                    .unwrap_or_default();

                WritingFeedback {
                    overall_score: val["overallScore"].as_i64().unwrap_or(75) as i32,
                    criteria,
                    summary_vi: val["summaryVi"]
                        .as_str()
                        .unwrap_or("Đã chấm xong bài viết của bạn.")
                        .to_string(),
                    corrections,
                    paraphrased_version: val["paraphrasedVersion"]
                        .as_str()
                        .unwrap_or(submitted_text)
                        .to_string(),
                    vocabulary_upgrades: upgrades,
                    provider_used: used,
                }
            }
            Err(err) => {
                let mut fb = evaluate_writing_offline(submitted_text, school_level, prompt_title);
                fb.summary_vi = format!("{} (Lưu ý: AI Online gặp lỗi '{}', đã tự động dùng bộ chấm Offline).", fb.summary_vi, err);
                fb.provider_used = "offline-fallback".to_string();
                fb
            }
        }
    }

    pub async fn evaluate_pronunciation(
        &self,
        settings: &AiSettings,
        school_level: &str,
        expected_text: &str,
        spoken_transcript: Option<String>,
        audio_base64: Option<String>,
    ) -> PronunciationFeedback {
        // 1. Gemini Multimodal audio evaluation directly from WAV
        if settings.provider == "gemini" && !settings.gemini_api_key.trim().is_empty() {
            if let Some(ref b64) = audio_base64 {
                let sys = build_tutor_system_prompt(school_level, "pronunciation_coach");
                let prompt = format!(
                    r#"Expected English sentence: "{}"
Listen carefully to the student's audio recording.
Return JSON with exact keys:
{{
  "accuracyScore": 0-100 integer,
  "fluencyScore": 0-100 integer,
  "transcript": "what the student actually pronounced",
  "wordScores": [
    {{ "word": "word from expected sentence", "status": "exact | close | missing", "tipVi": "optional Vietnamese pronunciation tip if close/missing" }}
  ],
  "vietnameseTips": ["Specific pronunciation tip for a Vietnamese learner"],
  "encouragementVi": "Encouraging Vietnamese message"
}}"#,
                    expected_text
                );
                if let Ok(raw) = gemini::generate_with_audio(
                    &self.client,
                    &settings.gemini_api_key,
                    &settings.gemini_model,
                    &sys,
                    &prompt,
                    b64,
                    "audio/wav",
                )
                .await
                {
                    if let Ok(val) = extract_json_value(&raw) {
                        return parse_pronunciation_json(
                            &val,
                            expected_text,
                            school_level,
                            &format!("gemini-audio:{}", settings.gemini_model),
                        );
                    }
                }
            }
        }

        // 2. OpenAI Whisper STT + Phonetic analysis
        let mut transcript = spoken_transcript.unwrap_or_default();
        let mut provider_label = "offline-phonetics".to_string();

        if settings.provider == "openai"
            && !settings.openai_api_key.trim().is_empty()
            && transcript.trim().is_empty()
        {
            if let Some(ref b64) = audio_base64 {
                match openai::transcribe_wav(
                    &self.client,
                    &settings.openai_base_url,
                    &settings.openai_api_key,
                    b64,
                )
                .await
                {
                    Ok(stt_text) => {
                        transcript = stt_text;
                        provider_label = format!("openai-whisper+{}", settings.openai_model);
                    }
                    Err(e) => {
                        provider_label = format!("offline-fallback ({})", e);
                    }
                }
            }
        }

        // Compute deterministic alignment score first
        let mut fb = evaluate_pronunciation_offline(
            expected_text,
            &transcript,
            school_level,
            &provider_label,
        );

        // Enrich tips with LLM when transcript exists and cloud/local LLM is active
        if !transcript.trim().is_empty() && settings.provider != "offline" {
            let sys = build_tutor_system_prompt(school_level, "pronunciation_tips");
            let prompt = format!(
                r#"Expected sentence: "{}"
Recognized transcript: "{}"
Return JSON:
{{
  "vietnameseTips": ["1-2 concise tips in Vietnamese focusing on sounds Vietnamese learners often miss (final consonants, word stress, linking)"],
  "encouragementVi": "Short encouraging Vietnamese sentence"
}}"#,
                expected_text, transcript
            );
            if let Ok((val, used)) = self.call_llm_json(settings, &sys, &prompt).await {
                if let Some(tips) = val["vietnameseTips"].as_array() {
                    let parsed: Vec<String> = tips
                        .iter()
                        .filter_map(|t| t.as_str().map(|s| s.to_string()))
                        .collect();
                    if !parsed.is_empty() {
                        fb.vietnamese_tips = parsed;
                    }
                }
                if let Some(enc) = val["encouragementVi"].as_str() {
                    fb.encouragement_vi = enc.to_string();
                }
                fb.provider_used = used;
            }
        }

        fb
    }

    pub async fn lookup_word(
        &self,
        settings: &AiSettings,
        word: &str,
        context_sentence: &str,
        school_level: &str,
        glossary_hint: Option<ReadingWordLookup>,
    ) -> ReadingWordLookup {
        if settings.provider == "offline" {
            if let Some(found) = glossary_hint {
                return found;
            }
        }

        if settings.provider != "offline" {
            let sys = build_tutor_system_prompt(school_level, "word_dictionary");
            let prompt = format!(
                r#"Explain the English word "{}" in the context: "{}"
Return JSON with exact keys:
{{
  "word": "{}",
  "phonetic": "/IPA/",
  "partOfSpeech": "noun | verb | adjective | adverb | phrase",
  "meaningVi": "Short Vietnamese meaning in this context",
  "explanationVi": "Friendly Vietnamese explanation suitable for this school level",
  "exampleEn": "A clear new example sentence",
  "exampleVi": "Vietnamese translation of exampleEn"
}}"#,
                word, context_sentence, word
            );
            if let Ok((val, _)) = self.call_llm_json(settings, &sys, &prompt).await {
                return ReadingWordLookup {
                    word: val["word"].as_str().unwrap_or(word).to_string(),
                    phonetic: val["phonetic"].as_str().unwrap_or("/.../").to_string(),
                    part_of_speech: val["partOfSpeech"].as_str().unwrap_or("word").to_string(),
                    meaning_vi: val["meaningVi"]
                        .as_str()
                        .unwrap_or("Xem giải thích ngữ cảnh")
                        .to_string(),
                    explanation_vi: val["explanationVi"]
                        .as_str()
                        .unwrap_or("Từ vựng xuất hiện trong bài đọc.")
                        .to_string(),
                    example_en: val["exampleEn"]
                        .as_str()
                        .unwrap_or(context_sentence)
                        .to_string(),
                    example_vi: val["exampleVi"]
                        .as_str()
                        .unwrap_or("Ví dụ từ bài đọc.")
                        .to_string(),
                };
            }
        }

        glossary_hint.unwrap_or_else(|| ReadingWordLookup {
            word: word.to_string(),
            phonetic: "/.../".to_string(),
            part_of_speech: "vocabulary".to_string(),
            meaning_vi: format!("Từ vựng '{}'", word),
            explanation_vi: "Nhấn biểu tượng loa để nghe phát âm chuẩn và lưu vào sổ tay SRS để ôn tập. Kết nối Gemini/OpenAI/Ollama để tra nghĩa ngữ cảnh chi tiết!".to_string(),
            example_en: context_sentence.to_string(),
            example_vi: "Câu trích từ bài đọc hiện tại.".to_string(),
        })
    }

    pub async fn explain_reading_answer(
        &self,
        settings: &AiSettings,
        school_level: &str,
        passage: &str,
        question: &str,
        chosen_option: &str,
        correct_option: &str,
        fallback_explanation: &str,
    ) -> String {
        if settings.provider == "offline" {
            return fallback_explanation.to_string();
        }
        let sys = build_tutor_system_prompt(school_level, "reading_explanation");
        let prompt = format!(
            r#"Passage: "{}"
Question: "{}"
Student chose: "{}"
Correct answer: "{}"
Return JSON: {{ "explanationVi": "Clear explanation in Vietnamese citing evidence from the passage." }}"#,
            passage, question, chosen_option, correct_option
        );
        match self.call_llm_json(settings, &sys, &prompt).await {
            Ok((val, _)) => val["explanationVi"]
                .as_str()
                .unwrap_or(fallback_explanation)
                .to_string(),
            Err(_) => fallback_explanation.to_string(),
        }
    }

    pub async fn generate_tts(
        &self,
        settings: &AiSettings,
        text: &str,
        accent: Option<String>,
        speed: Option<f64>,
        voice_role: Option<String>,
        lang: Option<String>,
    ) -> TtsAudioResponse {
        let chosen_accent = accent.unwrap_or_else(|| settings.default_accent.clone());
        let chosen_speed = speed.unwrap_or(settings.default_speed).clamp(0.6, 1.5);
        let is_vi = lang.as_deref() == Some("vi");
        let lang_str = if is_vi { "vi" } else { "en" };

        let primary_engine = if is_vi {
            if settings.tts_provider_vi.trim().is_empty() {
                "vieneu_local"
            } else {
                settings.tts_provider_vi.as_str()
            }
        } else if !settings.tts_provider_en.trim().is_empty() {
            settings.tts_provider_en.as_str()
        } else if !settings.tts_provider.trim().is_empty() {
            settings.tts_provider.as_str()
        } else {
            "edge_native"
        };

        let candidates: Vec<&str> = if is_vi {
            match primary_engine {
                "vieneu_local" => vec!["vieneu_local", "edge_native", "webspeech"],
                "vieneu_cloud" => vec!["vieneu_cloud", "edge_native", "webspeech"],
                "edge_native" => vec!["edge_native", "webspeech"],
                _ => vec!["webspeech"],
            }
        } else {
            match primary_engine {
                "edge_native" => vec!["edge_native", "openai", "vieneu_local", "webspeech"],
                "openai" => vec!["openai", "edge_native", "webspeech"],
                "vieneu_local" => vec!["vieneu_local", "edge_native", "webspeech"],
                "vieneu_cloud" => vec!["vieneu_cloud", "edge_native", "webspeech"],
                _ => vec!["webspeech"],
            }
        };

        for engine in candidates {
            if engine == "webspeech" {
                break;
            }

            let clean_text = strip_vieneu_emotion_cues(text);
            let voice = match engine {
                "edge_native" => native_tts::select_native_voice(
                    settings,
                    lang.as_deref(),
                    &chosen_accent,
                    voice_role.as_deref(),
                ),
                "vieneu_local" | "vieneu_cloud" => {
                    vieneu::select_voice(settings, lang.as_deref(), voice_role.as_deref())
                }
                "openai" => format!(
                    "{}:{}",
                    chosen_accent,
                    voice_role.as_deref().unwrap_or("general")
                ),
                _ => "default".to_string(),
            };

            let key_input = if engine == "vieneu_local" || engine == "vieneu_cloud" {
                text
            } else {
                clean_text.as_str()
            };
            let cache_key = TtsCache::make_key(engine, &voice, lang_str, key_input);

            if let Some((b64, mime)) = self.tts_cache.get(&cache_key) {
                return TtsAudioResponse {
                    audio_base64: Some(b64),
                    mime_type: Some(mime),
                    fallback_web_speech: false,
                    rate: chosen_speed,
                    accent: chosen_accent,
                    provider_used: format!("{}:{}:cached", engine, voice),
                };
            }

            match engine {
                "edge_native" => {
                    if let Ok(mp3_bytes) = native_tts::synthesize_mp3_bytes(&clean_text, &voice).await
                    {
                        let b64 = self.tts_cache.put_bytes(&cache_key, &mp3_bytes, "audio/mpeg");
                        return TtsAudioResponse {
                            audio_base64: Some(b64),
                            mime_type: Some("audio/mpeg".to_string()),
                            fallback_web_speech: false,
                            rate: chosen_speed,
                            accent: chosen_accent,
                            provider_used: format!("edge_native:{}", voice),
                        };
                    }
                }
                "vieneu_local" | "vieneu_cloud" => {
                    let is_cloud = engine == "vieneu_cloud";
                    if !is_cloud && !vieneu::is_port_open(&settings.vieneu_base_url) {
                        continue;
                    }
                    if let Ok((raw_bytes, mime)) = vieneu::synthesize_raw_bytes(
                        &self.client,
                        &settings.vieneu_base_url,
                        &settings.vieneu_api_key,
                        text,
                        &voice,
                        is_cloud,
                    )
                    .await
                    {
                        let b64 = self.tts_cache.put_bytes(&cache_key, &raw_bytes, &mime);
                        return TtsAudioResponse {
                            audio_base64: Some(b64),
                            mime_type: Some(mime),
                            fallback_web_speech: false,
                            rate: chosen_speed,
                            accent: chosen_accent,
                            provider_used: format!("{}:{}", engine, voice),
                        };
                    }
                }
                "openai" => {
                    if settings.openai_api_key.trim().is_empty() {
                        continue;
                    }
                    // Synthesize at 1.0x so cached MP3 supports 0.75x / 1.0x / 1.25x in 0ms
                    if let Ok(mp3_b64) = openai::generate_speech_mp3(
                        &self.client,
                        &settings.openai_base_url,
                        &settings.openai_api_key,
                        &clean_text,
                        &chosen_accent,
                        1.0,
                        voice_role.as_deref(),
                    )
                    .await
                    {
                        if let Ok(raw) = STANDARD.decode(&mp3_b64) {
                            let _ = self.tts_cache.put_bytes(&cache_key, &raw, "audio/mpeg");
                        }
                        return TtsAudioResponse {
                            audio_base64: Some(mp3_b64),
                            mime_type: Some("audio/mpeg".to_string()),
                            fallback_web_speech: false,
                            rate: chosen_speed,
                            accent: chosen_accent,
                            provider_used: format!("openai-tts:{}", settings.openai_model),
                        };
                    }
                }
                _ => {}
            }
        }

        TtsAudioResponse {
            audio_base64: None,
            mime_type: None,
            fallback_web_speech: true,
            rate: chosen_speed,
            accent: chosen_accent,
            provider_used: "webspeech".to_string(),
        }
    }

    pub fn get_tts_engine_status(
        &self,
        settings: &AiSettings,
        vieneu_running: bool,
    ) -> TtsEngineStatus {
        let port_open = vieneu::is_port_open(&settings.vieneu_base_url);
        let repo_found = vieneu::resolve_vieneu_repo_path(&settings.vieneu_repo_path).is_some();
        let (cache_entries, cache_size_mb) = self.tts_cache.stats();

        TtsEngineStatus {
            vieneu_running: vieneu_running || port_open,
            vieneu_ready: port_open,
            vieneu_repo_found: repo_found,
            native_en_ready: true,
            active_en_provider: settings.tts_provider_en.clone(),
            active_vi_provider: settings.tts_provider_vi.clone(),
            cache_entries,
            cache_size_mb,
        }
    }

    pub fn clear_tts_cache(&self) -> Result<usize, String> {
        self.tts_cache.clear()
    }

    pub async fn test_tts_connection(&self, settings: &AiSettings) -> Result<String, String> {
        let mut notes: Vec<String> = Vec::new();
        match settings.tts_provider_en.as_str() {
            "edge_native" => notes.push(native_tts::test_connection(settings).await?),
            "openai" => {
                if settings.openai_api_key.trim().is_empty() {
                    return Err("Chưa nhập OpenAI API Key cho giọng đọc OpenAI TTS.".to_string());
                }
                let _ = openai::generate_speech_mp3(
                    &self.client,
                    &settings.openai_base_url,
                    &settings.openai_api_key,
                    "Hello!",
                    &settings.default_accent,
                    1.0,
                    None,
                )
                .await?;
                notes.push("Giọng Anh OpenAI TTS sẵn sàng!".to_string());
            }
            "vieneu_local" => notes.push(
                vieneu::test_connection(
                    &self.client,
                    &settings.vieneu_base_url,
                    &settings.vieneu_api_key,
                    false,
                )
                .await?,
            ),
            "vieneu_cloud" => notes.push(
                vieneu::test_connection(
                    &self.client,
                    &settings.vieneu_base_url,
                    &settings.vieneu_api_key,
                    true,
                )
                .await?,
            ),
            _ => notes.push("Giọng Anh đang dùng Web Speech API tích hợp sẵn.".to_string()),
        }

        if settings.tts_provider_vi == "vieneu_local" {
            match vieneu::test_connection(
                &self.client,
                &settings.vieneu_base_url,
                &settings.vieneu_api_key,
                false,
            )
            .await
            {
                Ok(m) => notes.push(m),
                Err(_) => notes.push(
                    "VieNeu-TTS Local chưa bật — đang tự dự phòng bằng Edge Neural Tiếng Việt."
                        .to_string(),
                ),
            }
        } else if settings.tts_provider_vi == "vieneu_cloud" {
            notes.push(
                vieneu::test_connection(
                    &self.client,
                    &settings.vieneu_base_url,
                    &settings.vieneu_api_key,
                    true,
                )
                .await?,
            );
        }

        Ok(notes.join(" | "))
    }

    pub async fn list_vieneu_voices(
        &self,
        settings: &AiSettings,
    ) -> Vec<crate::models::VieneuVoiceInfo> {
        if settings.tts_provider == "vieneu_local" || !settings.vieneu_base_url.trim().is_empty() {
            vieneu::fetch_voices(
                &self.client,
                &settings.vieneu_base_url,
                &settings.vieneu_api_key,
            )
            .await
        } else {
            vieneu::preset_voices()
        }
    }

    pub async fn create_custom_roleplay_scenario(
        &self,
        settings: &AiSettings,
        input: &CreateCustomRoleplayInput,
    ) -> Result<LessonRecord, String> {
        let combined = format!("{} {} {}", input.title_vi, input.persona, input.setting_desc);
        let safety = check_child_safety(&combined, &input.school_level);
        if !safety.allowed {
            return Err(safety
                .redirect_message_vi
                .unwrap_or_else(|| "Nội dung kịch bản không phù hợp môi trường K-12.".to_string()));
        }

        let voice_role = match input.school_level.as_str() {
            "cap1" => "kid_friendly",
            "cap2" => "teacher",
            _ => "academic",
        };
        let cefr = match input.school_level.as_str() {
            "cap1" => "A1",
            "cap2" => "A2 / B1",
            _ => "B1 / B2",
        };

        if settings.provider != "offline" {
            let sys = build_tutor_system_prompt(&input.school_level, "roleplay_scenario_designer");
            let prompt = format!(
                r#"Design an English roleplay scenario for Vietnamese K-12 student (level {}).
Title (Vietnamese): "{}"
AI Persona: "{}"
Context: "{}"

Return JSON with exact structure:
{{
  "titleEn": "Short English scenario title",
  "openingEn": "Friendly opening line from the AI persona",
  "openingVi": "Vietnamese translation of openingEn",
  "goals": ["Goal 1 in Vietnamese", "Goal 2 in Vietnamese", "Goal 3 in Vietnamese"],
  "starterHints": [
    {{ "en": "Starter reply 1", "vi": "Vietnamese meaning 1" }},
    {{ "en": "Starter reply 2", "vi": "Vietnamese meaning 2" }}
  ]
}}"#,
                input.school_level, input.title_vi, input.persona, input.setting_desc
            );
            if let Ok((val, _)) = self.call_llm_json(settings, &sys, &prompt).await {
                return Ok(LessonRecord {
                    id: format!("custom-rp-{}", Uuid::new_v4()),
                    school_level: input.school_level.clone(),
                    skill: "roleplay".to_string(),
                    title: val["titleEn"]
                        .as_str()
                        .unwrap_or(&input.title_vi)
                        .to_string(),
                    title_vi: input.title_vi.clone(),
                    cefr: cefr.to_string(),
                    topic: "Custom".to_string(),
                    duration_minutes: 8,
                    content: json!({
                        "persona": input.persona,
                        "voiceRole": voice_role,
                        "openingEn": val["openingEn"].as_str().unwrap_or("Hello! Let's start our conversation!"),
                        "openingVi": val["openingVi"].as_str().unwrap_or("Xin chào! Hãy cùng bắt đầu cuộc trò chuyện nhé!"),
                        "goals": val["goals"],
                        "starterHints": val["starterHints"]
                    }),
                    is_custom: true,
                    ..LessonRecord::default()
                });
            }
        }

        Ok(LessonRecord {
            id: format!("custom-rp-{}", Uuid::new_v4()),
            school_level: input.school_level.clone(),
            skill: "roleplay".to_string(),
            title: format!("Roleplay: {}", input.persona),
            title_vi: input.title_vi.clone(),
            cefr: cefr.to_string(),
            topic: "Custom".to_string(),
            duration_minutes: 8,
            content: json!({
                "persona": input.persona,
                "voiceRole": voice_role,
                "openingEn": format!("Hello! I am {}. Welcome to {}! How can we start today?", input.persona, input.setting_desc),
                "openingVi": format!("Xin chào! Mình là {}. Chào mừng đến với {}! Hôm nay chúng ta bắt đầu thế nào nhỉ?", input.persona, input.setting_desc),
                "goals": [
                    "Chào hỏi và giới thiệu ngắn bằng tiếng Anh",
                    "Trao đổi thông tin chính của tình huống",
                    "Cảm ơn và kết thúc cuộc hội thoại lịch sự"
                ],
                "starterHints": [
                    { "en": "Hello! Nice to meet you today.", "vi": "Xin chào! Rất vui được gặp bạn hôm nay." },
                    { "en": "Could you help me with this, please?", "vi": "Bạn giúp mình việc này được không?" }
                ]
            }),
            is_custom: true,
            ..LessonRecord::default()
        })
    }

    pub async fn evaluate_roleplay_session(
        &self,
        settings: &AiSettings,
        school_level: &str,
        scenario_title: &str,
        history: &[ChatMessageRecord],
        goals_count: usize,
        completed_goals_count: usize,
    ) -> RoleplaySessionSummary {
        let offline_summary =
            summarize_session_offline(school_level, history, goals_count, completed_goals_count);

        if settings.provider == "offline" || history.is_empty() {
            return offline_summary;
        }

        let transcript_lines: String = history
            .iter()
            .map(|m| format!("{}: {}", m.role, m.content_en))
            .collect::<Vec<_>>()
            .join("\n");

        let sys = build_tutor_system_prompt(school_level, "roleplay_session_summary");
        let prompt = format!(
            r#"Scenario: "{}"
Goals completed: {}/{}
Conversation transcript:
{}

Return JSON with exact keys:
{{
  "overallScore": 0-100 integer,
  "fluencyScore": 0-100 integer,
  "grammarScore": 0-100 integer,
  "goalCompletionPercent": 0-100 integer,
  "summaryVi": "Warm, constructive session summary in Vietnamese",
  "strengthsVi": ["Strength 1 in Vietnamese", "Strength 2 in Vietnamese"],
  "nextFocusVi": "One practical next step in Vietnamese",
  "usefulPhrases": [
    {{
      "phrase": "Useful English expression from or for this topic",
      "phonetic": "/IPA/",
      "meaningVi": "Vietnamese meaning",
      "exampleEn": "Clear example sentence",
      "exampleVi": "Vietnamese translation"
    }}
  ]
}}"#,
            scenario_title, completed_goals_count, goals_count, transcript_lines
        );

        match self.call_llm_json(settings, &sys, &prompt).await {
            Ok((val, used)) => {
                let phrases: Vec<UsefulPhraseItem> = val["usefulPhrases"]
                    .as_array()
                    .map(|arr| {
                        arr.iter()
                            .take(4)
                            .map(|p| UsefulPhraseItem {
                                phrase: p["phrase"].as_str().unwrap_or("").to_string(),
                                phonetic: p["phonetic"].as_str().unwrap_or("/.../").to_string(),
                                meaning_vi: p["meaningVi"].as_str().unwrap_or("").to_string(),
                                example_en: p["exampleEn"].as_str().unwrap_or("").to_string(),
                                example_vi: p["exampleVi"].as_str().unwrap_or("").to_string(),
                            })
                            .filter(|p| !p.phrase.is_empty())
                            .collect()
                    })
                    .unwrap_or_default();

                RoleplaySessionSummary {
                    overall_score: val["overallScore"].as_i64().unwrap_or(offline_summary.overall_score as i64).clamp(0, 100) as i32,
                    fluency_score: val["fluencyScore"].as_i64().unwrap_or(offline_summary.fluency_score as i64).clamp(0, 100) as i32,
                    grammar_score: val["grammarScore"].as_i64().unwrap_or(offline_summary.grammar_score as i64).clamp(0, 100) as i32,
                    goal_completion_percent: val["goalCompletionPercent"].as_i64().unwrap_or(offline_summary.goal_completion_percent as i64).clamp(0, 100) as i32,
                    xp_awarded: offline_summary.xp_awarded,
                    summary_vi: val["summaryVi"].as_str().unwrap_or(&offline_summary.summary_vi).to_string(),
                    strengths_vi: val["strengthsVi"]
                        .as_array()
                        .map(|a| a.iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect())
                        .filter(|v: &Vec<String>| !v.is_empty())
                        .unwrap_or(offline_summary.strengths_vi),
                    next_focus_vi: val["nextFocusVi"].as_str().unwrap_or(&offline_summary.next_focus_vi).to_string(),
                    useful_phrases: if phrases.is_empty() {
                        offline_summary.useful_phrases
                    } else {
                        phrases
                    },
                    provider_used: used,
                }
            }
            Err(_) => offline_summary,
        }
    }

    pub async fn generate_custom_reading_lesson(
        &self,
        settings: &AiSettings,
        school_level: &str,
        topic: &str,
    ) -> Result<LessonRecord, String> {
        let safety = check_child_safety(topic, school_level);
        if !safety.allowed {
            return Err(safety
                .redirect_message_vi
                .unwrap_or_else(|| "Chủ đề không phù hợp.".to_string()));
        }
        if settings.provider == "offline" {
            return Err("Tính năng tạo bài đọc mới theo chủ đề yêu cầu bật Gemini, OpenAI hoặc Ollama trong Cài đặt.".to_string());
        }

        let sys = build_tutor_system_prompt(school_level, "curriculum_generator");
        let prompt = format!(
            r#"Create an educational English reading lesson on topic "{}" for school level "{}".
Return JSON with exact structure:
{{
  "title": "English title",
  "titleVi": "Vietnamese title",
  "cefr": "A1 | A2 | B1 | B2",
  "passage": "Engaging 60-180 word English passage appropriate for this grade",
  "translationVi": "Natural Vietnamese translation of the passage",
  "glossary": {{
    "word1": {{ "phonetic": "/.../", "partOfSpeech": "noun", "meaningVi": "...", "explanationVi": "...", "exampleEn": "...", "exampleVi": "..." }}
  }},
  "questions": [
    {{
      "question": "Comprehension question?",
      "options": ["Option A", "Option B", "Option C", "Option D"],
      "correctIndex": 0,
      "explanationVi": "Vietnamese explanation"
    }}
  ]
}}"#,
            topic, school_level
        );

        let (val, _) = self.call_llm_json(settings, &sys, &prompt).await?;
        let cefr = val["cefr"].as_str().unwrap_or("A2").to_string();
        Ok(LessonRecord {
            id: format!("custom-read-{}", Uuid::new_v4()),
            school_level: school_level.to_string(),
            skill: "reading".to_string(),
            title: val["title"]
                .as_str()
                .unwrap_or(&format!("Topic: {}", topic))
                .to_string(),
            title_vi: val["titleVi"]
                .as_str()
                .unwrap_or(&format!("Bài đọc AI: {}", topic))
                .to_string(),
            cefr,
            topic: topic.to_string(),
            duration_minutes: 6,
            content: json!({
                "passage": val["passage"].as_str().unwrap_or(""),
                "translationVi": val["translationVi"].as_str().unwrap_or(""),
                "glossary": val["glossary"],
                "questions": val["questions"]
            }),
            is_custom: true,
            ..LessonRecord::default()
        })
    }

    pub async fn explain_grammar_mistake(
        &self,
        settings: &AiSettings,
        school_level: &str,
        topic_id: &str,
        prompt: &str,
        user_answer: &str,
        correct_answer: &str,
        base_explanation_vi: &str,
    ) -> GrammarMistakeExplainResponse {
        let offline = offline_explain_grammar_mistake(
            topic_id,
            prompt,
            user_answer,
            correct_answer,
            base_explanation_vi,
        );
        if settings.provider == "offline" {
            return offline;
        }

        let sys = build_tutor_system_prompt(school_level, "grammar_mistake_coach");
        let llm_prompt = format!(
            r#"Explain this English grammar mistake clearly in Vietnamese for a K-12 student ({}):
Question: "{}"
Student's answer: "{}"
Correct answer: "{}"
Base note: "{}"

Return JSON only:
{{
  "explanationVi": "2-3 concise sentences explaining why student answer is wrong and why correct answer works",
  "formulaTipVi": "Short memorable formula",
  "memoryTrickVi": "Quick Vietnamese memory trick to avoid this trap"
}}"#,
            school_level, prompt, user_answer, correct_answer, base_explanation_vi
        );

        match self.call_llm_json(settings, &sys, &llm_prompt).await {
            Ok((val, provider_used)) => GrammarMistakeExplainResponse {
                explanation_vi: val["explanationVi"]
                    .as_str()
                    .filter(|s| !s.trim().is_empty())
                    .unwrap_or(&offline.explanation_vi)
                    .to_string(),
                formula_tip_vi: val["formulaTipVi"]
                    .as_str()
                    .filter(|s| !s.trim().is_empty())
                    .unwrap_or(&offline.formula_tip_vi)
                    .to_string(),
                memory_trick_vi: val["memoryTrickVi"]
                    .as_str()
                    .filter(|s| !s.trim().is_empty())
                    .unwrap_or(&offline.memory_trick_vi)
                    .to_string(),
                provider_used,
            },
            Err(_) => offline,
        }
    }

    pub async fn generate_custom_grammar_drill(
        &self,
        settings: &AiSettings,
        grade: i32,
        focus_topic: &str,
    ) -> Result<Vec<GrammarExercise>, String> {
        let clamped_grade = grade.clamp(1, 9);
        let school_level = if clamped_grade <= 5 { "cap1" } else { "cap2" };
        let safety = check_child_safety(focus_topic, school_level);
        if !safety.allowed {
            return Err(safety
                .redirect_message_vi
                .unwrap_or_else(|| "Chủ đề luyện tập không phù hợp môi trường K-12.".to_string()));
        }

        let offline_drill = generate_offline_grammar_drill(clamped_grade, focus_topic);
        if settings.provider == "offline" {
            return Ok(offline_drill);
        }

        let sys = build_tutor_system_prompt(school_level, "grammar_drill_generator");
        let prompt = format!(
            r#"Create 5 Grade {} English grammar practice questions for Vietnamese students focused on: "{}".
Mix types ("mcq", "fill_blank", "error_spot", "rewrite") appropriate for Grade {}.
Return JSON object only:
{{
  "exercises": [
    {{
      "id": "ai-drill-1",
      "kind": "mcq",
      "prompt": "Question text with ___",
      "options": ["A", "B", "C", "D"],
      "correctAnswer": "A",
      "acceptedAnswers": ["A"],
      "wordBank": [],
      "explanationVi": "Vietnamese explanation",
      "grammarPoint": "Grammar point name"
    }}
  ]
}}"#,
            clamped_grade, focus_topic, clamped_grade
        );

        match self.call_llm_json(settings, &sys, &prompt).await {
            Ok((val, _)) => {
                if let Some(arr) = val["exercises"].as_array() {
                    let parsed: Vec<GrammarExercise> = arr
                        .iter()
                        .enumerate()
                        .filter_map(|(idx, item)| {
                            let prompt = item["prompt"].as_str()?.trim().to_string();
                            let correct_answer = item["correctAnswer"].as_str()?.trim().to_string();
                            if prompt.is_empty() || correct_answer.is_empty() {
                                return None;
                            }
                            let kind = item["kind"].as_str().unwrap_or("mcq").to_string();
                            let options: Vec<String> = item["options"]
                                .as_array()
                                .map(|o| {
                                    o.iter()
                                        .filter_map(|x| x.as_str().map(|s| s.to_string()))
                                        .collect()
                                })
                                .unwrap_or_default();
                            let mut accepted: Vec<String> = item["acceptedAnswers"]
                                .as_array()
                                .map(|a| {
                                    a.iter()
                                        .filter_map(|x| x.as_str().map(|s| s.to_string()))
                                        .collect()
                                })
                                .unwrap_or_default();
                            if accepted.is_empty() {
                                accepted.push(correct_answer.clone());
                            }
                            let word_bank: Vec<String> = item["wordBank"]
                                .as_array()
                                .map(|w| {
                                    w.iter()
                                        .filter_map(|x| x.as_str().map(|s| s.to_string()))
                                        .collect()
                                })
                                .unwrap_or_default();
                            Some(GrammarExercise {
                                id: format!("ai-gr-{}-{}", clamped_grade, idx + 1),
                                kind,
                                prompt,
                                options,
                                correct_answer,
                                accepted_answers: accepted,
                                word_bank,
                                explanation_vi: item["explanationVi"]
                                    .as_str()
                                    .unwrap_or("Kiểm tra lại công thức và dấu hiệu thì.")
                                    .to_string(),
                                grammar_point: item["grammarPoint"]
                                    .as_str()
                                    .unwrap_or(focus_topic)
                                    .to_string(),
                            })
                        })
                        .collect();
                    if !parsed.is_empty() {
                        return Ok(parsed);
                    }
                }
                Ok(offline_drill)
            }
            Err(_) => Ok(offline_drill),
        }
    }
}

fn parse_pronunciation_json(
    val: &Value,
    expected_text: &str,
    school_level: &str,
    provider_used: &str,
) -> PronunciationFeedback {
    let word_scores = val["wordScores"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .map(|w| WordPronunciationScore {
                    word: w["word"].as_str().unwrap_or("").to_string(),
                    status: w["status"].as_str().unwrap_or("close").to_string(),
                    tip_vi: w["tipVi"].as_str().map(|s| s.to_string()),
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();

    let tips = val["vietnameseTips"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|t| t.as_str().map(|s| s.to_string()))
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();

    let accuracy = val["accuracyScore"].as_i64().unwrap_or(75).clamp(0, 100) as i32;
    let fluency = val["fluencyScore"].as_i64().unwrap_or(75).clamp(0, 100) as i32;
    let transcript = val["transcript"].as_str().unwrap_or("").to_string();

    if word_scores.is_empty() {
        return evaluate_pronunciation_offline(expected_text, &transcript, school_level, provider_used);
    }

    PronunciationFeedback {
        accuracy_score: accuracy,
        fluency_score: fluency,
        transcript,
        word_scores,
        vietnamese_tips: if tips.is_empty() {
            vec!["Tiếp tục luyện đọc theo giọng mẫu để chuẩn hóa ngữ điệu.".to_string()]
        } else {
            tips
        },
        encouragement_vi: val["encouragementVi"]
            .as_str()
            .unwrap_or("Làm tốt lắm! Hãy tiếp tục phát huy nhé!")
            .to_string(),
        provider_used: provider_used.to_string(),
    }
}

fn safety_redirect_response(redirect_vi: Option<String>) -> RoleplayTurnResponse {
    let redirect = redirect_vi
        .unwrap_or_else(|| "Hãy chọn chủ đề học tập lành mạnh nhé!".to_string());
    RoleplayTurnResponse {
        user_transcript: String::new(),
        reply_en: "Let's talk about a fun and friendly school topic instead! What is your favorite hobby?".to_string(),
        reply_vi: redirect.clone(),
        hints: vec![
            RoleplayHint {
                en: "My favorite hobby is reading books.".to_string(),
                vi: "Sở thích của mình là đọc sách.".to_string(),
            },
            RoleplayHint {
                en: "I like playing football with my friends.".to_string(),
                vi: "Mình thích chơi bóng đá cùng bạn bè.".to_string(),
            },
        ],
        feedback_vi: Some(redirect),
        corrected_en: None,
        native_upgrade_en: None,
        pronunciation_note_vi: None,
        newly_completed_goals: vec![],
        safety_flagged: true,
        provider_used: "child-safety-guardrail".to_string(),
    }
}

fn build_roleplay_prompt(
    input: &RoleplayTurnInput,
    history: &[ChatMessageRecord],
    student_turn: &str,
    with_audio: bool,
) -> String {
    let recent_history: String = history
        .iter()
        .rev()
        .take(8)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .map(|m| format!("{}: {}", m.role, m.content_en))
        .collect::<Vec<_>>()
        .join("\n");

    let goals_block = input
        .goals
        .as_ref()
        .filter(|g| !g.is_empty())
        .map(|g| {
            let done = input.completed_goals.as_deref().unwrap_or(&[]);
            g.iter()
                .enumerate()
                .map(|(i, text)| {
                    let status = if done.contains(&i) { "DONE" } else { "PENDING" };
                    format!("  [{}] {}: {}", i, status, text)
                })
                .collect::<Vec<_>>()
                .join("\n")
        })
        .unwrap_or_else(|| "  [0] Engage naturally in the scenario".to_string());

    let audio_field = if with_audio {
        r#"  "userTranscript": "Exact English transcription of the student's spoken audio",
  "pronunciationNoteVi": "Brief, gentle pronunciation tip in Vietnamese based on how the student sounded (or null if clear)","#
    } else {
        r#"  "userTranscript": "",
  "pronunciationNoteVi": null,"#
    };

    format!(
        r#"Scenario: {}
AI Persona: {}
Conversation Goals (0-indexed):
{}
Recent conversation:
{}

Student turn: "{}"

Return ONLY a JSON object with exact keys:
{{
{}
  "replyEn": "Natural English response staying strictly in character at appropriate CEFR level",
  "replyVi": "Accurate Vietnamese translation of replyEn",
  "correctedEn": "Grammatically fixed version of student's sentence ONLY if there was a grammar/wording error, otherwise null",
  "nativeUpgradeEn": "A more natural/native way to express student's idea for this age group, otherwise null",
  "hints": [
    {{ "en": "Suggested reply 1", "vi": "Vietnamese meaning 1" }},
    {{ "en": "Suggested reply 2", "vi": "Vietnamese meaning 2" }}
  ],
  "newlyCompletedGoals": [0],
  "feedbackVi": "Warm, specific Vietnamese encouragement or grammar note"
}}"#,
        input.scenario_title,
        input.persona.as_deref().unwrap_or("Friendly English Tutor"),
        goals_block,
        recent_history,
        student_turn,
        audio_field
    )
}

fn build_guided_tutor_prompt(
    input: &GuidedTutorTurnInput,
    track: &GuidedTutorTrack,
    current_step: &GuidedTutorStep,
    with_audio: bool,
) -> String {
    let expected = if input.expected_phrase_en.trim().is_empty() {
        current_step.target_phrase_en.as_str()
    } else {
        input.expected_phrase_en.as_str()
    };

    let spoken_instruction = if with_audio && input.user_message.trim().is_empty() {
        "[Listen carefully to the student's attached audio recording, transcribe word-for-word, and evaluate ending sounds /s/, /z/, /t/, /d/, /ed/, /th/, word stress, and natural rhythm]".to_string()
    } else {
        input.user_message.clone()
    };

    format!(
        r#"You are a 1-on-1 Live AI English Teacher guiding a Vietnamese student ({level}) through a 4-step lesson roadmap.
Track: {track_title} ({cefr})
Current Step ({step_idx}/4 - {phase}): {step_title}
Mode: {mode}
Expected / Target Sentence: "{expected}"
Student utterance: "{spoken}"

Analyze every single word carefully like a real human English tutor (focusing on Vietnamese learner pitfalls: dropped ending consonants /s/, /z/, /t/, /ed/, /θ/, flat intonation, missing articles/prepositions).
Return ONLY valid JSON with these exact keys:
{{
  "transcript": "Exact English words the student said",
  "accuracyScore": 0-100,
  "fluencyScore": 0-100,
  "wordScores": [
    {{ "word": "example", "status": "exact" | "close" | "missing" | "stress_issue", "ipa": "/ɪɡˈzæmpəl/", "tipVi": "Short Vietnamese tip or null" }}
  ],
  "pronunciationTipsVi": ["1-2 concrete Vietnamese pronunciation/intonation fixes"],
  "correctedEn": "Grammatically correct English sentence if student had grammar errors, else null",
  "nativeUpgradeEn": "A polished, natural/professional native-speaker phrasing appropriate for {level}",
  "nativeWhyVi": "1 concise Vietnamese sentence explaining why native speakers phrase it this way",
  "teacherReplyEn": "Warm teacher feedback in English encouraging the student (and prompting next action)",
  "teacherReplyVi": "Clear Vietnamese explanation matching {level} (always friendly and pedagogical)",
  "shouldRetry": true or false (true ONLY if pronunciation/clarity accuracy < 75 on attempt 1 and not already in respeak mode)
}}"#,
        level = input.school_level,
        track_title = track.title,
        cefr = track.cefr,
        step_idx = current_step.step_index,
        phase = current_step.phase,
        step_title = current_step.title_vi,
        mode = if input.is_respeak_mode {
            "Re-speak Native Upgrade Verification"
        } else {
            "Teacher-Led Step Practice"
        },
        expected = expected,
        spoken = spoken_instruction
    )
}

fn parse_roleplay_json(
    val: &Value,
    fallback_transcript: &str,
    provider_used: &str,
) -> RoleplayTurnResponse {
    let user_transcript = val["userTranscript"]
        .as_str()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .unwrap_or(fallback_transcript)
        .to_string();

    let hints: Vec<RoleplayHint> = val["hints"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|item| {
                    if let Some(en) = item.as_str() {
                        Some(RoleplayHint {
                            en: en.to_string(),
                            vi: String::new(),
                        })
                    } else {
                        let en = item["en"].as_str()?.trim();
                        if en.is_empty() {
                            return None;
                        }
                        let vi = item["vi"].as_str().unwrap_or("").trim().to_string();
                        Some(RoleplayHint {
                            en: en.to_string(),
                            vi,
                        })
                    }
                })
                .take(3)
                .collect()
        })
        .filter(|v: &Vec<RoleplayHint>| !v.is_empty())
        .unwrap_or_else(|| {
            vec![RoleplayHint {
                en: "Yes, I really enjoy it!".to_string(),
                vi: "Vâng, mình rất thích điều đó!".to_string(),
            }]
        });

    let newly_completed_goals: Vec<usize> = val["newlyCompletedGoals"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_u64().map(|n| n as usize))
                .collect()
        })
        .unwrap_or_default();

    let non_empty_opt = |v: &Value| -> Option<String> {
        v.as_str()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty() && s.to_lowercase() != "null")
    };

    RoleplayTurnResponse {
        user_transcript,
        reply_en: val["replyEn"]
            .as_str()
            .unwrap_or("Great job! Can you tell me more about that?")
            .to_string(),
        reply_vi: val["replyVi"]
            .as_str()
            .unwrap_or("Làm tốt lắm! Bạn có thể kể thêm về điều đó không?")
            .to_string(),
        hints,
        feedback_vi: non_empty_opt(&val["feedbackVi"]),
        corrected_en: non_empty_opt(&val["correctedEn"]),
        native_upgrade_en: non_empty_opt(&val["nativeUpgradeEn"]),
        pronunciation_note_vi: non_empty_opt(&val["pronunciationNoteVi"]),
        newly_completed_goals,
        safety_flagged: false,
        provider_used: provider_used.to_string(),
    }
}

/// Extracts and parses a JSON object from LLM output, handling markdown code fences if present.
pub fn strip_vieneu_emotion_cues(text: &str) -> String {
    let mut out = text.to_string();
    for tag in ["[cười]", "[thở dài]", "[hắng giọng]"] {
        out = out.replace(tag, " ");
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn extract_json_value(raw: &str) -> Result<Value, String> {
    let trimmed = raw.trim();
    if let Ok(v) = serde_json::from_str::<Value>(trimmed) {
        return Ok(v);
    }

    // Strip markdown ```json ... ``` wrappers if present
    let stripped = trimmed
        .strip_prefix("```json")
        .or_else(|| trimmed.strip_prefix("```"))
        .map(|s| s.trim())
        .and_then(|s| s.strip_suffix("```"))
        .map(|s| s.trim())
        .unwrap_or(trimmed);

    if let Ok(v) = serde_json::from_str::<Value>(stripped) {
        return Ok(v);
    }

    if let (Some(start), Some(end)) = (stripped.find('{'), stripped.rfind('}')) {
        if start < end {
            let slice = &stripped[start..=end];
            return serde_json::from_str::<Value>(slice)
                .map_err(|e| format!("Không parse được JSON từ AI: {}", e));
        }
    }

    Err("Phản hồi AI không chứa JSON hợp lệ.".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_json_from_markdown_fences() {
        let raw = "Here is the evaluation:\n```json\n{\"overallScore\": 88, \"summaryVi\": \"Tốt\"}\n```\n";
        let val = extract_json_value(raw).unwrap();
        assert_eq!(val["overallScore"], 88);
        assert_eq!(val["summaryVi"], "Tốt");
    }

    #[test]
    fn offline_roleplay_blocks_unsafe_topic() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        let svc = AiService::new();
        let settings = AiSettings::default();
        let input = RoleplayTurnInput {
            profile_id: "p1".to_string(),
            scenario_id: "s1".to_string(),
            scenario_title: "At school".to_string(),
            school_level: "cap1".to_string(),
            persona: None,
            goals: None,
            completed_goals: None,
            user_message: "tell me about heroin".to_string(),
            audio_base64: None,
        };
        let resp = rt.block_on(svc.roleplay_turn(&settings, &input, &[]));
        assert!(resp.safety_flagged);
    }

    #[test]
    fn parses_roleplay_json_with_inline_coaching_and_goals() {
        let val = json!({
            "userTranscript": "I very like chocolate",
            "replyEn": "Chocolate is delicious! Cup or cone?",
            "replyVi": "Sô-cô-la ngon lắm! Cốc hay ốc quế?",
            "correctedEn": "I really like chocolate.",
            "nativeUpgradeEn": "I'd love a scoop of chocolate ice cream!",
            "pronunciationNoteVi": "Chú ý bật âm /t/ cuối 'chocolate'.",
            "hints": [{ "en": "A cone, please!", "vi": "Ốc quế ạ!" }],
            "newlyCompletedGoals": [0],
            "feedbackVi": "Rất tự tin!"
        });
        let parsed = parse_roleplay_json(&val, "", "gemini-voice:test");
        assert_eq!(parsed.user_transcript, "I very like chocolate");
        assert_eq!(parsed.corrected_en.as_deref(), Some("I really like chocolate."));
        assert_eq!(parsed.newly_completed_goals, vec![0]);
        assert_eq!(parsed.hints[0].vi, "Ốc quế ạ!");
    }

    #[test]
    fn blocks_unsafe_custom_roleplay_scenario() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        let svc = AiService::new();
        let settings = AiSettings::default();
        let res = rt.block_on(svc.create_custom_roleplay_scenario(
            &settings,
            &CreateCustomRoleplayInput {
                school_level: "cap2".into(),
                title_vi: "Hội thoại về ma túy".into(),
                persona: "Friend".into(),
                setting_desc: "School".into(),
            },
        ));
        assert!(res.is_err());
    }

    #[test]
    fn strips_vieneu_emotion_cues_and_generates_webspeech_fallback() {
        assert_eq!(
            strip_vieneu_emotion_cues("[cười] Xin chào các bạn nhỏ! [thở dài]"),
            "Xin chào các bạn nhỏ!"
        );
        let rt = tokio::runtime::Runtime::new().unwrap();
        let svc = AiService::new();
        let mut settings = AiSettings::default();
        settings.tts_provider_en = "webspeech".to_string();
        settings.tts_provider = "webspeech".to_string();
        let tts = rt.block_on(svc.generate_tts(
            &settings,
            "[cười] Hello!",
            None,
            Some(0.85),
            None,
            Some("en".into()),
        ));
        assert!(tts.fallback_web_speech);
        assert_eq!(tts.provider_used, "webspeech");
    }

    #[test]
    fn tts_cache_serves_cached_audio_across_different_playback_speeds() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        let cache = Arc::new(TtsCache::in_memory_only());
        let key = TtsCache::make_key("edge_native", "en-US-AnaNeural", "en", "Hello my friend!");
        let _ = cache.put_bytes(&key, &[0x49, 0x44, 0x33, 0x01, 0x02], "audio/mpeg");

        let svc = AiService::with_cache(cache);
        let mut settings = AiSettings::default();
        settings.tts_provider_en = "edge_native".to_string();
        settings.native_voice_en = "en-US-AnaNeural".to_string();

        let slow = rt.block_on(svc.generate_tts(
            &settings,
            "Hello my friend!",
            Some("en-US".into()),
            Some(0.75),
            Some("kid_friendly".into()),
            Some("en".into()),
        ));
        assert!(!slow.fallback_web_speech);
        assert_eq!(slow.rate, 0.75);
        assert!(slow.provider_used.contains(":cached"));
    }

    #[test]
    fn migrates_legacy_v151_ai_settings_json_cleanly() {
        let legacy_json = r#"{
            "provider": "gemini",
            "geminiApiKey": "",
            "geminiModel": "gemini-2.5-flash",
            "openaiApiKey": "",
            "openaiBaseUrl": "https://api.openai.com/v1",
            "openaiModel": "gpt-4o-mini",
            "ollamaUrl": "http://localhost:11434",
            "ollamaModel": "llama3.1:8b",
            "defaultAccent": "en-US",
            "defaultSpeed": 1.0,
            "parentPin": ""
        }"#;
        let parsed: AiSettings = serde_json::from_str(legacy_json).unwrap();
        assert_eq!(parsed.tts_provider_en, "edge_native");
        assert_eq!(parsed.tts_provider_vi, "vieneu_local");
        assert_eq!(parsed.native_voice_en, "auto");
        assert!(parsed.auto_start_vieneu);
    }

    #[test]
    fn guided_tutor_turn_offline_and_safety_work() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        let svc = AiService::new();
        let settings = AiSettings::default();
        let track = crate::guided_tutor::list_guided_tutor_tracks("cap1")
            .into_iter()
            .next()
            .unwrap();
        let res = rt.block_on(svc.guided_tutor_turn(
            &settings,
            &GuidedTutorTurnInput {
                session_id: "s1".into(),
                profile_id: "p1".into(),
                school_level: "cap1".into(),
                track_id: track.id.clone(),
                step_index: 1,
                attempt_in_step: 1,
                is_respeak_mode: false,
                expected_phrase_en: track.steps[0].target_phrase_en.clone(),
                user_message: track.steps[0].target_phrase_en.clone(),
                audio_base64: None,
                audio_mime_type: None,
            },
            &track,
        ));
        assert_eq!(res.accuracy_score, 100);
        assert!(res.step_completed);
        assert_eq!(res.next_step_index, 2);
    }

    #[test]
    fn custom_grammar_drill_enforces_safety_and_offline_fallback() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        let svc = AiService::new();
        let settings = AiSettings::default();

        let blocked = rt.block_on(svc.generate_custom_grammar_drill(&settings, 5, "cocaine and violence"));
        assert!(blocked.is_err());

        let drill = rt
            .block_on(svc.generate_custom_grammar_drill(&settings, 9, "Passive Voice"))
            .unwrap();
        assert_eq!(drill.len(), 5);

        let explain = rt.block_on(svc.explain_grammar_mistake(
            &settings,
            "cap2",
            "gr-9-passive",
            "The bridge ___ built in 2010.",
            "is",
            "was",
            "Năm 2010 trong quá khứ dùng was.",
        ));
        assert_eq!(explain.provider_used, "offline");
        assert!(explain.explanation_vi.contains("was"));
    }
}

