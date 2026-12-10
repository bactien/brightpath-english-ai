use crate::ai::native_tts::preset_native_voices;
use crate::ai::AiService;
use crate::db::Database;
use crate::grammar::list_grammar_topics as list_gr_topics;
use crate::guided_tutor::{
    build_custom_guided_track, find_guided_tutor_track, list_guided_tutor_tracks as list_gt_tracks,
    pick_track_for_weakness,
};
use crate::models::{
    AddMistakeNoteInput, AddVocabInput, AiSettingsPublic, AssessmentAttemptRecord,
    BenchmarkAssessment, ChatMessageRecord, CompetencyReport, CompleteGuidedTutorInput,
    CreateCustomRoleplayInput, CreateProfileInput, GrammarAttemptInput, GrammarAttemptRecord,
    GrammarExercise, GrammarMistakeExplainResponse, GrammarProgressItem, GrammarTopic,
    GuidedTutorSessionRecord,
    GuidedTutorSessionStartResponse, GuidedTutorSummary, GuidedTutorTrack, GuidedTutorTurnInput,
    GuidedTutorTurnResponse, LessonProgressItem, LessonRecord, MascotProfileConfig,
    MistakeNoteRecord, NativeVoiceInfo, PlacementQuestion, ProfileExportBundle, ProgressOverview,
    PronunciationFeedback, ReadingWordLookup, RecordActivityInput, RoleplaySessionSummary,
    RoleplayTurnInput, RoleplayTurnResponse, StartGuidedTutorInput, StudentProfile,
    SubmitAssessmentInput, TtsAudioResponse, TtsEngineStatus, UpdateAiSettingsInput,
    VieneuVoiceInfo, VocabCard, WritingFeedback, WritingSubmissionRecord,
};
use crate::seed::default_benchmark_assessments;
use reqwest::Client;
use std::sync::{Arc, Mutex};
use tauri::State;

pub struct AppState {
    pub db: Mutex<Database>,
    pub ai: AiService,
    #[cfg(not(mobile))]
    pub vieneu_child: Arc<Mutex<Option<std::process::Child>>>,
}

#[tauri::command]
pub fn list_profiles(state: State<'_, AppState>) -> Result<Vec<StudentProfile>, String> {
    let db = state.db.lock().map_err(|_| "DB lock error".to_string())?;
    db.list_profiles()
}

#[tauri::command]
pub fn create_profile(
    state: State<'_, AppState>,
    input: CreateProfileInput,
) -> Result<StudentProfile, String> {
    let db = state.db.lock().map_err(|_| "DB lock error".to_string())?;
    db.create_profile(&input)
}

#[tauri::command]
pub fn delete_profile(state: State<'_, AppState>, profile_id: String) -> Result<(), String> {
    let db = state.db.lock().map_err(|_| "DB lock error".to_string())?;
    db.delete_profile(&profile_id)
}

#[tauri::command]
pub fn update_profile_level(
    state: State<'_, AppState>,
    profile_id: String,
    school_level: String,
    cefr_level: String,
) -> Result<StudentProfile, String> {
    let db = state.db.lock().map_err(|_| "DB lock error".to_string())?;
    db.update_profile_level(&profile_id, &school_level, &cefr_level)
}

#[tauri::command]
pub fn get_progress_overview(
    state: State<'_, AppState>,
    profile_id: String,
) -> Result<ProgressOverview, String> {
    let db = state.db.lock().map_err(|_| "DB lock error".to_string())?;
    db.get_progress_overview(&profile_id)
}

#[tauri::command]
pub fn record_activity(
    state: State<'_, AppState>,
    input: RecordActivityInput,
) -> Result<StudentProfile, String> {
    let db = state.db.lock().map_err(|_| "DB lock error".to_string())?;
    db.record_activity(&input)
}

#[tauri::command]
pub fn get_ai_settings(state: State<'_, AppState>) -> Result<AiSettingsPublic, String> {
    let db = state.db.lock().map_err(|_| "DB lock error".to_string())?;
    Ok(db.get_settings()?.to_public())
}

#[tauri::command]
pub fn save_ai_settings(
    state: State<'_, AppState>,
    input: UpdateAiSettingsInput,
) -> Result<AiSettingsPublic, String> {
    let db = state.db.lock().map_err(|_| "DB lock error".to_string())?;
    Ok(db.save_settings(&input)?.to_public())
}

#[tauri::command]
pub fn verify_parent_pin(state: State<'_, AppState>, pin: String) -> Result<bool, String> {
    let db = state.db.lock().map_err(|_| "DB lock error".to_string())?;
    db.verify_parent_pin(&pin)
}

#[tauri::command]
pub async fn test_ai_connection(state: State<'_, AppState>) -> Result<String, String> {
    let settings = {
        let db = state.db.lock().map_err(|_| "DB lock error".to_string())?;
        db.get_settings()?
    };
    state.ai.test_connection(&settings).await
}

#[tauri::command]
pub fn list_lessons(
    state: State<'_, AppState>,
    school_level: Option<String>,
    skill: Option<String>,
) -> Result<Vec<LessonRecord>, String> {
    let db = state.db.lock().map_err(|_| "DB lock error".to_string())?;
    db.list_lessons(school_level.as_deref(), skill.as_deref())
}

#[tauri::command]
pub fn list_placement_questions(
    state: State<'_, AppState>,
) -> Result<Vec<PlacementQuestion>, String> {
    let db = state.db.lock().map_err(|_| "DB lock error".to_string())?;
    db.list_placement_questions()
}

#[tauri::command]
pub async fn generate_custom_reading_lesson(
    state: State<'_, AppState>,
    school_level: String,
    topic: String,
) -> Result<LessonRecord, String> {
    let settings = {
        let db = state.db.lock().map_err(|_| "DB lock error".to_string())?;
        db.get_settings()?
    };
    let lesson = state
        .ai
        .generate_custom_reading_lesson(&settings, &school_level, &topic)
        .await?;
    let db = state.db.lock().map_err(|_| "DB lock error".to_string())?;
    db.insert_custom_lesson(&lesson)
}

#[tauri::command]
pub async fn generate_tts_audio(
    state: State<'_, AppState>,
    text: String,
    accent: Option<String>,
    speed: Option<f64>,
    voice_role: Option<String>,
    lang: Option<String>,
) -> Result<TtsAudioResponse, String> {
    let settings = {
        let db = state.db.lock().map_err(|_| "DB lock error".to_string())?;
        db.get_settings()?
    };
    Ok(state
        .ai
        .generate_tts(&settings, &text, accent, speed, voice_role, lang)
        .await)
}

#[tauri::command]
pub async fn list_vieneu_voices(
    state: State<'_, AppState>,
) -> Result<Vec<VieneuVoiceInfo>, String> {
    let settings = {
        let db = state.db.lock().map_err(|_| "DB lock error".to_string())?;
        db.get_settings()?
    };
    Ok(state.ai.list_vieneu_voices(&settings).await)
}

#[tauri::command]
pub async fn test_tts_connection(state: State<'_, AppState>) -> Result<String, String> {
    let settings = {
        let db = state.db.lock().map_err(|_| "DB lock error".to_string())?;
        db.get_settings()?
    };
    state.ai.test_tts_connection(&settings).await
}

#[tauri::command]
pub async fn start_vieneu_server(
    state: State<'_, AppState>,
    repo_path: Option<String>,
    base_url: Option<String>,
) -> Result<String, String> {
    let settings = {
        let db = state.db.lock().map_err(|_| "DB lock error".to_string())?;
        db.get_settings()?
    };
    let effective_repo = repo_path
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or(settings.vieneu_repo_path);
    let effective_url = base_url
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or(settings.vieneu_base_url);

    #[cfg(not(mobile))]
    let msg = crate::ai::vieneu::start_managed_server(
        &effective_repo,
        &effective_url,
        &state.vieneu_child,
    )?;
    #[cfg(mobile)]
    let msg = crate::ai::vieneu::start_local_server(&effective_repo, &effective_url)?;

    let warm_url = effective_url.clone();
    let warm_voice = settings.vieneu_voice_vi.clone();
    tauri::async_runtime::spawn(async move {
        let client = Client::new();
        crate::ai::vieneu::warmup_local_server(&client, &warm_url, &warm_voice).await;
    });

    Ok(msg)
}

#[tauri::command]
pub fn list_native_english_voices() -> Result<Vec<NativeVoiceInfo>, String> {
    Ok(preset_native_voices())
}

#[tauri::command]
pub fn get_tts_engine_status(state: State<'_, AppState>) -> Result<TtsEngineStatus, String> {
    let settings = {
        let db = state.db.lock().map_err(|_| "DB lock error".to_string())?;
        db.get_settings()?
    };
    #[cfg(not(mobile))]
    let managed_alive = state
        .vieneu_child
        .lock()
        .ok()
        .and_then(|mut g| g.as_mut().map(|c| matches!(c.try_wait(), Ok(None))))
        .unwrap_or(false);
    #[cfg(mobile)]
    let managed_alive = false;

    Ok(state.ai.get_tts_engine_status(&settings, managed_alive))
}

#[tauri::command]
pub fn clear_tts_cache(state: State<'_, AppState>) -> Result<usize, String> {
    state.ai.clear_tts_cache()
}

#[tauri::command]
pub async fn evaluate_pronunciation(
    state: State<'_, AppState>,
    school_level: String,
    expected_text: String,
    spoken_transcript: Option<String>,
    audio_base64: Option<String>,
) -> Result<PronunciationFeedback, String> {
    let settings = {
        let db = state.db.lock().map_err(|_| "DB lock error".to_string())?;
        db.get_settings()?
    };
    Ok(state
        .ai
        .evaluate_pronunciation(
            &settings,
            &school_level,
            &expected_text,
            spoken_transcript,
            audio_base64,
        )
        .await)
}

#[tauri::command]
pub async fn lookup_reading_word(
    state: State<'_, AppState>,
    word: String,
    context_sentence: String,
    school_level: String,
    glossary_hint: Option<ReadingWordLookup>,
) -> Result<ReadingWordLookup, String> {
    let settings = {
        let db = state.db.lock().map_err(|_| "DB lock error".to_string())?;
        db.get_settings()?
    };
    Ok(state
        .ai
        .lookup_word(
            &settings,
            &word,
            &context_sentence,
            &school_level,
            glossary_hint,
        )
        .await)
}

#[tauri::command]
pub async fn explain_reading_answer(
    state: State<'_, AppState>,
    school_level: String,
    passage: String,
    question: String,
    chosen_option: String,
    correct_option: String,
    fallback_explanation: String,
) -> Result<String, String> {
    let settings = {
        let db = state.db.lock().map_err(|_| "DB lock error".to_string())?;
        db.get_settings()?
    };
    Ok(state
        .ai
        .explain_reading_answer(
            &settings,
            &school_level,
            &passage,
            &question,
            &chosen_option,
            &correct_option,
            &fallback_explanation,
        )
        .await)
}

#[tauri::command]
pub async fn grade_writing(
    state: State<'_, AppState>,
    profile_id: String,
    lesson_id: String,
    school_level: String,
    prompt_title: String,
    submitted_text: String,
) -> Result<WritingFeedback, String> {
    let settings = {
        let db = state.db.lock().map_err(|_| "DB lock error".to_string())?;
        db.get_settings()?
    };
    let fb = state
        .ai
        .grade_writing(&settings, &school_level, &prompt_title, &submitted_text)
        .await;

    {
        let db = state.db.lock().map_err(|_| "DB lock error".to_string())?;
        let _ = db.save_writing_submission(
            &profile_id,
            &lesson_id,
            &prompt_title,
            &submitted_text,
            &fb,
        );
        let _ = db.record_activity(&RecordActivityInput {
            profile_id,
            skill: "writing".to_string(),
            lesson_id: Some(lesson_id),
            title: prompt_title,
            score: fb.overall_score,
            xp_earned: (fb.overall_score / 4).max(10),
            duration_seconds: 180,
        });
    }

    Ok(fb)
}

#[tauri::command]
pub fn list_writing_submissions(
    state: State<'_, AppState>,
    profile_id: String,
) -> Result<Vec<WritingSubmissionRecord>, String> {
    let db = state.db.lock().map_err(|_| "DB lock error".to_string())?;
    db.list_writing_submissions(&profile_id)
}

#[tauri::command]
pub fn list_chat_messages(
    state: State<'_, AppState>,
    profile_id: String,
    scenario_id: String,
) -> Result<Vec<ChatMessageRecord>, String> {
    let db = state.db.lock().map_err(|_| "DB lock error".to_string())?;
    db.list_chat_messages(&profile_id, &scenario_id)
}

#[tauri::command]
pub async fn send_roleplay_turn(
    state: State<'_, AppState>,
    input: RoleplayTurnInput,
) -> Result<RoleplayTurnResponse, String> {
    let (settings, history) = {
        let db = state.db.lock().map_err(|_| "DB lock error".to_string())?;
        let settings = db.get_settings()?;
        let history = db.list_chat_messages(&input.profile_id, &input.scenario_id)?;
        (settings, history)
    };

    let resp = state.ai.roleplay_turn(&settings, &input, &history).await;

    let user_text = if !resp.user_transcript.trim().is_empty() {
        resp.user_transcript.clone()
    } else if !input.user_message.trim().is_empty() {
        input.user_message.trim().to_string()
    } else {
        "[Voice recording]".to_string()
    };

    {
        let db = state.db.lock().map_err(|_| "DB lock error".to_string())?;
        db.append_chat_message(
            &input.profile_id,
            &input.scenario_id,
            "user",
            &user_text,
            None,
            &[],
            None,
            None,
            None,
            None,
            &[],
        )?;

        db.append_chat_message(
            &input.profile_id,
            &input.scenario_id,
            "assistant",
            &resp.reply_en,
            Some(&resp.reply_vi),
            &resp.hints,
            resp.feedback_vi.as_deref(),
            resp.corrected_en.as_deref(),
            resp.native_upgrade_en.as_deref(),
            resp.pronunciation_note_vi.as_deref(),
            &resp.newly_completed_goals,
        )?;
        if !resp.safety_flagged {
            let _ = db.record_activity(&RecordActivityInput {
                profile_id: input.profile_id,
                skill: "roleplay".to_string(),
                lesson_id: Some(input.scenario_id),
                title: input.scenario_title,
                score: 90,
                xp_earned: 15 + (resp.newly_completed_goals.len() as i32) * 5,
                duration_seconds: 45,
            });
        }
    }

    Ok(resp)
}

#[tauri::command]
pub async fn create_custom_roleplay_scenario(
    state: State<'_, AppState>,
    input: CreateCustomRoleplayInput,
) -> Result<LessonRecord, String> {
    let settings = {
        let db = state.db.lock().map_err(|_| "DB lock error".to_string())?;
        db.get_settings()?
    };
    let lesson = state
        .ai
        .create_custom_roleplay_scenario(&settings, &input)
        .await?;
    let db = state.db.lock().map_err(|_| "DB lock error".to_string())?;
    db.insert_custom_lesson(&lesson)
}

#[tauri::command]
pub async fn evaluate_roleplay_session(
    state: State<'_, AppState>,
    profile_id: String,
    scenario_id: String,
    scenario_title: String,
    school_level: String,
    goals_count: usize,
    completed_goals_count: usize,
) -> Result<RoleplaySessionSummary, String> {
    let (settings, history) = {
        let db = state.db.lock().map_err(|_| "DB lock error".to_string())?;
        let settings = db.get_settings()?;
        let history = db.list_chat_messages(&profile_id, &scenario_id)?;
        (settings, history)
    };

    let summary = state
        .ai
        .evaluate_roleplay_session(
            &settings,
            &school_level,
            &scenario_title,
            &history,
            goals_count,
            completed_goals_count,
        )
        .await;

    {
        let db = state.db.lock().map_err(|_| "DB lock error".to_string())?;
        let _ = db.record_activity(&RecordActivityInput {
            profile_id,
            skill: "roleplay".to_string(),
            lesson_id: Some(scenario_id),
            title: format!("Tổng kết: {}", scenario_title),
            score: summary.overall_score,
            xp_earned: summary.xp_awarded,
            duration_seconds: 120,
        });
    }

    Ok(summary)
}

#[tauri::command]
pub fn clear_chat_history(
    state: State<'_, AppState>,
    profile_id: String,
    scenario_id: String,
) -> Result<(), String> {
    let db = state.db.lock().map_err(|_| "DB lock error".to_string())?;
    db.clear_chat_history(&profile_id, &scenario_id)
}

#[tauri::command]
pub fn list_vocab_cards(
    state: State<'_, AppState>,
    profile_id: String,
    due_only: bool,
) -> Result<Vec<VocabCard>, String> {
    let db = state.db.lock().map_err(|_| "DB lock error".to_string())?;
    db.list_vocab_cards(&profile_id, due_only)
}

#[tauri::command]
pub fn add_vocab_card(
    state: State<'_, AppState>,
    input: AddVocabInput,
) -> Result<VocabCard, String> {
    let db = state.db.lock().map_err(|_| "DB lock error".to_string())?;
    db.add_vocab_card(&input)
}

#[tauri::command]
pub fn review_vocab_card(
    state: State<'_, AppState>,
    card_id: String,
    rating_score: i32,
) -> Result<VocabCard, String> {
    let db = state.db.lock().map_err(|_| "DB lock error".to_string())?;
    db.review_vocab_card(&card_id, rating_score)
}

#[tauri::command]
pub fn delete_vocab_card(state: State<'_, AppState>, card_id: String) -> Result<(), String> {
    let db = state.db.lock().map_err(|_| "DB lock error".to_string())?;
    db.delete_vocab_card(&card_id)
}

#[tauri::command]
pub fn list_lesson_progress(
    state: State<'_, AppState>,
    profile_id: String,
) -> Result<Vec<LessonProgressItem>, String> {
    let db = state.db.lock().map_err(|_| "DB lock error".to_string())?;
    db.list_lesson_progress(&profile_id)
}

#[tauri::command]
pub fn export_profile_bundle(
    state: State<'_, AppState>,
    profile_id: String,
) -> Result<ProfileExportBundle, String> {
    let db = state.db.lock().map_err(|_| "DB lock error".to_string())?;
    db.export_profile_bundle(&profile_id)
}

#[tauri::command]
pub fn import_profile_bundle(
    state: State<'_, AppState>,
    bundle_json: String,
) -> Result<StudentProfile, String> {
    let bundle: ProfileExportBundle = serde_json::from_str(&bundle_json)
        .map_err(|e| format!("File JSON đồng bộ không đúng định dạng: {}", e))?;
    let db = state.db.lock().map_err(|_| "DB lock error".to_string())?;
    db.import_profile_bundle(&bundle)
}

#[tauri::command]
pub fn list_benchmark_assessments() -> Result<Vec<BenchmarkAssessment>, String> {
    Ok(default_benchmark_assessments())
}

#[tauri::command]
pub fn submit_assessment(
    state: State<'_, AppState>,
    input: SubmitAssessmentInput,
) -> Result<AssessmentAttemptRecord, String> {
    let db = state.db.lock().map_err(|_| "DB lock error".to_string())?;
    db.submit_assessment(&input)
}

#[tauri::command]
pub fn list_assessment_attempts(
    state: State<'_, AppState>,
    profile_id: String,
) -> Result<Vec<AssessmentAttemptRecord>, String> {
    let db = state.db.lock().map_err(|_| "DB lock error".to_string())?;
    db.list_assessment_attempts(&profile_id)
}

#[tauri::command]
pub fn get_competency_report(
    state: State<'_, AppState>,
    profile_id: String,
) -> Result<CompetencyReport, String> {
    let db = state.db.lock().map_err(|_| "DB lock error".to_string())?;
    db.get_competency_report(&profile_id)
}

#[tauri::command]
pub fn add_mistake_note(
    state: State<'_, AppState>,
    input: AddMistakeNoteInput,
) -> Result<MistakeNoteRecord, String> {
    let db = state.db.lock().map_err(|_| "DB lock error".to_string())?;
    db.add_mistake_note(&input)
}

#[tauri::command]
pub fn list_mistake_notes(
    state: State<'_, AppState>,
    profile_id: String,
    include_resolved: Option<bool>,
) -> Result<Vec<MistakeNoteRecord>, String> {
    let db = state.db.lock().map_err(|_| "DB lock error".to_string())?;
    db.list_mistake_notes(&profile_id, include_resolved.unwrap_or(false))
}

#[tauri::command]
pub fn resolve_mistake_note(state: State<'_, AppState>, note_id: String) -> Result<(), String> {
    let db = state.db.lock().map_err(|_| "DB lock error".to_string())?;
    db.resolve_mistake_note(&note_id)
}

#[tauri::command]
pub fn get_mascot_config(
    state: State<'_, AppState>,
    profile_id: String,
) -> Result<MascotProfileConfig, String> {
    let db = state.db.lock().map_err(|_| "DB lock error".to_string())?;
    db.get_mascot_config(&profile_id)
}

#[tauri::command]
pub fn save_mascot_config(
    state: State<'_, AppState>,
    config: MascotProfileConfig,
) -> Result<MascotProfileConfig, String> {
    let db = state.db.lock().map_err(|_| "DB lock error".to_string())?;
    db.save_mascot_config(&config)
}

#[tauri::command]
pub fn list_guided_tutor_tracks(school_level: String) -> Result<Vec<GuidedTutorTrack>, String> {
    Ok(list_gt_tracks(&school_level))
}

#[tauri::command]
pub fn start_guided_tutor_session(
    state: State<'_, AppState>,
    input: StartGuidedTutorInput,
) -> Result<GuidedTutorSessionStartResponse, String> {
    let db = state.db.lock().map_err(|_| "DB lock error".to_string())?;

    let track = if let Some(ref custom_topic) = input.custom_topic {
        if !custom_topic.trim().is_empty() {
            build_custom_guided_track(&input.school_level, custom_topic)?
        } else if let Some(ref tid) = input.track_id {
            find_guided_tutor_track(tid)
                .unwrap_or_else(|| pick_track_for_weakness(&input.school_level, None))
        } else {
            pick_track_for_weakness(&input.school_level, None)
        }
    } else if input.auto_pick_weakness.unwrap_or(false) {
        let mistakes = db
            .list_mistake_notes(&input.profile_id, false)
            .unwrap_or_default();
        let hint = mistakes
            .first()
            .map(|m| format!("{} {}", m.item_text, m.note_vi));
        pick_track_for_weakness(&input.school_level, hint.as_deref())
    } else if let Some(ref tid) = input.track_id {
        find_guided_tutor_track(tid)
            .unwrap_or_else(|| pick_track_for_weakness(&input.school_level, None))
    } else {
        pick_track_for_weakness(&input.school_level, None)
    };

    let session = db.create_guided_tutor_session(
        &input.profile_id,
        &track.id,
        &track.title,
        &input.school_level,
    )?;

    let (teacher_persona_name, teacher_intro_en, teacher_intro_vi, recommended_speed) =
        match input.school_level.as_str() {
            "cap1" => (
                "Cô Mai (Gia sư Tiểu học thân thiện)",
                format!("Hello! Today we'll practice '{}' in 4 easy steps. Listen to me first and repeat happily!", track.title),
                format!("Chào con! Cô Mai đã chia chủ đề '{}' thành 4 chặng thật dễ. Con nghe cô đọc mẫu rồi nói theo nhé!", track.topic_vi),
                0.8,
            ),
            "cap2" => (
                "Gia sư Alex (THCS Coach)",
                format!("Hey! Welcome to '{}'. I've mapped out 4 quick steps—we'll polish your pronunciation and upgrade your phrasing to sound natural!", track.title),
                format!("Chào bạn! Mình cùng luyện '{}' qua 4 bước ngắn: nói mẫu, chỉnh từng từ, đối đáp và nâng cấp bản xứ!", track.topic_vi),
                0.95,
            ),
            _ => (
                "Coach Claire (THPT Academic & Executive Coach)",
                format!("Welcome to your 1-on-1 coaching session on '{}'. Let's sharpen pronunciation precision, tone, and native-level phrasing across 4 steps.", track.title),
                format!("Chào mừng bạn đến với buổi Coaching 1-kèm-1 về '{}'. Mục tiêu là trau chuốt phát âm, ngữ điệu và cách diễn đạt chuẩn bản xứ.", track.topic_vi),
                1.0,
            ),
        };

    Ok(GuidedTutorSessionStartResponse {
        session,
        track,
        teacher_persona_name: teacher_persona_name.to_string(),
        teacher_intro_en,
        teacher_intro_vi,
        recommended_speed,
    })
}

#[tauri::command]
pub async fn submit_guided_tutor_turn(
    state: State<'_, AppState>,
    input: GuidedTutorTurnInput,
) -> Result<GuidedTutorTurnResponse, String> {
    let (settings, track) = {
        let db = state.db.lock().map_err(|_| "DB lock error".to_string())?;
        let settings = db.get_settings()?;
        let found = find_guided_tutor_track(&input.track_id).or_else(|| {
            db.list_guided_tutor_sessions(&input.profile_id)
                .ok()
                .and_then(|list| list.into_iter().find(|s| s.id == input.session_id))
                .and_then(|s| {
                    let topic = s
                        .topic_title
                        .strip_prefix("Chủ đề tự chọn: ")
                        .unwrap_or(&s.topic_title)
                        .to_string();
                    build_custom_guided_track(&input.school_level, &topic).ok()
                })
        });
        let track = found.unwrap_or_else(|| pick_track_for_weakness(&input.school_level, None));
        (settings, track)
    };

    let response = state.ai.guided_tutor_turn(&settings, &input, &track).await;

    {
        let db = state.db.lock().map_err(|_| "DB lock error".to_string())?;
        let mastered = if !response.should_retry {
            Some(response.native_upgrade_en.as_str())
        } else {
            None
        };
        let _ = db.update_guided_tutor_progress(
            &input.session_id,
            response.next_step_index,
            response.accuracy_score,
            mastered,
        );
    }

    Ok(response)
}

#[tauri::command]
pub fn complete_guided_tutor_session(
    state: State<'_, AppState>,
    input: CompleteGuidedTutorInput,
) -> Result<GuidedTutorSummary, String> {
    let db = state.db.lock().map_err(|_| "DB lock error".to_string())?;
    db.complete_guided_tutor_session(&input)
}

#[tauri::command]
pub fn list_guided_tutor_sessions(
    state: State<'_, AppState>,
    profile_id: String,
) -> Result<Vec<GuidedTutorSessionRecord>, String> {
    let db = state.db.lock().map_err(|_| "DB lock error".to_string())?;
    db.list_guided_tutor_sessions(&profile_id)
}

#[tauri::command]
pub fn list_grammar_topics(grade: Option<i32>) -> Result<Vec<GrammarTopic>, String> {
    Ok(list_gr_topics(grade))
}

#[tauri::command]
pub fn submit_grammar_attempt(
    state: State<'_, AppState>,
    input: GrammarAttemptInput,
) -> Result<GrammarAttemptRecord, String> {
    let db = state.db.lock().map_err(|_| "DB lock error".to_string())?;
    db.submit_grammar_attempt(&input)
}

#[tauri::command]
pub fn list_grammar_progress(
    state: State<'_, AppState>,
    profile_id: String,
) -> Result<Vec<GrammarProgressItem>, String> {
    let db = state.db.lock().map_err(|_| "DB lock error".to_string())?;
    db.list_grammar_progress(&profile_id)
}

#[tauri::command]
pub async fn explain_grammar_mistake(
    state: State<'_, AppState>,
    school_level: String,
    topic_id: String,
    prompt: String,
    user_answer: String,
    correct_answer: String,
    base_explanation_vi: String,
) -> Result<GrammarMistakeExplainResponse, String> {
    let settings = {
        let db = state.db.lock().map_err(|_| "DB lock error".to_string())?;
        db.get_settings()?
    };
    Ok(state
        .ai
        .explain_grammar_mistake(
            &settings,
            &school_level,
            &topic_id,
            &prompt,
            &user_answer,
            &correct_answer,
            &base_explanation_vi,
        )
        .await)
}

#[tauri::command]
pub async fn generate_custom_grammar_drill(
    state: State<'_, AppState>,
    grade: i32,
    focus_topic: String,
) -> Result<Vec<GrammarExercise>, String> {
    let settings = {
        let db = state.db.lock().map_err(|_| "DB lock error".to_string())?;
        db.get_settings()?
    };
    state
        .ai
        .generate_custom_grammar_drill(&settings, grade, &focus_topic)
        .await
}

#[tauri::command]
pub fn list_grade_vocab_pack(grade: i32) -> Result<Vec<crate::models::AddVocabInput>, String> {
    Ok(crate::curriculum::grade_vocab_pack("template", grade))
}

#[tauri::command]
pub fn seed_grade_vocab_to_profile(
    state: State<'_, AppState>,
    profile_id: String,
    grade: i32,
) -> Result<Vec<crate::models::VocabCard>, String> {
    let db = state.db.lock().map_err(|_| "DB lock error".to_string())?;
    db.seed_grade_vocab_to_profile(&profile_id, grade)
}

