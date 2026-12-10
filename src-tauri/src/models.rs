use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StudentProfile {
    pub id: String,
    pub name: String,
    pub grade: i32,
    pub school_level: String, // "cap1" | "cap2" | "cap3"
    pub cefr_level: String,   // "Pre-A1" | "A1" | "A2" | "B1" | "B2"
    pub avatar: String,
    pub xp: i32,
    pub streak_days: i32,
    pub daily_goal_minutes: i32,
    pub last_study_date: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateProfileInput {
    pub name: String,
    pub grade: i32,
    pub school_level: String,
    pub cefr_level: String,
    pub avatar: String,
    pub daily_goal_minutes: Option<i32>,
}

fn default_tts_provider() -> String {
    "edge_native".to_string()
}
fn default_tts_provider_en() -> String {
    "edge_native".to_string()
}
fn default_tts_provider_vi() -> String {
    "vieneu_local".to_string()
}
fn default_native_voice_en() -> String {
    "auto".to_string()
}
fn default_auto_start_vieneu() -> bool {
    true
}
fn default_vieneu_base_url() -> String {
    "http://127.0.0.1:8000/v1".to_string()
}
fn default_vieneu_voice_en() -> String {
    "Mai Anh".to_string()
}
fn default_vieneu_voice_vi() -> String {
    "Ngọc Huyền".to_string()
}
fn default_vieneu_repo_path() -> String {
    r"D:\VieNeu-TTS".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AiSettings {
    pub provider: String, // "offline" | "gemini" | "openai" | "ollama"
    pub gemini_api_key: String,
    pub gemini_model: String,
    pub openai_api_key: String,
    pub openai_base_url: String,
    pub openai_model: String,
    pub ollama_url: String,
    pub ollama_model: String,
    pub default_accent: String, // "en-US" | "en-GB"
    pub default_speed: f64,
    pub parent_pin: String,
    #[serde(default = "default_tts_provider")]
    pub tts_provider: String, // "webspeech" | "vieneu_local" | "vieneu_cloud" | "openai"
    #[serde(default = "default_vieneu_base_url")]
    pub vieneu_base_url: String,
    #[serde(default)]
    pub vieneu_api_key: String,
    #[serde(default = "default_vieneu_voice_en")]
    pub vieneu_voice_en: String,
    #[serde(default = "default_vieneu_voice_vi")]
    pub vieneu_voice_vi: String,
    #[serde(default = "default_vieneu_repo_path")]
    pub vieneu_repo_path: String,
    #[serde(default = "default_tts_provider_en")]
    pub tts_provider_en: String, // "edge_native" | "openai" | "vieneu_local" | "vieneu_cloud" | "webspeech"
    #[serde(default = "default_tts_provider_vi")]
    pub tts_provider_vi: String, // "vieneu_local" | "vieneu_cloud" | "edge_native" | "webspeech"
    #[serde(default = "default_native_voice_en")]
    pub native_voice_en: String, // "auto" or specific e.g. "en-US-AnaNeural"
    #[serde(default = "default_auto_start_vieneu")]
    pub auto_start_vieneu: bool,
}

impl Default for AiSettings {
    fn default() -> Self {
        Self {
            provider: "offline".to_string(),
            gemini_api_key: String::new(),
            gemini_model: "gemini-2.5-flash".to_string(),
            openai_api_key: String::new(),
            openai_base_url: "https://api.openai.com/v1".to_string(),
            openai_model: "gpt-4o-mini".to_string(),
            ollama_url: "http://localhost:11434".to_string(),
            ollama_model: "llama3.1:8b".to_string(),
            default_accent: "en-US".to_string(),
            default_speed: 1.0,
            parent_pin: String::new(),
            tts_provider: default_tts_provider(),
            vieneu_base_url: default_vieneu_base_url(),
            vieneu_api_key: String::new(),
            vieneu_voice_en: default_vieneu_voice_en(),
            vieneu_voice_vi: default_vieneu_voice_vi(),
            vieneu_repo_path: default_vieneu_repo_path(),
            tts_provider_en: default_tts_provider_en(),
            tts_provider_vi: default_tts_provider_vi(),
            native_voice_en: default_native_voice_en(),
            auto_start_vieneu: default_auto_start_vieneu(),
        }
    }
}

/// Public view of settings sent to the UI so raw API keys and PINs are masked.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AiSettingsPublic {
    pub provider: String,
    pub gemini_key_masked: String,
    pub has_gemini_key: bool,
    pub gemini_model: String,
    pub openai_key_masked: String,
    pub has_openai_key: bool,
    pub openai_base_url: String,
    pub openai_model: String,
    pub ollama_url: String,
    pub ollama_model: String,
    pub default_accent: String,
    pub default_speed: f64,
    pub has_parent_pin: bool,
    pub tts_provider: String,
    pub vieneu_base_url: String,
    pub vieneu_key_masked: String,
    pub has_vieneu_key: bool,
    pub vieneu_voice_en: String,
    pub vieneu_voice_vi: String,
    pub vieneu_repo_path: String,
    pub tts_provider_en: String,
    pub tts_provider_vi: String,
    pub native_voice_en: String,
    pub auto_start_vieneu: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateAiSettingsInput {
    pub provider: String,
    pub gemini_api_key: Option<String>,
    pub gemini_model: String,
    pub openai_api_key: Option<String>,
    pub openai_base_url: String,
    pub openai_model: String,
    pub ollama_url: String,
    pub ollama_model: String,
    pub default_accent: String,
    pub default_speed: f64,
    pub parent_pin: Option<String>,
    pub clear_parent_pin: Option<bool>,
    pub tts_provider: Option<String>,
    pub vieneu_base_url: Option<String>,
    pub vieneu_api_key: Option<String>,
    pub vieneu_voice_en: Option<String>,
    pub vieneu_voice_vi: Option<String>,
    pub vieneu_repo_path: Option<String>,
    pub tts_provider_en: Option<String>,
    pub tts_provider_vi: Option<String>,
    pub native_voice_en: Option<String>,
    pub auto_start_vieneu: Option<bool>,
}

impl AiSettings {
    pub fn to_public(&self) -> AiSettingsPublic {
        AiSettingsPublic {
            provider: self.provider.clone(),
            gemini_key_masked: mask_secret(&self.gemini_api_key),
            has_gemini_key: !self.gemini_api_key.trim().is_empty(),
            gemini_model: self.gemini_model.clone(),
            openai_key_masked: mask_secret(&self.openai_api_key),
            has_openai_key: !self.openai_api_key.trim().is_empty(),
            openai_base_url: self.openai_base_url.clone(),
            openai_model: self.openai_model.clone(),
            ollama_url: self.ollama_url.clone(),
            ollama_model: self.ollama_model.clone(),
            default_accent: self.default_accent.clone(),
            default_speed: self.default_speed,
            has_parent_pin: !self.parent_pin.trim().is_empty(),
            tts_provider: self.tts_provider.clone(),
            vieneu_base_url: self.vieneu_base_url.clone(),
            vieneu_key_masked: mask_secret(&self.vieneu_api_key),
            has_vieneu_key: !self.vieneu_api_key.trim().is_empty(),
            vieneu_voice_en: self.vieneu_voice_en.clone(),
            vieneu_voice_vi: self.vieneu_voice_vi.clone(),
            vieneu_repo_path: self.vieneu_repo_path.clone(),
            tts_provider_en: self.tts_provider_en.clone(),
            tts_provider_vi: self.tts_provider_vi.clone(),
            native_voice_en: self.native_voice_en.clone(),
            auto_start_vieneu: self.auto_start_vieneu,
        }
    }
}

pub fn mask_secret(secret: &str) -> String {
    let trimmed = secret.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let chars: Vec<char> = trimmed.chars().collect();
    if chars.len() <= 6 {
        return "******".to_string();
    }
    let tail: String = chars[chars.len() - 4..].iter().collect();
    format!("••••••{}", tail)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VieneuVoiceInfo {
    pub id: String,
    pub name: String,
    pub region: String,
    pub gender: String,
    pub description: String,
    pub featured: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeVoiceInfo {
    pub id: String,
    pub name: String,
    pub locale: String,
    pub accent_label: String,
    pub gender: String,
    pub recommended_level: String,
    pub description_vi: String,
    pub featured: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TtsEngineStatus {
    pub vieneu_running: bool,
    pub vieneu_ready: bool,
    pub vieneu_repo_found: bool,
    pub native_en_ready: bool,
    pub active_en_provider: String,
    pub active_vi_provider: String,
    pub cache_entries: usize,
    pub cache_size_mb: f64,
}

pub fn default_tier() -> String {
    "basic".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct LessonRecord {
    pub id: String,
    pub school_level: String,
    pub skill: String, // "listening" | "speaking" | "reading" | "writing" | "roleplay"
    pub title: String,
    pub title_vi: String,
    pub cefr: String,
    pub topic: String,
    pub duration_minutes: i32,
    pub content: serde_json::Value,
    pub is_custom: bool,
    #[serde(default)]
    pub grade: Option<i32>,
    #[serde(default = "default_tier")]
    pub difficulty_tier: String,
    #[serde(default)]
    pub unit_tag: String,
    #[serde(default)]
    pub voice_preset: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlacementQuestion {
    pub id: String,
    pub order_index: i32,
    pub target_level: String,
    pub skill_tag: String,
    pub prompt_en: String,
    pub prompt_vi: String,
    pub options: Vec<String>,
    pub correct_index: usize,
    pub explanation_vi: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VocabCard {
    pub id: String,
    pub profile_id: String,
    pub word: String,
    pub phonetic: String,
    pub meaning_vi: String,
    pub part_of_speech: String,
    pub example_en: String,
    pub example_vi: String,
    pub school_level: String,
    pub ease_factor: f64,
    pub interval_days: i32,
    pub repetitions: i32,
    pub due_at: String,
    pub last_reviewed_at: Option<String>,
    #[serde(default)]
    pub grade: Option<i32>,
    #[serde(default = "default_tier")]
    pub difficulty_tier: String,
    #[serde(default)]
    pub unit_tag: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct AddVocabInput {
    pub profile_id: String,
    pub word: String,
    pub phonetic: String,
    pub meaning_vi: String,
    pub part_of_speech: String,
    pub example_en: String,
    pub example_vi: String,
    pub school_level: String,
    #[serde(default)]
    pub grade: Option<i32>,
    #[serde(default = "default_tier")]
    pub difficulty_tier: String,
    #[serde(default)]
    pub unit_tag: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivityLog {
    pub id: String,
    pub profile_id: String,
    pub skill: String,
    pub lesson_id: Option<String>,
    pub title: String,
    pub score: i32,
    pub xp_earned: i32,
    pub duration_seconds: i32,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordActivityInput {
    pub profile_id: String,
    pub skill: String,
    pub lesson_id: Option<String>,
    pub title: String,
    pub score: i32,
    pub xp_earned: i32,
    pub duration_seconds: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SkillStat {
    pub skill: String,
    pub completed_count: i32,
    pub average_score: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DailyActivityPoint {
    pub date: String,
    pub minutes: i32,
    pub xp: i32,
    pub count: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LessonProgressItem {
    pub lesson_id: String,
    pub attempts: i32,
    pub best_score: i32,
    pub last_completed_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileExportBundle {
    pub version: String,
    pub exported_at: String,
    pub profile: StudentProfile,
    pub vocab_cards: Vec<VocabCard>,
    pub activity_logs: Vec<ActivityLog>,
    pub writing_submissions: Vec<WritingSubmissionRecord>,
    #[serde(default)]
    pub assessment_attempts: Vec<AssessmentAttemptRecord>,
    #[serde(default)]
    pub mistake_notes: Vec<MistakeNoteRecord>,
    #[serde(default)]
    pub competency_snapshots: Vec<CompetencySnapshot>,
    #[serde(default)]
    pub grammar_attempts: Vec<GrammarAttemptRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProgressOverview {
    pub profile: StudentProfile,
    pub skill_stats: Vec<SkillStat>,
    pub total_vocab: i32,
    pub mastered_vocab: i32,
    pub due_vocab: i32,
    pub total_minutes: i32,
    pub recent_logs: Vec<ActivityLog>,
    pub badges: Vec<String>,
    #[serde(default)]
    pub daily_activity: Vec<DailyActivityPoint>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoleplayHint {
    pub en: String,
    pub vi: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatMessageRecord {
    pub id: String,
    pub profile_id: String,
    pub scenario_id: String,
    pub role: String, // "user" | "assistant"
    pub content_en: String,
    pub content_vi: Option<String>,
    pub hints: Vec<RoleplayHint>,
    pub feedback_vi: Option<String>,
    pub corrected_en: Option<String>,
    pub native_upgrade_en: Option<String>,
    pub pronunciation_note_vi: Option<String>,
    pub completed_goals: Vec<usize>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoleplayTurnInput {
    pub profile_id: String,
    pub scenario_id: String,
    pub scenario_title: String,
    pub school_level: String,
    pub persona: Option<String>,
    pub goals: Option<Vec<String>>,
    pub completed_goals: Option<Vec<usize>>,
    pub user_message: String,
    pub audio_base64: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoleplayTurnResponse {
    pub user_transcript: String,
    pub reply_en: String,
    pub reply_vi: String,
    pub hints: Vec<RoleplayHint>,
    pub feedback_vi: Option<String>,
    pub corrected_en: Option<String>,
    pub native_upgrade_en: Option<String>,
    pub pronunciation_note_vi: Option<String>,
    pub newly_completed_goals: Vec<usize>,
    pub safety_flagged: bool,
    pub provider_used: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UsefulPhraseItem {
    pub phrase: String,
    pub phonetic: String,
    pub meaning_vi: String,
    pub example_en: String,
    pub example_vi: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoleplaySessionSummary {
    pub overall_score: i32,
    pub fluency_score: i32,
    pub grammar_score: i32,
    pub goal_completion_percent: i32,
    pub xp_awarded: i32,
    pub summary_vi: String,
    pub strengths_vi: Vec<String>,
    pub next_focus_vi: String,
    pub useful_phrases: Vec<UsefulPhraseItem>,
    pub provider_used: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateCustomRoleplayInput {
    pub school_level: String,
    pub title_vi: String,
    pub persona: String,
    pub setting_desc: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WritingCorrection {
    pub original: String,
    pub corrected: String,
    pub error_type: String,
    pub explanation_vi: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WritingCriteria {
    pub task_response: i32,
    pub coherence: i32,
    pub vocabulary: i32,
    pub grammar: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WritingFeedback {
    pub overall_score: i32,
    pub criteria: WritingCriteria,
    pub summary_vi: String,
    pub corrections: Vec<WritingCorrection>,
    pub paraphrased_version: String,
    pub vocabulary_upgrades: Vec<String>,
    pub provider_used: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WordPronunciationScore {
    pub word: String,
    pub status: String, // "exact" | "close" | "missing"
    pub tip_vi: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PronunciationFeedback {
    pub accuracy_score: i32,
    pub fluency_score: i32,
    pub transcript: String,
    pub word_scores: Vec<WordPronunciationScore>,
    pub vietnamese_tips: Vec<String>,
    pub encouragement_vi: String,
    pub provider_used: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReadingWordLookup {
    pub word: String,
    pub phonetic: String,
    pub part_of_speech: String,
    pub meaning_vi: String,
    pub explanation_vi: String,
    pub example_en: String,
    pub example_vi: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TtsAudioResponse {
    pub audio_base64: Option<String>,
    pub mime_type: Option<String>,
    pub fallback_web_speech: bool,
    pub rate: f64,
    pub accent: String,
    pub provider_used: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WritingSubmissionRecord {
    pub id: String,
    pub profile_id: String,
    pub lesson_id: String,
    pub prompt_title: String,
    pub submitted_text: String,
    pub feedback: WritingFeedback,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BenchmarkQuestion {
    pub id: String,
    pub skill: String,
    pub prompt_en: String,
    pub prompt_vi: String,
    pub audio_script: Option<String>,
    pub passage: Option<String>,
    pub options: Vec<String>,
    pub correct_index: usize,
    pub explanation_vi: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BenchmarkAssessment {
    pub id: String,
    pub school_level: String,
    pub title: String,
    pub title_vi: String,
    pub cefr_target: String,
    pub description_vi: String,
    pub duration_minutes: i32,
    pub questions: Vec<BenchmarkQuestion>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SubmitAssessmentInput {
    pub profile_id: String,
    pub assessment_id: String,
    pub title: String,
    pub school_level: String,
    pub total_questions: i32,
    pub correct_count: i32,
    pub score: i32,
    pub skill_breakdown: Vec<SkillStat>,
    pub weak_skills: Vec<String>,
    pub summary_vi: String,
    pub duration_seconds: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssessmentAttemptRecord {
    pub id: String,
    pub profile_id: String,
    pub assessment_id: String,
    pub title: String,
    pub school_level: String,
    pub total_questions: i32,
    pub correct_count: i32,
    pub score: i32,
    pub skill_breakdown: Vec<SkillStat>,
    pub weak_skills: Vec<String>,
    pub summary_vi: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DailyQuestItem {
    pub id: String,
    pub title_vi: String,
    pub description_vi: String,
    pub current: i32,
    pub target: i32,
    pub xp_reward: i32,
    pub completed: bool,
    pub target_tab: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AchievementBadge {
    pub id: String,
    pub icon: String,
    pub title_vi: String,
    pub description_vi: String,
    pub category: String,
    pub unlocked: bool,
    pub progress: i32,
    pub target: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SkillDiagnosticItem {
    pub skill: String,
    pub label_vi: String,
    pub score: i32,
    pub completed_count: i32,
    pub status: String,
    pub weakness_note_vi: String,
    pub recommended_lesson_id: Option<String>,
    pub recommended_lesson_title: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MistakeNoteRecord {
    pub id: String,
    pub profile_id: String,
    pub source_skill: String,
    pub item_text: String,
    pub correction_text: String,
    pub note_vi: String,
    pub resolved: bool,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AddMistakeNoteInput {
    pub profile_id: String,
    pub source_skill: String,
    pub item_text: String,
    pub correction_text: String,
    pub note_vi: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompetencySnapshot {
    pub id: String,
    pub profile_id: String,
    pub overall_score: i32,
    pub listening_score: i32,
    pub speaking_score: i32,
    pub reading_score: i32,
    pub writing_score: i32,
    pub roleplay_score: i32,
    pub vocab_score: i32,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MascotProfileConfig {
    pub profile_id: String,
    pub equipped_accessory: String,
    pub unlocked_accessories: Vec<String>,
    pub theme_accent: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompetencyReport {
    pub profile: StudentProfile,
    pub overall_score: i32,
    pub estimated_cefr: String,
    pub weekly_minutes: i32,
    pub total_lessons_completed: i32,
    pub radar_axes: Vec<SkillDiagnosticItem>,
    pub strengths_vi: Vec<String>,
    pub skill_gaps_vi: Vec<String>,
    pub recent_assessments: Vec<AssessmentAttemptRecord>,
    pub daily_quests: Vec<DailyQuestItem>,
    pub achievements: Vec<AchievementBadge>,
    pub parent_summary_vi: String,
    #[serde(default)]
    pub snapshots: Vec<CompetencySnapshot>,
    #[serde(default)]
    pub recent_mistakes: Vec<MistakeNoteRecord>,
    #[serde(default)]
    pub vietnamese_error_summary: Vec<String>,
    #[serde(default)]
    pub seven_day_plan_vi: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GuidedTutorStep {
    pub step_index: i32,
    pub phase: String,
    pub title_vi: String,
    pub teacher_prompt_en: String,
    pub teacher_prompt_vi: String,
    pub target_phrase_en: String,
    pub target_ipa: String,
    pub native_upgrade_en: String,
    pub native_why_vi: String,
    pub model_hint_en: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GuidedTutorTrack {
    pub id: String,
    pub school_level: String,
    pub title: String,
    pub topic_vi: String,
    pub focus_skill_vi: String,
    pub cefr: String,
    pub estimated_minutes: i32,
    pub steps: Vec<GuidedTutorStep>,
    #[serde(default)]
    pub grade: Option<i32>,
    #[serde(default = "default_tier")]
    pub difficulty_tier: String,
    #[serde(default)]
    pub unit_tag: String,
    #[serde(default)]
    pub voice_preset: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StartGuidedTutorInput {
    pub profile_id: String,
    pub school_level: String,
    pub track_id: Option<String>,
    pub custom_topic: Option<String>,
    pub auto_pick_weakness: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GuidedTutorSessionRecord {
    pub id: String,
    pub profile_id: String,
    pub track_id: String,
    pub topic_title: String,
    pub school_level: String,
    pub current_step: i32,
    pub avg_accuracy: i32,
    pub phrases_mastered: Vec<String>,
    pub status: String,
    pub created_at: String,
    pub completed_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GuidedTutorSessionStartResponse {
    pub session: GuidedTutorSessionRecord,
    pub track: GuidedTutorTrack,
    pub teacher_persona_name: String,
    pub teacher_intro_en: String,
    pub teacher_intro_vi: String,
    pub recommended_speed: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GuidedTutorWordScore {
    pub word: String,
    pub status: String,
    pub ipa: Option<String>,
    pub tip_vi: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GuidedTutorTurnInput {
    pub session_id: String,
    pub profile_id: String,
    pub school_level: String,
    pub track_id: String,
    pub step_index: i32,
    pub attempt_in_step: i32,
    pub is_respeak_mode: bool,
    pub expected_phrase_en: String,
    pub user_message: String,
    pub audio_base64: Option<String>,
    pub audio_mime_type: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GuidedTutorTurnResponse {
    pub transcript: String,
    pub accuracy_score: i32,
    pub fluency_score: i32,
    pub word_scores: Vec<GuidedTutorWordScore>,
    pub pronunciation_tips_vi: Vec<String>,
    pub corrected_en: Option<String>,
    pub native_upgrade_en: String,
    pub native_why_vi: String,
    pub teacher_reply_en: String,
    pub teacher_reply_vi: String,
    pub next_target_phrase_en: Option<String>,
    pub next_target_ipa: Option<String>,
    pub should_retry: bool,
    pub step_completed: bool,
    pub next_step_index: i32,
    pub session_completed: bool,
    pub provider_used: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompleteGuidedTutorInput {
    pub session_id: String,
    pub profile_id: String,
    pub avg_accuracy: i32,
    pub phrases_mastered: Vec<String>,
    pub duration_seconds: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GuidedTutorSummary {
    pub session_id: String,
    pub avg_accuracy: i32,
    pub xp_earned: i32,
    pub phrases_mastered: Vec<String>,
    pub coach_summary_vi: String,
    pub profile: StudentProfile,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GrammarExample {
    pub en: String,
    pub vi: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GrammarExercise {
    pub id: String,
    /// "mcq" | "fill_blank" | "error_spot" | "rewrite"
    pub kind: String,
    pub prompt: String,
    #[serde(default)]
    pub options: Vec<String>,
    pub correct_answer: String,
    #[serde(default)]
    pub accepted_answers: Vec<String>,
    #[serde(default)]
    pub word_bank: Vec<String>,
    pub explanation_vi: String,
    pub grammar_point: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GrammarTopic {
    pub id: String,
    pub grade: i32,
    pub school_level: String,
    pub title: String,
    pub title_vi: String,
    pub is_exam: bool,
    pub duration_minutes: i32,
    pub formula_summary: String,
    pub usage_rules_vi: Vec<String>,
    pub signal_words: Vec<String>,
    pub common_mistakes_vi: Vec<String>,
    pub examples: Vec<GrammarExample>,
    pub exercises: Vec<GrammarExercise>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GrammarAttemptInput {
    pub profile_id: String,
    pub topic_id: String,
    pub grade: i32,
    pub title: String,
    pub is_exam: bool,
    pub total_questions: i32,
    pub correct_count: i32,
    pub score: i32,
    pub wrong_points: Vec<String>,
    pub duration_seconds: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GrammarAttemptRecord {
    pub id: String,
    pub profile_id: String,
    pub topic_id: String,
    pub grade: i32,
    pub title: String,
    pub is_exam: bool,
    pub total_questions: i32,
    pub correct_count: i32,
    pub score: i32,
    pub wrong_points: Vec<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GrammarProgressItem {
    pub topic_id: String,
    pub grade: i32,
    pub attempts: i32,
    pub best_score: i32,
    pub last_score: i32,
    pub last_attempt_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GrammarMistakeExplainResponse {
    pub explanation_vi: String,
    pub formula_tip_vi: String,
    pub memory_trick_vi: String,
    pub provider_used: String,
}
