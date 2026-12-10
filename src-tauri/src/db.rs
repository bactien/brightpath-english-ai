use crate::models::{
    AchievementBadge, ActivityLog, AddMistakeNoteInput, AddVocabInput, AiSettings,
    AssessmentAttemptRecord, ChatMessageRecord, CompetencyReport, CompetencySnapshot,
    CompleteGuidedTutorInput, CreateProfileInput, DailyActivityPoint, DailyQuestItem,
    GrammarAttemptInput, GrammarAttemptRecord, GrammarProgressItem, GuidedTutorSessionRecord,
    GuidedTutorSummary, LessonProgressItem, LessonRecord, MascotProfileConfig, MistakeNoteRecord,
    PlacementQuestion, ProfileExportBundle, ProgressOverview, RecordActivityInput, RoleplayHint,
    SkillDiagnosticItem, SkillStat, StudentProfile, SubmitAssessmentInput, UpdateAiSettingsInput,
    VocabCard, WritingFeedback, WritingSubmissionRecord,
};
use crate::seed::{default_lessons, default_placement_questions, starter_vocab_for_level};
use crate::srs::{compute_next_sm2, ReviewRating};
use chrono::Utc;
use rusqlite::{params, Connection, OptionalExtension};
use sha2::{Digest, Sha256};
use std::path::Path;
use uuid::Uuid;

pub fn hash_parent_pin(pin: &str) -> String {
    let trimmed = pin.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if trimmed.starts_with("sha256:v1:") {
        return trimmed.to_string();
    }
    let salt = Uuid::new_v4().simple().to_string();
    let mut hasher = Sha256::new();
    hasher.update(format!("{}:{}", salt, trimmed).as_bytes());
    let digest = format!("{:x}", hasher.finalize());
    format!("sha256:v1:{}:{}", salt, digest)
}

pub fn verify_parent_pin_hash(stored: &str, candidate: &str) -> bool {
    let s = stored.trim();
    if s.is_empty() {
        return true;
    }
    let c = candidate.trim();
    if let Some(rest) = s.strip_prefix("sha256:v1:") {
        if let Some((salt, expected_hex)) = rest.split_once(':') {
            let mut hasher = Sha256::new();
            hasher.update(format!("{}:{}", salt, c).as_bytes());
            let actual = format!("{:x}", hasher.finalize());
            return actual == expected_hex;
        }
        return false;
    }
    // Backward compatibility with legacy plaintext PINs stored prior to v2.0.0
    s == c
}

pub struct Database {
    conn: Connection,
}

impl Database {
    pub fn open(path: &Path) -> Result<Self, String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("Không tạo được thư mục dữ liệu: {}", e))?;
        }
        let conn = Connection::open(path).map_err(|e| format!("Lỗi mở SQLite: {}", e))?;
        let db = Self { conn };
        db.init_schema_and_seed()?;
        Ok(db)
    }

    #[cfg(test)]
    pub fn open_in_memory() -> Result<Self, String> {
        let conn = Connection::open_in_memory().map_err(|e| format!("Lỗi mở SQLite memory: {}", e))?;
        let db = Self { conn };
        db.init_schema_and_seed()?;
        Ok(db)
    }

    fn init_schema_and_seed(&self) -> Result<(), String> {
        self.conn
            .execute_batch(
                r#"
            PRAGMA foreign_keys = ON;

            CREATE TABLE IF NOT EXISTS profiles (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                grade INTEGER NOT NULL,
                school_level TEXT NOT NULL,
                cefr_level TEXT NOT NULL,
                avatar TEXT NOT NULL,
                xp INTEGER NOT NULL DEFAULT 0,
                streak_days INTEGER NOT NULL DEFAULT 1,
                daily_goal_minutes INTEGER NOT NULL DEFAULT 15,
                last_study_date TEXT,
                created_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS settings (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS lessons (
                id TEXT PRIMARY KEY,
                school_level TEXT NOT NULL,
                skill TEXT NOT NULL,
                title TEXT NOT NULL,
                title_vi TEXT NOT NULL,
                cefr TEXT NOT NULL,
                topic TEXT NOT NULL,
                duration_minutes INTEGER NOT NULL,
                content_json TEXT NOT NULL,
                is_custom INTEGER NOT NULL DEFAULT 0,
                grade INTEGER,
                difficulty_tier TEXT NOT NULL DEFAULT 'basic',
                unit_tag TEXT NOT NULL DEFAULT '',
                voice_preset TEXT
            );

            CREATE TABLE IF NOT EXISTS placement_questions (
                id TEXT PRIMARY KEY,
                order_index INTEGER NOT NULL,
                target_level TEXT NOT NULL,
                skill_tag TEXT NOT NULL,
                prompt_en TEXT NOT NULL,
                prompt_vi TEXT NOT NULL,
                options_json TEXT NOT NULL,
                correct_index INTEGER NOT NULL,
                explanation_vi TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS vocab_cards (
                id TEXT PRIMARY KEY,
                profile_id TEXT NOT NULL,
                word TEXT NOT NULL,
                phonetic TEXT NOT NULL,
                meaning_vi TEXT NOT NULL,
                part_of_speech TEXT NOT NULL,
                example_en TEXT NOT NULL,
                example_vi TEXT NOT NULL,
                school_level TEXT NOT NULL,
                ease_factor REAL NOT NULL DEFAULT 2.5,
                interval_days INTEGER NOT NULL DEFAULT 0,
                repetitions INTEGER NOT NULL DEFAULT 0,
                due_at TEXT NOT NULL,
                last_reviewed_at TEXT,
                grade INTEGER,
                difficulty_tier TEXT NOT NULL DEFAULT 'basic',
                unit_tag TEXT NOT NULL DEFAULT '',
                FOREIGN KEY (profile_id) REFERENCES profiles(id) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS activity_logs (
                id TEXT PRIMARY KEY,
                profile_id TEXT NOT NULL,
                skill TEXT NOT NULL,
                lesson_id TEXT,
                title TEXT NOT NULL,
                score INTEGER NOT NULL,
                xp_earned INTEGER NOT NULL,
                duration_seconds INTEGER NOT NULL,
                created_at TEXT NOT NULL,
                FOREIGN KEY (profile_id) REFERENCES profiles(id) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS chat_messages (
                id TEXT PRIMARY KEY,
                profile_id TEXT NOT NULL,
                scenario_id TEXT NOT NULL,
                role TEXT NOT NULL,
                content_en TEXT NOT NULL,
                content_vi TEXT,
                hints_json TEXT NOT NULL,
                feedback_vi TEXT,
                corrected_en TEXT,
                native_upgrade_en TEXT,
                pronunciation_note_vi TEXT,
                completed_goals_json TEXT NOT NULL DEFAULT '[]',
                created_at TEXT NOT NULL,
                FOREIGN KEY (profile_id) REFERENCES profiles(id) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS writing_submissions (
                id TEXT PRIMARY KEY,
                profile_id TEXT NOT NULL,
                lesson_id TEXT NOT NULL,
                prompt_title TEXT NOT NULL,
                submitted_text TEXT NOT NULL,
                feedback_json TEXT NOT NULL,
                created_at TEXT NOT NULL,
                FOREIGN KEY (profile_id) REFERENCES profiles(id) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS assessment_attempts (
                id TEXT PRIMARY KEY,
                profile_id TEXT NOT NULL,
                assessment_id TEXT NOT NULL,
                title TEXT NOT NULL,
                school_level TEXT NOT NULL,
                total_questions INTEGER NOT NULL,
                correct_count INTEGER NOT NULL,
                score INTEGER NOT NULL,
                skill_breakdown_json TEXT NOT NULL,
                weak_skills_json TEXT NOT NULL,
                summary_vi TEXT NOT NULL,
                created_at TEXT NOT NULL,
                FOREIGN KEY (profile_id) REFERENCES profiles(id) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS mistake_notes (
                id TEXT PRIMARY KEY,
                profile_id TEXT NOT NULL,
                source_skill TEXT NOT NULL,
                item_text TEXT NOT NULL,
                correction_text TEXT NOT NULL,
                note_vi TEXT NOT NULL,
                resolved INTEGER NOT NULL DEFAULT 0,
                created_at TEXT NOT NULL,
                FOREIGN KEY (profile_id) REFERENCES profiles(id) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS competency_snapshots (
                id TEXT PRIMARY KEY,
                profile_id TEXT NOT NULL,
                overall_score INTEGER NOT NULL,
                listening_score INTEGER NOT NULL,
                speaking_score INTEGER NOT NULL,
                reading_score INTEGER NOT NULL,
                writing_score INTEGER NOT NULL,
                roleplay_score INTEGER NOT NULL,
                vocab_score INTEGER NOT NULL,
                created_at TEXT NOT NULL,
                FOREIGN KEY (profile_id) REFERENCES profiles(id) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS mascot_cosmetics (
                profile_id TEXT PRIMARY KEY,
                equipped_accessory TEXT NOT NULL DEFAULT 'none',
                unlocked_json TEXT NOT NULL DEFAULT '["none"]',
                theme_accent TEXT NOT NULL DEFAULT 'default',
                FOREIGN KEY (profile_id) REFERENCES profiles(id) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS guided_tutor_sessions (
                id TEXT PRIMARY KEY,
                profile_id TEXT NOT NULL,
                track_id TEXT NOT NULL,
                topic_title TEXT NOT NULL,
                school_level TEXT NOT NULL,
                current_step INTEGER NOT NULL DEFAULT 1,
                avg_accuracy INTEGER NOT NULL DEFAULT 0,
                phrases_mastered_json TEXT NOT NULL DEFAULT '[]',
                status TEXT NOT NULL DEFAULT 'active',
                created_at TEXT NOT NULL,
                completed_at TEXT,
                FOREIGN KEY (profile_id) REFERENCES profiles(id) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS grammar_attempts (
                id TEXT PRIMARY KEY,
                profile_id TEXT NOT NULL,
                topic_id TEXT NOT NULL,
                grade INTEGER NOT NULL,
                title TEXT NOT NULL,
                is_exam INTEGER NOT NULL DEFAULT 0,
                total_questions INTEGER NOT NULL,
                correct_count INTEGER NOT NULL,
                score INTEGER NOT NULL,
                wrong_points_json TEXT NOT NULL DEFAULT '[]',
                created_at TEXT NOT NULL,
                FOREIGN KEY (profile_id) REFERENCES profiles(id) ON DELETE CASCADE
            );
            "#,
            )
            .map_err(|e| format!("Lỗi khởi tạo schema SQLite: {}", e))?;

        self.migrate_chat_columns()?;
        self.migrate_curriculum_columns()?;
        self.ensure_indexes()?;
        self.seed_curriculum()?;
        self.seed_default_profiles()?;
        Ok(())
    }

    fn ensure_indexes(&self) -> Result<(), String> {
        self.conn
            .execute_batch(
                r#"
                CREATE INDEX IF NOT EXISTS idx_activity_logs_profile_date
                    ON activity_logs (profile_id, created_at DESC);
                CREATE INDEX IF NOT EXISTS idx_vocab_cards_profile_due
                    ON vocab_cards (profile_id, due_at ASC);
                CREATE INDEX IF NOT EXISTS idx_chat_messages_profile_scenario
                    ON chat_messages (profile_id, scenario_id, created_at ASC);
                CREATE INDEX IF NOT EXISTS idx_grammar_attempts_profile_topic
                    ON grammar_attempts (profile_id, topic_id, created_at DESC);
                CREATE INDEX IF NOT EXISTS idx_lessons_grade_skill_tier
                    ON lessons (grade, skill, difficulty_tier);
                CREATE INDEX IF NOT EXISTS idx_mistake_notes_profile_resolved
                    ON mistake_notes (profile_id, resolved);
                "#,
            )
            .map_err(|e| format!("Lỗi khởi tạo chỉ mục SQLite: {}", e))
    }

    fn migrate_curriculum_columns(&self) -> Result<(), String> {
        let ensure_cols = |table: &str, cols: &[(&str, &str)]| -> Result<(), String> {
            let mut stmt = self
                .conn
                .prepare(&format!("PRAGMA table_info({})", table))
                .map_err(|e| e.to_string())?;
            let existing: Vec<String> = stmt
                .query_map([], |r| r.get::<_, String>(1))
                .map_err(|e| e.to_string())?
                .collect::<Result<Vec<_>, _>>()
                .map_err(|e| e.to_string())?;
            for (col, sql) in cols {
                if !existing.iter().any(|c| c == col) {
                    self.conn.execute(sql, []).map_err(|e| e.to_string())?;
                }
            }
            Ok(())
        };

        ensure_cols(
            "lessons",
            &[
                ("grade", "ALTER TABLE lessons ADD COLUMN grade INTEGER"),
                (
                    "difficulty_tier",
                    "ALTER TABLE lessons ADD COLUMN difficulty_tier TEXT NOT NULL DEFAULT 'basic'",
                ),
                (
                    "unit_tag",
                    "ALTER TABLE lessons ADD COLUMN unit_tag TEXT NOT NULL DEFAULT ''",
                ),
                ("voice_preset", "ALTER TABLE lessons ADD COLUMN voice_preset TEXT"),
            ],
        )?;

        ensure_cols(
            "vocab_cards",
            &[
                ("grade", "ALTER TABLE vocab_cards ADD COLUMN grade INTEGER"),
                (
                    "difficulty_tier",
                    "ALTER TABLE vocab_cards ADD COLUMN difficulty_tier TEXT NOT NULL DEFAULT 'basic'",
                ),
                (
                    "unit_tag",
                    "ALTER TABLE vocab_cards ADD COLUMN unit_tag TEXT NOT NULL DEFAULT ''",
                ),
            ],
        )?;

        Ok(())
    }

    fn migrate_chat_columns(&self) -> Result<(), String> {
        let mut stmt = self
            .conn
            .prepare("PRAGMA table_info(chat_messages)")
            .map_err(|e| e.to_string())?;
        let existing: Vec<String> = stmt
            .query_map([], |r| r.get::<_, String>(1))
            .map_err(|e| e.to_string())?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;

        let additions = [
            ("corrected_en", "ALTER TABLE chat_messages ADD COLUMN corrected_en TEXT"),
            ("native_upgrade_en", "ALTER TABLE chat_messages ADD COLUMN native_upgrade_en TEXT"),
            ("pronunciation_note_vi", "ALTER TABLE chat_messages ADD COLUMN pronunciation_note_vi TEXT"),
            (
                "completed_goals_json",
                "ALTER TABLE chat_messages ADD COLUMN completed_goals_json TEXT NOT NULL DEFAULT '[]'",
            ),
        ];

        for (col, sql) in additions {
            if !existing.iter().any(|c| c == col) {
                self.conn.execute(sql, []).map_err(|e| e.to_string())?;
            }
        }
        Ok(())
    }

    fn seed_curriculum(&self) -> Result<(), String> {
        for lesson in default_lessons() {
            self.upsert_builtin_lesson(&lesson)?;
        }

        let pt_count: i64 = self
            .conn
            .query_row("SELECT COUNT(*) FROM placement_questions", [], |r| r.get(0))
            .map_err(|e| e.to_string())?;

        if pt_count < 15 {
            for q in default_placement_questions() {
                let opts = serde_json::to_string(&q.options).map_err(|e| e.to_string())?;
                self.conn
                    .execute(
                        "INSERT INTO placement_questions (id, order_index, target_level, skill_tag, prompt_en, prompt_vi, options_json, correct_index, explanation_vi)
                         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
                         ON CONFLICT(id) DO UPDATE SET
                           order_index = excluded.order_index,
                           target_level = excluded.target_level,
                           skill_tag = excluded.skill_tag,
                           prompt_en = excluded.prompt_en,
                           prompt_vi = excluded.prompt_vi,
                           options_json = excluded.options_json,
                           correct_index = excluded.correct_index,
                           explanation_vi = excluded.explanation_vi",
                        params![
                            q.id,
                            q.order_index,
                            q.target_level,
                            q.skill_tag,
                            q.prompt_en,
                            q.prompt_vi,
                            opts,
                            q.correct_index as i64,
                            q.explanation_vi
                        ],
                    )
                    .map_err(|e| e.to_string())?;
            }
        }
        Ok(())
    }

    fn seed_default_profiles(&self) -> Result<(), String> {
        let count: i64 = self
            .conn
            .query_row("SELECT COUNT(*) FROM profiles", [], |r| r.get(0))
            .map_err(|e| e.to_string())?;
        if count > 0 {
            return Ok(());
        }

        let starters = vec![
            CreateProfileInput {
                name: "Bé An (Tiểu học)".to_string(),
                grade: 4,
                school_level: "cap1".to_string(),
                cefr_level: "A1".to_string(),
                avatar: "🦁".to_string(),
                daily_goal_minutes: Some(15),
            },
            CreateProfileInput {
                name: "Minh Khang (THCS)".to_string(),
                grade: 8,
                school_level: "cap2".to_string(),
                cefr_level: "A2".to_string(),
                avatar: "🚀".to_string(),
                daily_goal_minutes: Some(20),
            },
            CreateProfileInput {
                name: "Thảo Vy (THPT)".to_string(),
                grade: 11,
                school_level: "cap3".to_string(),
                cefr_level: "B1".to_string(),
                avatar: "🎓".to_string(),
                daily_goal_minutes: Some(25),
            },
        ];

        for p in starters {
            self.create_profile(&p)?;
        }
        Ok(())
    }

    fn upsert_builtin_lesson(&self, lesson: &LessonRecord) -> Result<(), String> {
        let content_str = serde_json::to_string(&lesson.content).map_err(|e| e.to_string())?;
        self.conn
            .execute(
                "INSERT INTO lessons (id, school_level, skill, title, title_vi, cefr, topic, duration_minutes, content_json, is_custom, grade, difficulty_tier, unit_tag, voice_preset)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, 0, ?10, ?11, ?12, ?13)
                 ON CONFLICT(id) DO UPDATE SET
                   school_level = excluded.school_level,
                   skill = excluded.skill,
                   title = excluded.title,
                   title_vi = excluded.title_vi,
                   cefr = excluded.cefr,
                   topic = excluded.topic,
                   duration_minutes = excluded.duration_minutes,
                   content_json = excluded.content_json,
                   grade = excluded.grade,
                   difficulty_tier = excluded.difficulty_tier,
                   unit_tag = excluded.unit_tag,
                   voice_preset = excluded.voice_preset
                 WHERE lessons.is_custom = 0",
                params![
                    lesson.id,
                    lesson.school_level,
                    lesson.skill,
                    lesson.title,
                    lesson.title_vi,
                    lesson.cefr,
                    lesson.topic,
                    lesson.duration_minutes,
                    content_str,
                    lesson.grade,
                    lesson.difficulty_tier,
                    lesson.unit_tag,
                    lesson.voice_preset,
                ],
            )
            .map_err(|e| format!("Lỗi đồng bộ bài học mẫu: {}", e))?;
        Ok(())
    }

    fn insert_lesson_internal(&self, lesson: &LessonRecord) -> Result<(), String> {
        let content_str = serde_json::to_string(&lesson.content).map_err(|e| e.to_string())?;
        self.conn
            .execute(
                "INSERT INTO lessons (id, school_level, skill, title, title_vi, cefr, topic, duration_minutes, content_json, is_custom, grade, difficulty_tier, unit_tag, voice_preset)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
                params![
                    lesson.id,
                    lesson.school_level,
                    lesson.skill,
                    lesson.title,
                    lesson.title_vi,
                    lesson.cefr,
                    lesson.topic,
                    lesson.duration_minutes,
                    content_str,
                    if lesson.is_custom { 1 } else { 0 },
                    lesson.grade,
                    lesson.difficulty_tier,
                    lesson.unit_tag,
                    lesson.voice_preset,
                ],
            )
            .map_err(|e| format!("Lỗi lưu bài học: {}", e))?;
        Ok(())
    }

    pub fn insert_custom_lesson(&self, lesson: &LessonRecord) -> Result<LessonRecord, String> {
        self.insert_lesson_internal(lesson)?;
        Ok(lesson.clone())
    }

    pub fn list_profiles(&self) -> Result<Vec<StudentProfile>, String> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, name, grade, school_level, cefr_level, avatar, xp, streak_days, daily_goal_minutes, last_study_date, created_at
                 FROM profiles ORDER BY created_at ASC",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |r| {
                Ok(StudentProfile {
                    id: r.get(0)?,
                    name: r.get(1)?,
                    grade: r.get(2)?,
                    school_level: r.get(3)?,
                    cefr_level: r.get(4)?,
                    avatar: r.get(5)?,
                    xp: r.get(6)?,
                    streak_days: r.get(7)?,
                    daily_goal_minutes: r.get(8)?,
                    last_study_date: r.get(9)?,
                    created_at: r.get(10)?,
                })
            })
            .map_err(|e| e.to_string())?;

        rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
    }

    pub fn get_profile(&self, profile_id: &str) -> Result<StudentProfile, String> {
        self.conn
            .query_row(
                "SELECT id, name, grade, school_level, cefr_level, avatar, xp, streak_days, daily_goal_minutes, last_study_date, created_at
                 FROM profiles WHERE id = ?1",
                params![profile_id],
                |r| {
                    Ok(StudentProfile {
                        id: r.get(0)?,
                        name: r.get(1)?,
                        grade: r.get(2)?,
                        school_level: r.get(3)?,
                        cefr_level: r.get(4)?,
                        avatar: r.get(5)?,
                        xp: r.get(6)?,
                        streak_days: r.get(7)?,
                        daily_goal_minutes: r.get(8)?,
                        last_study_date: r.get(9)?,
                        created_at: r.get(10)?,
                    })
                },
            )
            .map_err(|e| format!("Không tìm thấy hồ sơ học sinh: {}", e))
    }

    pub fn create_profile(&self, input: &CreateProfileInput) -> Result<StudentProfile, String> {
        let id = format!("prof-{}", Uuid::new_v4());
        let now = Utc::now().to_rfc3339();
        let goal = input.daily_goal_minutes.unwrap_or(15).clamp(5, 120);
        let profile = StudentProfile {
            id: id.clone(),
            name: input.name.trim().to_string(),
            grade: input.grade.clamp(1, 12),
            school_level: input.school_level.clone(),
            cefr_level: input.cefr_level.clone(),
            avatar: input.avatar.clone(),
            xp: 0,
            streak_days: 1,
            daily_goal_minutes: goal,
            last_study_date: None,
            created_at: now.clone(),
        };

        self.conn
            .execute(
                "INSERT INTO profiles (id, name, grade, school_level, cefr_level, avatar, xp, streak_days, daily_goal_minutes, last_study_date, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, 0, 1, ?7, NULL, ?8)",
                params![
                    profile.id,
                    profile.name,
                    profile.grade,
                    profile.school_level,
                    profile.cefr_level,
                    profile.avatar,
                    profile.daily_goal_minutes,
                    profile.created_at
                ],
            )
            .map_err(|e| format!("Không thể tạo hồ sơ: {}", e))?;

        // Seed starter SRS vocabulary matching the student's level and exact grade (1-9)
        for vocab in starter_vocab_for_level(&id, &profile.school_level) {
            self.add_vocab_card(&vocab)?;
        }
        if profile.grade <= 9 {
            for vocab in crate::curriculum::grade_vocab_pack(&id, profile.grade) {
                self.add_vocab_card(&vocab)?;
            }
        }

        Ok(profile)
    }

    pub fn seed_grade_vocab_to_profile(
        &self,
        profile_id: &str,
        grade: i32,
    ) -> Result<Vec<VocabCard>, String> {
        let pack = crate::curriculum::grade_vocab_pack(profile_id, grade);
        let mut out = Vec::with_capacity(pack.len());
        for item in pack {
            out.push(self.add_vocab_card(&item)?);
        }
        Ok(out)
    }

    pub fn delete_profile(&self, profile_id: &str) -> Result<(), String> {
        let count: i64 = self
            .conn
            .query_row("SELECT COUNT(*) FROM profiles", [], |r| r.get(0))
            .map_err(|e| e.to_string())?;
        if count <= 1 {
            return Err("Cần giữ lại ít nhất 1 hồ sơ học sinh.".to_string());
        }
        self.conn
            .execute("DELETE FROM profiles WHERE id = ?1", params![profile_id])
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn update_profile_level(
        &self,
        profile_id: &str,
        school_level: &str,
        cefr_level: &str,
    ) -> Result<StudentProfile, String> {
        self.conn
            .execute(
                "UPDATE profiles SET school_level = ?1, cefr_level = ?2 WHERE id = ?3",
                params![school_level, cefr_level, profile_id],
            )
            .map_err(|e| e.to_string())?;
        self.get_profile(profile_id)
    }

    pub fn get_settings(&self) -> Result<AiSettings, String> {
        let raw: Option<String> = self
            .conn
            .query_row(
                "SELECT value FROM settings WHERE key = 'ai_settings'",
                [],
                |r| r.get(0),
            )
            .optional()
            .map_err(|e| e.to_string())?;

        match raw {
            Some(s) => serde_json::from_str(&s).map_err(|e| e.to_string()),
            None => Ok(AiSettings::default()),
        }
    }

    pub fn save_settings(&self, input: &UpdateAiSettingsInput) -> Result<AiSettings, String> {
        let mut current = self.get_settings()?;
        current.provider = input.provider.clone();
        current.gemini_model = input.gemini_model.trim().to_string();
        current.openai_base_url = input.openai_base_url.trim().to_string();
        current.openai_model = input.openai_model.trim().to_string();
        current.ollama_url = input.ollama_url.trim().to_string();
        current.ollama_model = input.ollama_model.trim().to_string();
        current.default_accent = input.default_accent.clone();
        current.default_speed = input.default_speed.clamp(0.6, 1.5);

        if let Some(ref key) = input.gemini_api_key {
            if !key.trim().is_empty() && !key.contains("••••") && key.trim() != "******" {
                current.gemini_api_key = key.trim().to_string();
            }
        }
        if let Some(ref key) = input.openai_api_key {
            if !key.trim().is_empty() && !key.contains("••••") && key.trim() != "******" {
                current.openai_api_key = key.trim().to_string();
            }
        }
        if let Some(ref tp) = input.tts_provider {
            let clean = tp.trim();
            if !clean.is_empty() {
                current.tts_provider = clean.to_string();
            }
        }
        if let Some(ref url) = input.vieneu_base_url {
            if !url.trim().is_empty() {
                current.vieneu_base_url = url.trim().trim_end_matches('/').to_string();
            }
        }
        if let Some(ref key) = input.vieneu_api_key {
            if !key.trim().is_empty() && !key.contains("••••") && key.trim() != "******" {
                current.vieneu_api_key = key.trim().to_string();
            }
        }
        if let Some(ref voice_en) = input.vieneu_voice_en {
            if !voice_en.trim().is_empty() {
                current.vieneu_voice_en = voice_en.trim().to_string();
            }
        }
        if let Some(ref voice_vi) = input.vieneu_voice_vi {
            if !voice_vi.trim().is_empty() {
                current.vieneu_voice_vi = voice_vi.trim().to_string();
            }
        }
        if let Some(ref repo) = input.vieneu_repo_path {
            current.vieneu_repo_path = repo.trim().to_string();
        }
        if let Some(ref tp_en) = input.tts_provider_en {
            let clean = tp_en.trim();
            if !clean.is_empty() {
                current.tts_provider_en = clean.to_string();
            }
        }
        if let Some(ref tp_vi) = input.tts_provider_vi {
            let clean = tp_vi.trim();
            if !clean.is_empty() {
                current.tts_provider_vi = clean.to_string();
            }
        }
        if let Some(ref nv_en) = input.native_voice_en {
            let clean = nv_en.trim();
            if !clean.is_empty() {
                current.native_voice_en = clean.to_string();
            }
        }
        if let Some(auto_start) = input.auto_start_vieneu {
            current.auto_start_vieneu = auto_start;
        }
        if input.clear_parent_pin.unwrap_or(false) {
            current.parent_pin.clear();
        } else if let Some(ref pin) = input.parent_pin {
            if !pin.trim().is_empty() {
                current.parent_pin = hash_parent_pin(pin);
            }
        }

        let json_str = serde_json::to_string(&current).map_err(|e| e.to_string())?;
        self.conn
            .execute(
                "INSERT INTO settings (key, value) VALUES ('ai_settings', ?1)
                 ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                params![json_str],
            )
            .map_err(|e| e.to_string())?;

        Ok(current)
    }

    pub fn verify_parent_pin(&self, pin: &str) -> Result<bool, String> {
        let settings = self.get_settings()?;
        Ok(verify_parent_pin_hash(&settings.parent_pin, pin))
    }

    pub fn list_lessons(
        &self,
        school_level: Option<&str>,
        skill: Option<&str>,
    ) -> Result<Vec<LessonRecord>, String> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, school_level, skill, title, title_vi, cefr, topic, duration_minutes, content_json, is_custom, grade, difficulty_tier, unit_tag, voice_preset
                 FROM lessons
                 WHERE (?1 IS NULL OR school_level = ?1)
                   AND (?2 IS NULL OR skill = ?2)
                 ORDER BY is_custom DESC, COALESCE(grade, 99) ASC, school_level ASC, id ASC",
            )
            .map_err(|e| e.to_string())?;

        let rows = stmt
            .query_map(params![school_level, skill], |r| {
                let raw_json: String = r.get(8)?;
                let content = serde_json::from_str(&raw_json).unwrap_or(serde_json::json!({}));
                let custom_int: i32 = r.get(9)?;
                Ok(LessonRecord {
                    id: r.get(0)?,
                    school_level: r.get(1)?,
                    skill: r.get(2)?,
                    title: r.get(3)?,
                    title_vi: r.get(4)?,
                    cefr: r.get(5)?,
                    topic: r.get(6)?,
                    duration_minutes: r.get(7)?,
                    content,
                    is_custom: custom_int != 0,
                    grade: r.get(10)?,
                    difficulty_tier: r.get::<_, Option<String>>(11)?.unwrap_or_else(|| "basic".to_string()),
                    unit_tag: r.get::<_, Option<String>>(12)?.unwrap_or_default(),
                    voice_preset: r.get(13)?,
                })
            })
            .map_err(|e| e.to_string())?;

        rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
    }

    pub fn list_placement_questions(&self) -> Result<Vec<PlacementQuestion>, String> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, order_index, target_level, skill_tag, prompt_en, prompt_vi, options_json, correct_index, explanation_vi
                 FROM placement_questions ORDER BY order_index ASC",
            )
            .map_err(|e| e.to_string())?;

        let rows = stmt
            .query_map([], |r| {
                let opts_raw: String = r.get(6)?;
                let options: Vec<String> = serde_json::from_str(&opts_raw).unwrap_or_default();
                let idx: i64 = r.get(7)?;
                Ok(PlacementQuestion {
                    id: r.get(0)?,
                    order_index: r.get(1)?,
                    target_level: r.get(2)?,
                    skill_tag: r.get(3)?,
                    prompt_en: r.get(4)?,
                    prompt_vi: r.get(5)?,
                    options,
                    correct_index: idx.max(0) as usize,
                    explanation_vi: r.get(8)?,
                })
            })
            .map_err(|e| e.to_string())?;

        rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
    }

    pub fn list_vocab_cards(&self, profile_id: &str, due_only: bool) -> Result<Vec<VocabCard>, String> {
        let now = Utc::now().to_rfc3339();
        let sql = if due_only {
            "SELECT id, profile_id, word, phonetic, meaning_vi, part_of_speech, example_en, example_vi, school_level, ease_factor, interval_days, repetitions, due_at, last_reviewed_at, grade, difficulty_tier, unit_tag
             FROM vocab_cards WHERE profile_id = ?1 AND due_at <= ?2 ORDER BY due_at ASC"
        } else {
            "SELECT id, profile_id, word, phonetic, meaning_vi, part_of_speech, example_en, example_vi, school_level, ease_factor, interval_days, repetitions, due_at, last_reviewed_at, grade, difficulty_tier, unit_tag
             FROM vocab_cards WHERE profile_id = ?1 ORDER BY due_at ASC"
        };

        let mut stmt = self.conn.prepare(sql).map_err(|e| e.to_string())?;
        let map_row = |r: &rusqlite::Row| -> rusqlite::Result<VocabCard> {
            Ok(VocabCard {
                id: r.get(0)?,
                profile_id: r.get(1)?,
                word: r.get(2)?,
                phonetic: r.get(3)?,
                meaning_vi: r.get(4)?,
                part_of_speech: r.get(5)?,
                example_en: r.get(6)?,
                example_vi: r.get(7)?,
                school_level: r.get(8)?,
                ease_factor: r.get(9)?,
                interval_days: r.get(10)?,
                repetitions: r.get(11)?,
                due_at: r.get(12)?,
                last_reviewed_at: r.get(13)?,
                grade: r.get(14)?,
                difficulty_tier: r.get::<_, Option<String>>(15)?.unwrap_or_else(|| "basic".to_string()),
                unit_tag: r.get::<_, Option<String>>(16)?.unwrap_or_default(),
            })
        };

        let cards = if due_only {
            stmt.query_map(params![profile_id, now], map_row)
                .map_err(|e| e.to_string())?
                .collect::<Result<Vec<_>, _>>()
                .map_err(|e| e.to_string())?
        } else {
            stmt.query_map(params![profile_id], map_row)
                .map_err(|e| e.to_string())?
                .collect::<Result<Vec<_>, _>>()
                .map_err(|e| e.to_string())?
        };
        Ok(cards)
    }

    pub fn add_vocab_card(&self, input: &AddVocabInput) -> Result<VocabCard, String> {
        let word_norm = input.word.trim().to_string();
        if word_norm.is_empty() {
            return Err("Từ vựng không được để trống.".to_string());
        }

        // Check if already exists for this profile
        let existing: Option<String> = self
            .conn
            .query_row(
                "SELECT id FROM vocab_cards WHERE profile_id = ?1 AND LOWER(word) = LOWER(?2)",
                params![input.profile_id, word_norm],
                |r| r.get(0),
            )
            .optional()
            .map_err(|e| e.to_string())?;

        if let Some(id) = existing {
            self.conn
                .execute(
                    "UPDATE vocab_cards SET meaning_vi = ?1, phonetic = ?2, example_en = ?3, example_vi = ?4 WHERE id = ?5",
                    params![input.meaning_vi, input.phonetic, input.example_en, input.example_vi, id],
                )
                .map_err(|e| e.to_string())?;
            return self.get_vocab_card(&id);
        }

        let card = VocabCard {
            id: format!("voc-{}", Uuid::new_v4()),
            profile_id: input.profile_id.clone(),
            word: word_norm,
            phonetic: input.phonetic.clone(),
            meaning_vi: input.meaning_vi.clone(),
            part_of_speech: input.part_of_speech.clone(),
            example_en: input.example_en.clone(),
            example_vi: input.example_vi.clone(),
            school_level: input.school_level.clone(),
            ease_factor: 2.5,
            interval_days: 0,
            repetitions: 0,
            due_at: Utc::now().to_rfc3339(),
            last_reviewed_at: None,
            grade: input.grade,
            difficulty_tier: if input.difficulty_tier.trim().is_empty() {
                "basic".to_string()
            } else {
                input.difficulty_tier.clone()
            },
            unit_tag: input.unit_tag.clone(),
        };

        self.conn
            .execute(
                "INSERT INTO vocab_cards (id, profile_id, word, phonetic, meaning_vi, part_of_speech, example_en, example_vi, school_level, ease_factor, interval_days, repetitions, due_at, last_reviewed_at, grade, difficulty_tier, unit_tag)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, NULL, ?14, ?15, ?16)",
                params![
                    card.id,
                    card.profile_id,
                    card.word,
                    card.phonetic,
                    card.meaning_vi,
                    card.part_of_speech,
                    card.example_en,
                    card.example_vi,
                    card.school_level,
                    card.ease_factor,
                    card.interval_days,
                    card.repetitions,
                    card.due_at,
                    card.grade,
                    card.difficulty_tier,
                    card.unit_tag,
                ],
            )
            .map_err(|e| e.to_string())?;
        Ok(card)
    }

    pub fn get_vocab_card(&self, card_id: &str) -> Result<VocabCard, String> {
        self.conn
            .query_row(
                "SELECT id, profile_id, word, phonetic, meaning_vi, part_of_speech, example_en, example_vi, school_level, ease_factor, interval_days, repetitions, due_at, last_reviewed_at, grade, difficulty_tier, unit_tag
                 FROM vocab_cards WHERE id = ?1",
                params![card_id],
                |r| {
                    Ok(VocabCard {
                        id: r.get(0)?,
                        profile_id: r.get(1)?,
                        word: r.get(2)?,
                        phonetic: r.get(3)?,
                        meaning_vi: r.get(4)?,
                        part_of_speech: r.get(5)?,
                        example_en: r.get(6)?,
                        example_vi: r.get(7)?,
                        school_level: r.get(8)?,
                        ease_factor: r.get(9)?,
                        interval_days: r.get(10)?,
                        repetitions: r.get(11)?,
                        due_at: r.get(12)?,
                        last_reviewed_at: r.get(13)?,
                        grade: r.get(14)?,
                        difficulty_tier: r.get::<_, Option<String>>(15)?.unwrap_or_else(|| "basic".to_string()),
                        unit_tag: r.get::<_, Option<String>>(16)?.unwrap_or_default(),
                    })
                },
            )
            .map_err(|e| format!("Không tìm thấy thẻ từ vựng: {}", e))
    }

    pub fn review_vocab_card(&self, card_id: &str, rating_score: i32) -> Result<VocabCard, String> {
        let card = self.get_vocab_card(card_id)?;
        let rating = ReviewRating::from_score(rating_score);
        let update = compute_next_sm2(
            card.ease_factor,
            card.interval_days,
            card.repetitions,
            rating,
            Utc::now(),
        );

        self.conn
            .execute(
                "UPDATE vocab_cards SET ease_factor = ?1, interval_days = ?2, repetitions = ?3, due_at = ?4, last_reviewed_at = ?5 WHERE id = ?6",
                params![
                    update.ease_factor,
                    update.interval_days,
                    update.repetitions,
                    update.due_at,
                    update.last_reviewed_at,
                    card_id
                ],
            )
            .map_err(|e| e.to_string())?;

        self.get_vocab_card(card_id)
    }

    pub fn delete_vocab_card(&self, card_id: &str) -> Result<(), String> {
        self.conn
            .execute("DELETE FROM vocab_cards WHERE id = ?1", params![card_id])
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn record_activity(&self, input: &RecordActivityInput) -> Result<StudentProfile, String> {
        let now = Utc::now();
        let today = now.format("%Y-%m-%d").to_string();
        let id = format!("act-{}", Uuid::new_v4());

        self.conn
            .execute(
                "INSERT INTO activity_logs (id, profile_id, skill, lesson_id, title, score, xp_earned, duration_seconds, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                params![
                    id,
                    input.profile_id,
                    input.skill,
                    input.lesson_id,
                    input.title,
                    input.score.clamp(0, 100),
                    input.xp_earned.max(0),
                    input.duration_seconds.max(10),
                    now.to_rfc3339()
                ],
            )
            .map_err(|e| e.to_string())?;

        let profile = self.get_profile(&input.profile_id)?;
        let yesterday = (now - chrono::Duration::days(1))
            .format("%Y-%m-%d")
            .to_string();

        let next_streak = match profile.last_study_date.as_deref() {
            Some(d) if d == today => profile.streak_days,
            Some(d) if d == yesterday => profile.streak_days + 1,
            None => 1,
            _ => 1,
        };

        self.conn
            .execute(
                "UPDATE profiles SET xp = xp + ?1, streak_days = ?2, last_study_date = ?3 WHERE id = ?4",
                params![input.xp_earned.max(0), next_streak, today, input.profile_id],
            )
            .map_err(|e| e.to_string())?;

        let has_today_snap: i32 = self
            .conn
            .query_row(
                "SELECT COUNT(*) FROM competency_snapshots WHERE profile_id = ?1 AND substr(created_at, 1, 10) = ?2",
                params![input.profile_id, today],
                |r| r.get(0),
            )
            .unwrap_or(0);
        if has_today_snap == 0 {
            let _ = self.record_competency_snapshot(&input.profile_id);
        }

        self.get_profile(&input.profile_id)
    }

    pub fn get_progress_overview(&self, profile_id: &str) -> Result<ProgressOverview, String> {
        let profile = self.get_profile(profile_id)?;
        let skills = ["listening", "speaking", "reading", "writing", "roleplay"];
        let mut skill_stats = Vec::with_capacity(skills.len());

        for sk in skills {
            let (cnt, avg): (i32, Option<f64>) = self
                .conn
                .query_row(
                    "SELECT COUNT(*), AVG(score) FROM activity_logs WHERE profile_id = ?1 AND skill = ?2",
                    params![profile_id, sk],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .map_err(|e| e.to_string())?;
            skill_stats.push(SkillStat {
                skill: sk.to_string(),
                completed_count: cnt,
                average_score: avg.unwrap_or(0.0).round(),
            });
        }

        let now = Utc::now().to_rfc3339();
        let total_vocab: i32 = self
            .conn
            .query_row(
                "SELECT COUNT(*) FROM vocab_cards WHERE profile_id = ?1",
                params![profile_id],
                |r| r.get(0),
            )
            .map_err(|e| e.to_string())?;
        let mastered_vocab: i32 = self
            .conn
            .query_row(
                "SELECT COUNT(*) FROM vocab_cards WHERE profile_id = ?1 AND repetitions >= 2",
                params![profile_id],
                |r| r.get(0),
            )
            .map_err(|e| e.to_string())?;
        let due_vocab: i32 = self
            .conn
            .query_row(
                "SELECT COUNT(*) FROM vocab_cards WHERE profile_id = ?1 AND due_at <= ?2",
                params![profile_id, now],
                |r| r.get(0),
            )
            .map_err(|e| e.to_string())?;
        let total_secs: i64 = self
            .conn
            .query_row(
                "SELECT COALESCE(SUM(duration_seconds), 0) FROM activity_logs WHERE profile_id = ?1",
                params![profile_id],
                |r| r.get(0),
            )
            .map_err(|e| e.to_string())?;

        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, profile_id, skill, lesson_id, title, score, xp_earned, duration_seconds, created_at
                 FROM activity_logs WHERE profile_id = ?1 ORDER BY created_at DESC LIMIT 12",
            )
            .map_err(|e| e.to_string())?;
        let recent_logs = stmt
            .query_map(params![profile_id], |r| {
                Ok(ActivityLog {
                    id: r.get(0)?,
                    profile_id: r.get(1)?,
                    skill: r.get(2)?,
                    lesson_id: r.get(3)?,
                    title: r.get(4)?,
                    score: r.get(5)?,
                    xp_earned: r.get(6)?,
                    duration_seconds: r.get(7)?,
                    created_at: r.get(8)?,
                })
            })
            .map_err(|e| e.to_string())?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;

        let mut badges = Vec::new();
        if profile.xp >= 50 {
            badges.push("🌟 Người khởi hành chăm chỉ (50+ XP)".to_string());
        }
        if profile.xp >= 200 {
            badges.push("🏆 Chiến binh Tiếng Anh (200+ XP)".to_string());
        }
        if mastered_vocab >= 5 {
            badges.push("📚 Bậc thầy Từ vựng SRS".to_string());
        }
        if profile.streak_days >= 3 {
            badges.push("🔥 Chuỗi học tập 3+ ngày".to_string());
        }
        if badges.is_empty() {
            badges.push("🌱 Tân binh sẵn sàng bứt phá".to_string());
        }

        let cutoff_date = (Utc::now() - chrono::Duration::days(13))
            .format("%Y-%m-%d")
            .to_string();
        let mut day_stmt = self
            .conn
            .prepare(
                "SELECT substr(created_at, 1, 10) AS day,
                        COALESCE(SUM(duration_seconds), 0) AS total_secs,
                        COALESCE(SUM(xp_earned), 0) AS total_xp,
                        COUNT(*) AS cnt
                 FROM activity_logs
                 WHERE profile_id = ?1 AND substr(created_at, 1, 10) >= ?2
                 GROUP BY day
                 ORDER BY day ASC",
            )
            .map_err(|e| e.to_string())?;
        let day_rows = day_stmt
            .query_map(params![profile_id, cutoff_date], |r| {
                let date: String = r.get(0)?;
                let secs: i64 = r.get(1)?;
                let xp: i32 = r.get(2)?;
                let count: i32 = r.get(3)?;
                Ok((date, secs, xp, count))
            })
            .map_err(|e| e.to_string())?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;

        let mut daily_activity = Vec::with_capacity(14);
        for offset in (0..14).rev() {
            let day_str = (Utc::now() - chrono::Duration::days(offset))
                .format("%Y-%m-%d")
                .to_string();
            if let Some((_, secs, xp, cnt)) = day_rows.iter().find(|r| r.0 == day_str) {
                daily_activity.push(DailyActivityPoint {
                    date: day_str,
                    minutes: (*secs / 60).max(if *cnt > 0 { 1 } else { 0 }) as i32,
                    xp: *xp,
                    count: *cnt,
                });
            } else {
                daily_activity.push(DailyActivityPoint {
                    date: day_str,
                    minutes: 0,
                    xp: 0,
                    count: 0,
                });
            }
        }

        Ok(ProgressOverview {
            profile,
            skill_stats,
            total_vocab,
            mastered_vocab,
            due_vocab,
            total_minutes: (total_secs / 60) as i32,
            recent_logs,
            badges,
            daily_activity,
        })
    }

    pub fn list_chat_messages(
        &self,
        profile_id: &str,
        scenario_id: &str,
    ) -> Result<Vec<ChatMessageRecord>, String> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, profile_id, scenario_id, role, content_en, content_vi, hints_json, feedback_vi, corrected_en, native_upgrade_en, pronunciation_note_vi, completed_goals_json, created_at
                 FROM chat_messages WHERE profile_id = ?1 AND scenario_id = ?2 ORDER BY created_at ASC",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![profile_id, scenario_id], |r| {
                let hints_raw: String = r.get(6)?;
                let hints = parse_hints_json(&hints_raw);
                let goals_raw: String = r.get(11)?;
                let completed_goals: Vec<usize> = serde_json::from_str(&goals_raw).unwrap_or_default();
                Ok(ChatMessageRecord {
                    id: r.get(0)?,
                    profile_id: r.get(1)?,
                    scenario_id: r.get(2)?,
                    role: r.get(3)?,
                    content_en: r.get(4)?,
                    content_vi: r.get(5)?,
                    hints,
                    feedback_vi: r.get(7)?,
                    corrected_en: r.get(8)?,
                    native_upgrade_en: r.get(9)?,
                    pronunciation_note_vi: r.get(10)?,
                    completed_goals,
                    created_at: r.get(12)?,
                })
            })
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
    }

    #[allow(clippy::too_many_arguments)]
    pub fn append_chat_message(
        &self,
        profile_id: &str,
        scenario_id: &str,
        role: &str,
        content_en: &str,
        content_vi: Option<&str>,
        hints: &[RoleplayHint],
        feedback_vi: Option<&str>,
        corrected_en: Option<&str>,
        native_upgrade_en: Option<&str>,
        pronunciation_note_vi: Option<&str>,
        completed_goals: &[usize],
    ) -> Result<ChatMessageRecord, String> {
        let id = format!("msg-{}", Uuid::new_v4());
        let now = Utc::now().to_rfc3339();
        let hints_json = serde_json::to_string(hints).map_err(|e| e.to_string())?;
        let goals_json = serde_json::to_string(completed_goals).map_err(|e| e.to_string())?;
        self.conn
            .execute(
                "INSERT INTO chat_messages (id, profile_id, scenario_id, role, content_en, content_vi, hints_json, feedback_vi, corrected_en, native_upgrade_en, pronunciation_note_vi, completed_goals_json, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
                params![
                    id,
                    profile_id,
                    scenario_id,
                    role,
                    content_en,
                    content_vi,
                    hints_json,
                    feedback_vi,
                    corrected_en,
                    native_upgrade_en,
                    pronunciation_note_vi,
                    goals_json,
                    now
                ],
            )
            .map_err(|e| e.to_string())?;

        Ok(ChatMessageRecord {
            id,
            profile_id: profile_id.to_string(),
            scenario_id: scenario_id.to_string(),
            role: role.to_string(),
            content_en: content_en.to_string(),
            content_vi: content_vi.map(|s| s.to_string()),
            hints: hints.to_vec(),
            feedback_vi: feedback_vi.map(|s| s.to_string()),
            corrected_en: corrected_en.map(|s| s.to_string()),
            native_upgrade_en: native_upgrade_en.map(|s| s.to_string()),
            pronunciation_note_vi: pronunciation_note_vi.map(|s| s.to_string()),
            completed_goals: completed_goals.to_vec(),
            created_at: now,
        })
    }

    pub fn clear_chat_history(&self, profile_id: &str, scenario_id: &str) -> Result<(), String> {
        self.conn
            .execute(
                "DELETE FROM chat_messages WHERE profile_id = ?1 AND scenario_id = ?2",
                params![profile_id, scenario_id],
            )
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn save_writing_submission(
        &self,
        profile_id: &str,
        lesson_id: &str,
        prompt_title: &str,
        submitted_text: &str,
        feedback: &WritingFeedback,
    ) -> Result<WritingSubmissionRecord, String> {
        let id = format!("wrt-{}", Uuid::new_v4());
        let now = Utc::now().to_rfc3339();
        let fb_json = serde_json::to_string(feedback).map_err(|e| e.to_string())?;
        self.conn
            .execute(
                "INSERT INTO writing_submissions (id, profile_id, lesson_id, prompt_title, submitted_text, feedback_json, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![id, profile_id, lesson_id, prompt_title, submitted_text, fb_json, now],
            )
            .map_err(|e| e.to_string())?;

        Ok(WritingSubmissionRecord {
            id,
            profile_id: profile_id.to_string(),
            lesson_id: lesson_id.to_string(),
            prompt_title: prompt_title.to_string(),
            submitted_text: submitted_text.to_string(),
            feedback: feedback.clone(),
            created_at: now,
        })
    }

    pub fn list_writing_submissions(
        &self,
        profile_id: &str,
    ) -> Result<Vec<WritingSubmissionRecord>, String> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, profile_id, lesson_id, prompt_title, submitted_text, feedback_json, created_at
                 FROM writing_submissions WHERE profile_id = ?1 ORDER BY created_at DESC LIMIT 10",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![profile_id], |r| {
                let fb_raw: String = r.get(5)?;
                let feedback: WritingFeedback = serde_json::from_str(&fb_raw)
                    .map_err(|e| rusqlite::Error::FromSqlConversionFailure(5, rusqlite::types::Type::Text, Box::new(e)))?;
                Ok(WritingSubmissionRecord {
                    id: r.get(0)?,
                    profile_id: r.get(1)?,
                    lesson_id: r.get(2)?,
                    prompt_title: r.get(3)?,
                    submitted_text: r.get(4)?,
                    feedback,
                    created_at: r.get(6)?,
                })
            })
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
    }

    pub fn list_lesson_progress(&self, profile_id: &str) -> Result<Vec<LessonProgressItem>, String> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT lesson_id, COUNT(*), MAX(score), MAX(created_at)
                 FROM activity_logs
                 WHERE profile_id = ?1 AND lesson_id IS NOT NULL AND TRIM(lesson_id) != ''
                 GROUP BY lesson_id",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![profile_id], |r| {
                Ok(LessonProgressItem {
                    lesson_id: r.get(0)?,
                    attempts: r.get(1)?,
                    best_score: r.get(2)?,
                    last_completed_at: r.get(3)?,
                })
            })
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
    }

    pub fn export_profile_bundle(&self, profile_id: &str) -> Result<ProfileExportBundle, String> {
        let profile = self.get_profile(profile_id)?;
        let vocab_cards = self.list_vocab_cards(profile_id, false)?;

        let mut act_stmt = self
            .conn
            .prepare(
                "SELECT id, profile_id, skill, lesson_id, title, score, xp_earned, duration_seconds, created_at
                 FROM activity_logs WHERE profile_id = ?1 ORDER BY created_at DESC",
            )
            .map_err(|e| e.to_string())?;
        let activity_logs = act_stmt
            .query_map(params![profile_id], |r| {
                Ok(ActivityLog {
                    id: r.get(0)?,
                    profile_id: r.get(1)?,
                    skill: r.get(2)?,
                    lesson_id: r.get(3)?,
                    title: r.get(4)?,
                    score: r.get(5)?,
                    xp_earned: r.get(6)?,
                    duration_seconds: r.get(7)?,
                    created_at: r.get(8)?,
                })
            })
            .map_err(|e| e.to_string())?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;

        let mut wrt_stmt = self
            .conn
            .prepare(
                "SELECT id, profile_id, lesson_id, prompt_title, submitted_text, feedback_json, created_at
                 FROM writing_submissions WHERE profile_id = ?1 ORDER BY created_at DESC",
            )
            .map_err(|e| e.to_string())?;
        let writing_submissions = wrt_stmt
            .query_map(params![profile_id], |r| {
                let fb_raw: String = r.get(5)?;
                let feedback: WritingFeedback = serde_json::from_str(&fb_raw).map_err(|e| {
                    rusqlite::Error::FromSqlConversionFailure(
                        5,
                        rusqlite::types::Type::Text,
                        Box::new(e),
                    )
                })?;
                Ok(WritingSubmissionRecord {
                    id: r.get(0)?,
                    profile_id: r.get(1)?,
                    lesson_id: r.get(2)?,
                    prompt_title: r.get(3)?,
                    submitted_text: r.get(4)?,
                    feedback,
                    created_at: r.get(6)?,
                })
            })
            .map_err(|e| e.to_string())?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;

        let assessment_attempts = self.list_assessment_attempts(profile_id)?;
        let mistake_notes = self.list_mistake_notes(profile_id, true)?;
        let competency_snapshots = self.list_competency_snapshots(profile_id)?;
        let grammar_attempts = self.list_grammar_attempts(profile_id)?;

        Ok(ProfileExportBundle {
            version: "1.7.0".to_string(),
            exported_at: Utc::now().to_rfc3339(),
            profile,
            vocab_cards,
            activity_logs,
            writing_submissions,
            assessment_attempts,
            mistake_notes,
            competency_snapshots,
            grammar_attempts,
        })
    }

    pub fn import_profile_bundle(&self, bundle: &ProfileExportBundle) -> Result<StudentProfile, String> {
        let p = &bundle.profile;
        if p.name.trim().is_empty() {
            return Err("File sao lưu không hợp lệ: thiếu tên hồ sơ.".to_string());
        }
        let target_id = if p.id.trim().is_empty() {
            format!("prof-{}", Uuid::new_v4())
        } else {
            p.id.trim().to_string()
        };

        self.conn
            .execute(
                "INSERT INTO profiles (id, name, grade, school_level, cefr_level, avatar, xp, streak_days, daily_goal_minutes, last_study_date, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
                 ON CONFLICT(id) DO UPDATE SET
                   name = excluded.name,
                   grade = excluded.grade,
                   school_level = excluded.school_level,
                   cefr_level = excluded.cefr_level,
                   avatar = excluded.avatar,
                   xp = MAX(profiles.xp, excluded.xp),
                   streak_days = MAX(profiles.streak_days, excluded.streak_days),
                   daily_goal_minutes = excluded.daily_goal_minutes,
                   last_study_date = COALESCE(excluded.last_study_date, profiles.last_study_date)",
                params![
                    target_id,
                    p.name.trim(),
                    p.grade.clamp(1, 12),
                    p.school_level,
                    p.cefr_level,
                    p.avatar,
                    p.xp.max(0),
                    p.streak_days.max(1),
                    p.daily_goal_minutes.clamp(5, 180),
                    p.last_study_date,
                    if p.created_at.trim().is_empty() {
                        Utc::now().to_rfc3339()
                    } else {
                        p.created_at.clone()
                    }
                ],
            )
            .map_err(|e| format!("Không thể nhập hồ sơ: {}", e))?;

        for card in &bundle.vocab_cards {
            let word_norm = card.word.trim().to_string();
            if word_norm.is_empty() {
                continue;
            }
            let existing: Option<(String, i32)> = self
                .conn
                .query_row(
                    "SELECT id, repetitions FROM vocab_cards WHERE profile_id = ?1 AND LOWER(word) = LOWER(?2)",
                    params![target_id, word_norm],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .optional()
                .map_err(|e| e.to_string())?;

            if let Some((eid, reps)) = existing {
                if card.repetitions > reps {
                    self.conn
                        .execute(
                            "UPDATE vocab_cards SET ease_factor = ?1, interval_days = ?2, repetitions = ?3, due_at = ?4, last_reviewed_at = ?5 WHERE id = ?6",
                            params![
                                card.ease_factor,
                                card.interval_days,
                                card.repetitions,
                                card.due_at,
                                card.last_reviewed_at,
                                eid
                            ],
                        )
                        .map_err(|e| e.to_string())?;
                }
            } else {
                let cid = if card.id.trim().is_empty() {
                    format!("voc-{}", Uuid::new_v4())
                } else {
                    card.id.clone()
                };
                self.conn
                    .execute(
                        "INSERT OR IGNORE INTO vocab_cards (id, profile_id, word, phonetic, meaning_vi, part_of_speech, example_en, example_vi, school_level, ease_factor, interval_days, repetitions, due_at, last_reviewed_at)
                         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
                        params![
                            cid,
                            target_id,
                            word_norm,
                            card.phonetic,
                            card.meaning_vi,
                            card.part_of_speech,
                            card.example_en,
                            card.example_vi,
                            card.school_level,
                            card.ease_factor,
                            card.interval_days,
                            card.repetitions,
                            card.due_at,
                            card.last_reviewed_at
                        ],
                    )
                    .map_err(|e| e.to_string())?;
            }
        }

        for log in &bundle.activity_logs {
            self.conn
                .execute(
                    "INSERT OR IGNORE INTO activity_logs (id, profile_id, skill, lesson_id, title, score, xp_earned, duration_seconds, created_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                    params![
                        log.id,
                        target_id,
                        log.skill,
                        log.lesson_id,
                        log.title,
                        log.score,
                        log.xp_earned,
                        log.duration_seconds,
                        log.created_at
                    ],
                )
                .map_err(|e| e.to_string())?;
        }

        for sub in &bundle.writing_submissions {
            let fb_json = serde_json::to_string(&sub.feedback).map_err(|e| e.to_string())?;
            self.conn
                .execute(
                    "INSERT OR IGNORE INTO writing_submissions (id, profile_id, lesson_id, prompt_title, submitted_text, feedback_json, created_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                    params![
                        sub.id,
                        target_id,
                        sub.lesson_id,
                        sub.prompt_title,
                        sub.submitted_text,
                        fb_json,
                        sub.created_at
                    ],
                )
                .map_err(|e| e.to_string())?;
        }

        for att in &bundle.assessment_attempts {
            let sb_json = serde_json::to_string(&att.skill_breakdown).map_err(|e| e.to_string())?;
            let ws_json = serde_json::to_string(&att.weak_skills).map_err(|e| e.to_string())?;
            self.conn
                .execute(
                    "INSERT OR IGNORE INTO assessment_attempts (id, profile_id, assessment_id, title, school_level, total_questions, correct_count, score, skill_breakdown_json, weak_skills_json, summary_vi, created_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
                    params![
                        att.id,
                        target_id,
                        att.assessment_id,
                        att.title,
                        att.school_level,
                        att.total_questions,
                        att.correct_count,
                        att.score,
                        sb_json,
                        ws_json,
                        att.summary_vi,
                        att.created_at
                    ],
                )
                .map_err(|e| e.to_string())?;
        }

        for m in &bundle.mistake_notes {
            self.conn
                .execute(
                    "INSERT OR IGNORE INTO mistake_notes (id, profile_id, source_skill, item_text, correction_text, note_vi, resolved, created_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                    params![
                        m.id,
                        target_id,
                        m.source_skill,
                        m.item_text,
                        m.correction_text,
                        m.note_vi,
                        if m.resolved { 1 } else { 0 },
                        m.created_at
                    ],
                )
                .map_err(|e| e.to_string())?;
        }

        for snap in &bundle.competency_snapshots {
            self.conn
                .execute(
                    "INSERT OR IGNORE INTO competency_snapshots (id, profile_id, overall_score, listening_score, speaking_score, reading_score, writing_score, roleplay_score, vocab_score, created_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                    params![
                        snap.id,
                        target_id,
                        snap.overall_score,
                        snap.listening_score,
                        snap.speaking_score,
                        snap.reading_score,
                        snap.writing_score,
                        snap.roleplay_score,
                        snap.vocab_score,
                        snap.created_at
                    ],
                )
                .map_err(|e| e.to_string())?;
        }

        for ga in &bundle.grammar_attempts {
            let wp_json = serde_json::to_string(&ga.wrong_points).unwrap_or_else(|_| "[]".to_string());
            self.conn
                .execute(
                    "INSERT OR IGNORE INTO grammar_attempts (id, profile_id, topic_id, grade, title, is_exam, total_questions, correct_count, score, wrong_points_json, created_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
                    params![
                        ga.id,
                        target_id,
                        ga.topic_id,
                        ga.grade,
                        ga.title,
                        if ga.is_exam { 1 } else { 0 },
                        ga.total_questions,
                        ga.correct_count,
                        ga.score,
                        wp_json,
                        ga.created_at
                    ],
                )
                .map_err(|e| e.to_string())?;
        }

        self.get_profile(&target_id)
    }

    pub fn add_mistake_note(
        &self,
        input: &AddMistakeNoteInput,
    ) -> Result<MistakeNoteRecord, String> {
        let item_trimmed = input.item_text.trim().to_string();
        if item_trimmed.is_empty() {
            return Err("Nội dung cần lưu không được để trống.".to_string());
        }
        let existing: Option<MistakeNoteRecord> = self
            .conn
            .query_row(
                "SELECT id, profile_id, source_skill, item_text, correction_text, note_vi, resolved, created_at
                 FROM mistake_notes
                 WHERE profile_id = ?1 AND LOWER(item_text) = LOWER(?2) AND resolved = 0
                 LIMIT 1",
                params![input.profile_id, item_trimmed],
                |r| {
                    let res_int: i32 = r.get(6)?;
                    Ok(MistakeNoteRecord {
                        id: r.get(0)?,
                        profile_id: r.get(1)?,
                        source_skill: r.get(2)?,
                        item_text: r.get(3)?,
                        correction_text: r.get(4)?,
                        note_vi: r.get(5)?,
                        resolved: res_int != 0,
                        created_at: r.get(7)?,
                    })
                },
            )
            .optional()
            .map_err(|e| e.to_string())?;

        if let Some(found) = existing {
            return Ok(found);
        }

        let id = format!("mst-{}", Uuid::new_v4());
        let now = Utc::now().to_rfc3339();
        self.conn
            .execute(
                "INSERT INTO mistake_notes (id, profile_id, source_skill, item_text, correction_text, note_vi, resolved, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, 0, ?7)",
                params![
                    id,
                    input.profile_id,
                    input.source_skill,
                    item_trimmed,
                    input.correction_text.trim(),
                    input.note_vi.trim(),
                    now
                ],
            )
            .map_err(|e| e.to_string())?;

        Ok(MistakeNoteRecord {
            id,
            profile_id: input.profile_id.clone(),
            source_skill: input.source_skill.clone(),
            item_text: item_trimmed,
            correction_text: input.correction_text.trim().to_string(),
            note_vi: input.note_vi.trim().to_string(),
            resolved: false,
            created_at: now,
        })
    }

    pub fn list_mistake_notes(
        &self,
        profile_id: &str,
        include_resolved: bool,
    ) -> Result<Vec<MistakeNoteRecord>, String> {
        let sql = if include_resolved {
            "SELECT id, profile_id, source_skill, item_text, correction_text, note_vi, resolved, created_at
             FROM mistake_notes WHERE profile_id = ?1 ORDER BY resolved ASC, created_at DESC LIMIT 40"
        } else {
            "SELECT id, profile_id, source_skill, item_text, correction_text, note_vi, resolved, created_at
             FROM mistake_notes WHERE profile_id = ?1 AND resolved = 0 ORDER BY created_at DESC LIMIT 20"
        };
        let mut stmt = self.conn.prepare(sql).map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![profile_id], |r| {
                let res_int: i32 = r.get(6)?;
                Ok(MistakeNoteRecord {
                    id: r.get(0)?,
                    profile_id: r.get(1)?,
                    source_skill: r.get(2)?,
                    item_text: r.get(3)?,
                    correction_text: r.get(4)?,
                    note_vi: r.get(5)?,
                    resolved: res_int != 0,
                    created_at: r.get(7)?,
                })
            })
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
    }

    pub fn resolve_mistake_note(&self, note_id: &str) -> Result<(), String> {
        self.conn
            .execute(
                "UPDATE mistake_notes SET resolved = 1 WHERE id = ?1",
                params![note_id],
            )
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn record_competency_snapshot(&self, profile_id: &str) -> Result<CompetencySnapshot, String> {
        let overview = self.get_progress_overview(profile_id)?;
        let score_of = |sk: &str| -> i32 {
            overview
                .skill_stats
                .iter()
                .find(|s| s.skill == sk)
                .map(|s| s.average_score.round() as i32)
                .unwrap_or(0)
        };
        let listening_score = score_of("listening");
        let speaking_score = score_of("speaking");
        let reading_score = score_of("reading");
        let writing_score = score_of("writing");
        let roleplay_score = score_of("roleplay");
        let vocab_score = if overview.total_vocab > 0 {
            ((overview.mastered_vocab as f64 / overview.total_vocab as f64) * 100.0)
                .round()
                .clamp(20.0, 100.0) as i32
        } else {
            0
        };
        let vals = [
            listening_score,
            speaking_score,
            reading_score,
            writing_score,
            roleplay_score,
            vocab_score,
        ];
        let nonzero: Vec<i32> = vals.into_iter().filter(|&v| v > 0).collect();
        let overall_score = if nonzero.is_empty() {
            0
        } else {
            (nonzero.iter().sum::<i32>() as f64 / nonzero.len() as f64).round() as i32
        };

        let id = format!("snp-{}", Uuid::new_v4());
        let now = Utc::now().to_rfc3339();
        self.conn
            .execute(
                "INSERT INTO competency_snapshots (id, profile_id, overall_score, listening_score, speaking_score, reading_score, writing_score, roleplay_score, vocab_score, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                params![
                    id,
                    profile_id,
                    overall_score,
                    listening_score,
                    speaking_score,
                    reading_score,
                    writing_score,
                    roleplay_score,
                    vocab_score,
                    now
                ],
            )
            .map_err(|e| e.to_string())?;

        Ok(CompetencySnapshot {
            id,
            profile_id: profile_id.to_string(),
            overall_score,
            listening_score,
            speaking_score,
            reading_score,
            writing_score,
            roleplay_score,
            vocab_score,
            created_at: now,
        })
    }

    pub fn list_competency_snapshots(
        &self,
        profile_id: &str,
    ) -> Result<Vec<CompetencySnapshot>, String> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, profile_id, overall_score, listening_score, speaking_score, reading_score, writing_score, roleplay_score, vocab_score, created_at
                 FROM competency_snapshots
                 WHERE profile_id = ?1
                 ORDER BY created_at DESC LIMIT 12",
            )
            .map_err(|e| e.to_string())?;
        let mut items = stmt
            .query_map(params![profile_id], |r| {
                Ok(CompetencySnapshot {
                    id: r.get(0)?,
                    profile_id: r.get(1)?,
                    overall_score: r.get(2)?,
                    listening_score: r.get(3)?,
                    speaking_score: r.get(4)?,
                    reading_score: r.get(5)?,
                    writing_score: r.get(6)?,
                    roleplay_score: r.get(7)?,
                    vocab_score: r.get(8)?,
                    created_at: r.get(9)?,
                })
            })
            .map_err(|e| e.to_string())?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;
        items.reverse();
        Ok(items)
    }

    pub fn get_mascot_config(&self, profile_id: &str) -> Result<MascotProfileConfig, String> {
        let row: Option<(String, String, String)> = self
            .conn
            .query_row(
                "SELECT equipped_accessory, unlocked_json, theme_accent FROM mascot_cosmetics WHERE profile_id = ?1",
                params![profile_id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .optional()
            .map_err(|e| e.to_string())?;

        if let Some((equipped, unlocked_raw, theme_accent)) = row {
            let unlocked: Vec<String> = serde_json::from_str(&unlocked_raw).unwrap_or_else(|_| vec!["none".into()]);
            Ok(MascotProfileConfig {
                profile_id: profile_id.to_string(),
                equipped_accessory: equipped,
                unlocked_accessories: unlocked,
                theme_accent,
            })
        } else {
            Ok(MascotProfileConfig {
                profile_id: profile_id.to_string(),
                equipped_accessory: "none".to_string(),
                unlocked_accessories: vec!["none".to_string()],
                theme_accent: "default".to_string(),
            })
        }
    }

    pub fn save_mascot_config(
        &self,
        cfg: &MascotProfileConfig,
    ) -> Result<MascotProfileConfig, String> {
        let unlocked_json =
            serde_json::to_string(&cfg.unlocked_accessories).map_err(|e| e.to_string())?;
        self.conn
            .execute(
                "INSERT INTO mascot_cosmetics (profile_id, equipped_accessory, unlocked_json, theme_accent)
                 VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT(profile_id) DO UPDATE SET
                   equipped_accessory = excluded.equipped_accessory,
                   unlocked_json = excluded.unlocked_json,
                   theme_accent = excluded.theme_accent",
                params![
                    cfg.profile_id,
                    cfg.equipped_accessory,
                    unlocked_json,
                    cfg.theme_accent
                ],
            )
            .map_err(|e| e.to_string())?;
        self.get_mascot_config(&cfg.profile_id)
    }

    pub fn submit_assessment(
        &self,
        input: &SubmitAssessmentInput,
    ) -> Result<AssessmentAttemptRecord, String> {
        let id = format!("ast-{}", Uuid::new_v4());
        let now = Utc::now().to_rfc3339();
        let sb_json = serde_json::to_string(&input.skill_breakdown).map_err(|e| e.to_string())?;
        let ws_json = serde_json::to_string(&input.weak_skills).map_err(|e| e.to_string())?;

        self.conn
            .execute(
                "INSERT INTO assessment_attempts (id, profile_id, assessment_id, title, school_level, total_questions, correct_count, score, skill_breakdown_json, weak_skills_json, summary_vi, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
                params![
                    id,
                    input.profile_id,
                    input.assessment_id,
                    input.title,
                    input.school_level,
                    input.total_questions,
                    input.correct_count,
                    input.score,
                    sb_json,
                    ws_json,
                    input.summary_vi,
                    now
                ],
            )
            .map_err(|e| e.to_string())?;

        let xp = (20 + input.correct_count * 6).clamp(20, 90);
        let _ = self.record_activity(&RecordActivityInput {
            profile_id: input.profile_id.clone(),
            skill: "reading".to_string(),
            lesson_id: Some(input.assessment_id.clone()),
            title: format!("Đánh giá năng lực: {}", input.title),
            score: input.score,
            xp_earned: xp,
            duration_seconds: input.duration_seconds.unwrap_or(300),
        });
        let _ = self.record_competency_snapshot(&input.profile_id);

        Ok(AssessmentAttemptRecord {
            id,
            profile_id: input.profile_id.clone(),
            assessment_id: input.assessment_id.clone(),
            title: input.title.clone(),
            school_level: input.school_level.clone(),
            total_questions: input.total_questions,
            correct_count: input.correct_count,
            score: input.score,
            skill_breakdown: input.skill_breakdown.clone(),
            weak_skills: input.weak_skills.clone(),
            summary_vi: input.summary_vi.clone(),
            created_at: now,
        })
    }

    pub fn list_assessment_attempts(
        &self,
        profile_id: &str,
    ) -> Result<Vec<AssessmentAttemptRecord>, String> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, profile_id, assessment_id, title, school_level, total_questions, correct_count, score, skill_breakdown_json, weak_skills_json, summary_vi, created_at
                 FROM assessment_attempts WHERE profile_id = ?1 ORDER BY created_at DESC LIMIT 20",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![profile_id], |r| {
                let sb_raw: String = r.get(8)?;
                let ws_raw: String = r.get(9)?;
                let skill_breakdown: Vec<SkillStat> =
                    serde_json::from_str(&sb_raw).unwrap_or_default();
                let weak_skills: Vec<String> = serde_json::from_str(&ws_raw).unwrap_or_default();
                Ok(AssessmentAttemptRecord {
                    id: r.get(0)?,
                    profile_id: r.get(1)?,
                    assessment_id: r.get(2)?,
                    title: r.get(3)?,
                    school_level: r.get(4)?,
                    total_questions: r.get(5)?,
                    correct_count: r.get(6)?,
                    score: r.get(7)?,
                    skill_breakdown,
                    weak_skills,
                    summary_vi: r.get(10)?,
                    created_at: r.get(11)?,
                })
            })
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
    }

    pub fn get_competency_report(&self, profile_id: &str) -> Result<CompetencyReport, String> {
        let overview = self.get_progress_overview(profile_id)?;
        let profile = overview.profile.clone();
        let progress = self.list_lesson_progress(profile_id)?;
        let recent_assessments = self.list_assessment_attempts(profile_id)?;
        let level_lessons = self.list_lessons(Some(&profile.school_level), None)?;

        let completed_ids: std::collections::HashSet<String> =
            progress.iter().map(|p| p.lesson_id.clone()).collect();

        let skill_labels = [
            ("listening", "Nghe hiểu"),
            ("speaking", "Nói & Phát âm"),
            ("reading", "Đọc hiểu"),
            ("writing", "Viết"),
            ("roleplay", "Giao tiếp AI"),
        ];

        let mut radar_axes: Vec<SkillDiagnosticItem> = Vec::new();
        for (sk, label) in skill_labels {
            let stat = overview
                .skill_stats
                .iter()
                .find(|s| s.skill == sk)
                .cloned()
                .unwrap_or(SkillStat {
                    skill: sk.to_string(),
                    completed_count: 0,
                    average_score: 0.0,
                });

            let score = stat.average_score.round() as i32;
            let status = if stat.completed_count == 0 || score < 68 {
                "needs_focus"
            } else if score >= 85 {
                "strong"
            } else {
                "steady"
            };

            let rec_lesson = level_lessons
                .iter()
                .find(|l| l.skill == sk && !completed_ids.contains(&l.id))
                .or_else(|| level_lessons.iter().find(|l| l.skill == sk));

            let weakness_note_vi = if stat.completed_count == 0 {
                format!("Chưa có bài luyện {} gần đây — nên bắt đầu 1 bài ngắn.", label)
            } else if score < 68 {
                format!(
                    "Điểm trung bình {} là {}/100 — cần luyện chậm và củng cố nền tảng.",
                    label, score
                )
            } else if score < 85 {
                format!(
                    "Khá vững ({}/100) — tăng tốc độ & độ chính xác để đạt xuất sắc.",
                    score
                )
            } else {
                format!("Rất tốt ({}/100) — duy trì phong độ với bài nâng cao.", score)
            };

            radar_axes.push(SkillDiagnosticItem {
                skill: sk.to_string(),
                label_vi: label.to_string(),
                score,
                completed_count: stat.completed_count,
                status: status.to_string(),
                weakness_note_vi,
                recommended_lesson_id: rec_lesson.map(|l| l.id.clone()),
                recommended_lesson_title: rec_lesson.map(|l| l.title_vi.clone()),
            });
        }

        let vocab_score = if overview.total_vocab > 0 {
            ((overview.mastered_vocab as f64 / overview.total_vocab as f64) * 100.0)
                .round()
                .clamp(20.0, 100.0) as i32
        } else {
            0
        };
        let vocab_status = if overview.due_vocab >= 5 || vocab_score < 50 {
            "needs_focus"
        } else if vocab_score >= 80 {
            "strong"
        } else {
            "steady"
        };
        radar_axes.push(SkillDiagnosticItem {
            skill: "vocab".to_string(),
            label_vi: "Từ vựng SRS".to_string(),
            score: vocab_score,
            completed_count: overview.mastered_vocab,
            status: vocab_status.to_string(),
            weakness_note_vi: if overview.due_vocab > 0 {
                format!(
                    "Hiện có {} thẻ đến hạn ôn hôm nay ({}/{} từ đã nhớ bền).",
                    overview.due_vocab, overview.mastered_vocab, overview.total_vocab
                )
            } else {
                format!(
                    "Đã thuộc {}/{} thẻ từ vựng SRS rất đều đặn!",
                    overview.mastered_vocab, overview.total_vocab
                )
            },
            recommended_lesson_id: None,
            recommended_lesson_title: Some("Ôn thẻ SRS (Quick Quiz / Gõ từ)".to_string()),
        });

        let active_scores: Vec<i32> = radar_axes
            .iter()
            .filter(|a| a.score > 0)
            .map(|a| a.score)
            .collect();
        let overall_score = if active_scores.is_empty() {
            0
        } else {
            (active_scores.iter().sum::<i32>() as f64 / active_scores.len() as f64).round() as i32
        };

        let estimated_cefr = match profile.school_level.as_str() {
            "cap1" => {
                if overall_score >= 85 {
                    "A1+".to_string()
                } else {
                    profile.cefr_level.clone()
                }
            }
            "cap2" => {
                if overall_score >= 85 {
                    "B1".to_string()
                } else {
                    profile.cefr_level.clone()
                }
            }
            _ => {
                if overall_score >= 88 {
                    "B2+".to_string()
                } else {
                    profile.cefr_level.clone()
                }
            }
        };

        let today = Utc::now().format("%Y-%m-%d").to_string();
        let today_skill_lessons: i32 = self
            .conn
            .query_row(
                "SELECT COUNT(*) FROM activity_logs WHERE profile_id = ?1 AND substr(created_at, 1, 10) = ?2 AND skill != 'roleplay'",
                params![profile_id, today],
                |r| r.get(0),
            )
            .unwrap_or(0);
        let today_roleplay: i32 = self
            .conn
            .query_row(
                "SELECT COUNT(*) FROM activity_logs WHERE profile_id = ?1 AND substr(created_at, 1, 10) = ?2 AND skill = 'roleplay'",
                params![profile_id, today],
                |r| r.get(0),
            )
            .unwrap_or(0);
        let today_vocab_reviews: i32 = self
            .conn
            .query_row(
                "SELECT COUNT(*) FROM vocab_cards WHERE profile_id = ?1 AND last_reviewed_at IS NOT NULL AND substr(last_reviewed_at, 1, 10) = ?2",
                params![profile_id, today],
                |r| r.get(0),
            )
            .unwrap_or(0);

        let daily_quests = vec![
            DailyQuestItem {
                id: "dq-skill".to_string(),
                title_vi: "Khởi động 1 bài kỹ năng hôm nay".to_string(),
                description_vi: "Hoàn thành ít nhất 1 bài Nghe, Nói, Đọc hoặc Viết.".to_string(),
                current: today_skill_lessons.min(1),
                target: 1,
                xp_reward: 30,
                completed: today_skill_lessons >= 1,
                target_tab: "path".to_string(),
            },
            DailyQuestItem {
                id: "dq-vocab".to_string(),
                title_vi: "Ôn 5 thẻ từ vựng SRS".to_string(),
                description_vi: "Luyện Flashcard, Trắc nghiệm hoặc Gõ từ trong Sổ tay SRS."
                    .to_string(),
                current: today_vocab_reviews.min(5),
                target: 5,
                xp_reward: 25,
                completed: today_vocab_reviews >= 5,
                target_tab: "vocab".to_string(),
            },
            DailyQuestItem {
                id: "dq-roleplay".to_string(),
                title_vi: "Thực hành Giao tiếp AI hoặc Đánh giá năng lực".to_string(),
                description_vi: "Tự tin nói tiếng Anh theo tình huống thực tế với Gia sư AI."
                    .to_string(),
                current: (today_roleplay + if !recent_assessments.is_empty() && recent_assessments[0].created_at.starts_with(&today) { 1 } else { 0 }).min(1),
                target: 1,
                xp_reward: 35,
                completed: today_roleplay >= 1 || (!recent_assessments.is_empty() && recent_assessments[0].created_at.starts_with(&today)),
                target_tab: "roleplay".to_string(),
            },
        ];

        let completed_total: i32 = overview.skill_stats.iter().map(|s| s.completed_count).sum();
        let speaking_cnt = overview
            .skill_stats
            .iter()
            .find(|s| s.skill == "speaking")
            .map(|s| s.completed_count)
            .unwrap_or(0);
        let writing_cnt = overview
            .skill_stats
            .iter()
            .find(|s| s.skill == "writing")
            .map(|s| s.completed_count)
            .unwrap_or(0);
        let roleplay_cnt = overview
            .skill_stats
            .iter()
            .find(|s| s.skill == "roleplay")
            .map(|s| s.completed_count)
            .unwrap_or(0);

        let achievements = vec![
            AchievementBadge {
                id: "ach-xp-50".into(),
                icon: "🌱".into(),
                title_vi: "Mầm Xanh Chăm Chỉ".into(),
                description_vi: "Tích lũy từ 50 XP đầu tiên".into(),
                category: "xp".into(),
                unlocked: profile.xp >= 50,
                progress: profile.xp.min(50),
                target: 50,
            },
            AchievementBadge {
                id: "ach-xp-250".into(),
                icon: "🏆".into(),
                title_vi: "Chiến Binh Ngôi Sao".into(),
                description_vi: "Chinh phục 250 XP học tập".into(),
                category: "xp".into(),
                unlocked: profile.xp >= 250,
                progress: profile.xp.min(250),
                target: 250,
            },
            AchievementBadge {
                id: "ach-xp-600".into(),
                icon: "👑".into(),
                title_vi: "Quán Quân BrightPath".into(),
                description_vi: "Đạt 600 XP trở lên".into(),
                category: "xp".into(),
                unlocked: profile.xp >= 600,
                progress: profile.xp.min(600),
                target: 600,
            },
            AchievementBadge {
                id: "ach-streak-3".into(),
                icon: "🔥".into(),
                title_vi: "Ngọn Lửa Bền Bỉ".into(),
                description_vi: "Duy trì chuỗi học 3 ngày liên tiếp".into(),
                category: "streak".into(),
                unlocked: profile.streak_days >= 3,
                progress: profile.streak_days.min(3),
                target: 3,
            },
            AchievementBadge {
                id: "ach-streak-7".into(),
                icon: "⚡".into(),
                title_vi: "Siêu Sao Tuần Vàng".into(),
                description_vi: "Học đều đặn 7 ngày liên tiếp".into(),
                category: "streak".into(),
                unlocked: profile.streak_days >= 7,
                progress: profile.streak_days.min(7),
                target: 7,
            },
            AchievementBadge {
                id: "ach-vocab-10".into(),
                icon: "📚".into(),
                title_vi: "Thủ Thư Từ Vựng".into(),
                description_vi: "Thuộc bền vững 10 thẻ SRS".into(),
                category: "vocab".into(),
                unlocked: overview.mastered_vocab >= 10,
                progress: overview.mastered_vocab.min(10),
                target: 10,
            },
            AchievementBadge {
                id: "ach-speak-3".into(),
                icon: "🎙️".into(),
                title_vi: "Giọng Đọc Tự Tin".into(),
                description_vi: "Hoàn thành 3 lượt luyện Nói & Phát âm".into(),
                category: "skill".into(),
                unlocked: speaking_cnt >= 3,
                progress: speaking_cnt.min(3),
                target: 3,
            },
            AchievementBadge {
                id: "ach-write-3".into(),
                icon: "✍️".into(),
                title_vi: "Cây Bút Sáng Tạo".into(),
                description_vi: "Hoàn thành 3 bài Viết được chấm".into(),
                category: "skill".into(),
                unlocked: writing_cnt >= 3,
                progress: writing_cnt.min(3),
                target: 3,
            },
            AchievementBadge {
                id: "ach-roleplay-3".into(),
                icon: "💬".into(),
                title_vi: "Nhà Giao Tiếp Nhí".into(),
                description_vi: "Hoàn thành 3 buổi Giao tiếp AI".into(),
                category: "skill".into(),
                unlocked: roleplay_cnt >= 3,
                progress: roleplay_cnt.min(3),
                target: 3,
            },
            AchievementBadge {
                id: "ach-assess-1".into(),
                icon: "🎯".into(),
                title_vi: "Vượt Thử Thách Năng Lực".into(),
                description_vi: "Hoàn thành ít nhất 1 bài Kiểm tra Đánh giá Tổng hợp".into(),
                category: "assessment".into(),
                unlocked: !recent_assessments.is_empty(),
                progress: recent_assessments.len().min(1) as i32,
                target: 1,
            },
        ];

        let mut strengths_vi: Vec<String> = radar_axes
            .iter()
            .filter(|a| a.status == "strong")
            .map(|a| format!("{}: {} ({}/100 điểm)", a.label_vi, a.weakness_note_vi, a.score))
            .collect();
        if strengths_vi.is_empty() && overall_score > 0 {
            if let Some(top) = radar_axes.iter().max_by_key(|a| a.score) {
                if top.score > 0 {
                    strengths_vi.push(format!(
                        "{} đang dẫn đầu với mức điểm {}/100.",
                        top.label_vi, top.score
                    ));
                }
            }
        }
        if strengths_vi.is_empty() {
            strengths_vi.push("Học sinh sẵn sàng khởi động lộ trình học và bài kiểm tra đầu tiên!".into());
        }

        let mut skill_gaps_vi: Vec<String> = radar_axes
            .iter()
            .filter(|a| a.status == "needs_focus")
            .take(3)
            .map(|a| format!("{}: {}", a.label_vi, a.weakness_note_vi))
            .collect();
        if skill_gaps_vi.is_empty() {
            skill_gaps_vi.push("Các kỹ năng hiện đang phát triển cân bằng — tiếp tục duy trì chuỗi ngày học đều!".into());
        }

        let weekly_minutes: i32 = overview
            .daily_activity
            .iter()
            .rev()
            .take(7)
            .map(|d| d.minutes)
            .sum();

        let parent_summary_vi = format!(
            "Học sinh {} (Lớp {}, cấp {}, trình độ ước tính {}) đã hoàn thành {} bài luyện tập với {} phút học trong 7 ngày gần nhất, điểm năng lực trung bình {}/100 và {}/{} từ vựng SRS đã nhớ bền.",
            profile.name,
            profile.grade,
            profile.school_level.to_uppercase(),
            estimated_cefr,
            completed_total,
            weekly_minutes,
            overall_score,
            overview.mastered_vocab,
            overview.total_vocab
        );

        let snapshots = self.list_competency_snapshots(profile_id)?;
        let recent_mistakes = self.list_mistake_notes(profile_id, false)?;

        let speak_mistakes = recent_mistakes.iter().filter(|m| m.source_skill == "speaking").count();
        let write_mistakes = recent_mistakes.iter().filter(|m| m.source_skill == "writing").count();
        let chat_mistakes = recent_mistakes.iter().filter(|m| m.source_skill == "roleplay").count();

        let mut vietnamese_error_summary = Vec::new();
        if speak_mistakes > 0 {
            vietnamese_error_summary.push(format!(
                "Phát âm / âm cuối cần lưu ý: {} từ/cụm câu đang chờ luyện lại trong Sổ tay Lỗi.",
                speak_mistakes
            ));
        } else {
            vietnamese_error_summary.push("Phát âm âm cuối (/s/, /t/, -ed): Chưa ghi nhận lỗi tồn đọng — duy trì nghe Shadowing 0.75x.".into());
        }
        if write_mistakes + chat_mistakes > 0 {
            vietnamese_error_summary.push(format!(
                "Ngữ pháp & trật tự câu (Viết/Giao tiếp): {} mẫu câu sửa cần ôn lại và đưa vào SRS.",
                write_mistakes + chat_mistakes
            ));
        }
        if overview.due_vocab > 0 {
            vietnamese_error_summary.push(format!(
                "Trí nhớ từ vựng SRS: Hiện có {} thẻ đến hạn — nên ôn chế độ Trắc nghiệm hoặc Gõ từ ngay.",
                overview.due_vocab
            ));
        }

        let weakest_label = radar_axes
            .iter()
            .min_by_key(|a| a.score)
            .map(|a| a.label_vi.clone())
            .unwrap_or_else(|| "Nghe hiểu".to_string());

        let seven_day_plan_vi = vec![
            format!("Ngày 1–2: Tập trung 15 phút/ngày vào kỹ năng ưu tiên '{}' và ôn Sổ tay Lỗi.", weakest_label),
            "Ngày 3–4: Chơi Mini-Games (Xếp câu & Ghép từ) 10 phút + ôn 5 thẻ từ vựng SRS mỗi tối.".into(),
            "Ngày 5–7: Luyện 1 kịch bản Giao tiếp AI Rảnh tay và làm lại Đề Kiểm tra Tổng hợp để xem biểu đồ tăng trưởng.".into(),
        ];

        Ok(CompetencyReport {
            profile,
            overall_score,
            estimated_cefr,
            weekly_minutes,
            total_lessons_completed: completed_ids.len() as i32,
            radar_axes,
            strengths_vi,
            skill_gaps_vi,
            recent_assessments,
            daily_quests,
            achievements,
            parent_summary_vi,
            snapshots,
            recent_mistakes,
            vietnamese_error_summary,
            seven_day_plan_vi,
        })
    }

    pub fn create_guided_tutor_session(
        &self,
        profile_id: &str,
        track_id: &str,
        topic_title: &str,
        school_level: &str,
    ) -> Result<GuidedTutorSessionRecord, String> {
        let id = format!("gts-{}", Uuid::new_v4());
        let now = Utc::now().to_rfc3339();
        self.conn
            .execute(
                "INSERT INTO guided_tutor_sessions (id, profile_id, track_id, topic_title, school_level, current_step, avg_accuracy, phrases_mastered_json, status, created_at, completed_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, 1, 0, '[]', 'active', ?6, NULL)",
                params![id, profile_id, track_id, topic_title, school_level, now],
            )
            .map_err(|e| format!("Lỗi tạo buổi học Gia sư: {}", e))?;

        Ok(GuidedTutorSessionRecord {
            id,
            profile_id: profile_id.to_string(),
            track_id: track_id.to_string(),
            topic_title: topic_title.to_string(),
            school_level: school_level.to_string(),
            current_step: 1,
            avg_accuracy: 0,
            phrases_mastered: vec![],
            status: "active".to_string(),
            created_at: now,
            completed_at: None,
        })
    }

    pub fn update_guided_tutor_progress(
        &self,
        session_id: &str,
        current_step: i32,
        avg_accuracy: i32,
        mastered_phrase: Option<&str>,
    ) -> Result<(), String> {
        let existing_raw: Option<String> = self
            .conn
            .query_row(
                "SELECT phrases_mastered_json FROM guided_tutor_sessions WHERE id = ?1",
                params![session_id],
                |r| r.get(0),
            )
            .optional()
            .map_err(|e| e.to_string())?;

        if let Some(raw) = existing_raw {
            let mut phrases: Vec<String> = serde_json::from_str(&raw).unwrap_or_default();
            if let Some(p) = mastered_phrase {
                let clean = p.trim();
                if !clean.is_empty() && !phrases.iter().any(|x| x.eq_ignore_ascii_case(clean)) {
                    phrases.push(clean.to_string());
                }
            }
            let phrases_json = serde_json::to_string(&phrases).unwrap_or_else(|_| "[]".to_string());
            self.conn
                .execute(
                    "UPDATE guided_tutor_sessions SET current_step = ?1, avg_accuracy = ?2, phrases_mastered_json = ?3 WHERE id = ?4",
                    params![current_step.clamp(1, 4), avg_accuracy.clamp(0, 100), phrases_json, session_id],
                )
                .map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    pub fn complete_guided_tutor_session(
        &self,
        input: &CompleteGuidedTutorInput,
    ) -> Result<GuidedTutorSummary, String> {
        let now = Utc::now().to_rfc3339();
        let topic_title: String = self
            .conn
            .query_row(
                "SELECT topic_title FROM guided_tutor_sessions WHERE id = ?1",
                params![input.session_id],
                |r| r.get(0),
            )
            .unwrap_or_else(|_| "Luyện nói cùng Gia sư AI 1-kèm-1".to_string());

        let phrases_json =
            serde_json::to_string(&input.phrases_mastered).unwrap_or_else(|_| "[]".to_string());
        let avg_acc = input.avg_accuracy.clamp(0, 100);

        self.conn
            .execute(
                "UPDATE guided_tutor_sessions SET status = 'completed', current_step = 4, avg_accuracy = ?1, phrases_mastered_json = ?2, completed_at = ?3 WHERE id = ?4",
                params![avg_acc, phrases_json, now, input.session_id],
            )
            .map_err(|e| e.to_string())?;

        let xp_earned = if avg_acc >= 85 {
            60
        } else if avg_acc >= 70 {
            45
        } else {
            30
        };

        let updated_profile = self.record_activity(&RecordActivityInput {
            profile_id: input.profile_id.clone(),
            skill: "speaking".to_string(),
            lesson_id: Some(format!("tutor:{}", input.session_id)),
            title: format!("Gia sư 1-kèm-1: {}", topic_title),
            score: avg_acc,
            xp_earned,
            duration_seconds: input.duration_seconds.max(60),
        })?;
        let _ = self.record_competency_snapshot(&input.profile_id);

        let coach_summary_vi = if avg_acc >= 85 {
            format!(
                "Xuất sắc! Em đạt độ chính xác phát âm {}/100 và chinh phục {} câu nói chuẩn bản xứ.",
                avg_acc,
                input.phrases_mastered.len()
            )
        } else if avg_acc >= 68 {
            format!(
                "Tiến bộ rất rõ ({}/100)! Hãy bấm lưu các câu bản xứ vừa học vào SRS để ôn lại ngày mai.",
                avg_acc
            )
        } else {
            format!(
                "Hoàn thành tốt bước đầu ({}/100)! Em thử nghe mẫu chậm 0.75x thêm 1 vòng nữa để bật âm cuối tròn hơn nhé.",
                avg_acc
            )
        };

        Ok(GuidedTutorSummary {
            session_id: input.session_id.clone(),
            avg_accuracy: avg_acc,
            xp_earned,
            phrases_mastered: input.phrases_mastered.clone(),
            coach_summary_vi,
            profile: updated_profile,
        })
    }

    pub fn list_guided_tutor_sessions(
        &self,
        profile_id: &str,
    ) -> Result<Vec<GuidedTutorSessionRecord>, String> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, profile_id, track_id, topic_title, school_level, current_step, avg_accuracy, phrases_mastered_json, status, created_at, completed_at
                 FROM guided_tutor_sessions
                 WHERE profile_id = ?1
                 ORDER BY created_at DESC
                 LIMIT 20",
            )
            .map_err(|e| e.to_string())?;

        let rows = stmt
            .query_map(params![profile_id], |r| {
                let phrases_raw: String = r.get(7)?;
                let phrases_mastered: Vec<String> =
                    serde_json::from_str(&phrases_raw).unwrap_or_default();
                Ok(GuidedTutorSessionRecord {
                    id: r.get(0)?,
                    profile_id: r.get(1)?,
                    track_id: r.get(2)?,
                    topic_title: r.get(3)?,
                    school_level: r.get(4)?,
                    current_step: r.get(5)?,
                    avg_accuracy: r.get(6)?,
                    phrases_mastered,
                    status: r.get(8)?,
                    created_at: r.get(9)?,
                    completed_at: r.get(10)?,
                })
            })
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
    }

    pub fn submit_grammar_attempt(
        &self,
        input: &GrammarAttemptInput,
    ) -> Result<GrammarAttemptRecord, String> {
        let id = format!("gram-{}", Uuid::new_v4());
        let now = Utc::now().to_rfc3339();
        let wp_json =
            serde_json::to_string(&input.wrong_points).unwrap_or_else(|_| "[]".to_string());

        self.conn
            .execute(
                "INSERT INTO grammar_attempts (id, profile_id, topic_id, grade, title, is_exam, total_questions, correct_count, score, wrong_points_json, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
                params![
                    id,
                    input.profile_id,
                    input.topic_id,
                    input.grade,
                    input.title,
                    if input.is_exam { 1 } else { 0 },
                    input.total_questions,
                    input.correct_count,
                    input.score,
                    wp_json,
                    now
                ],
            )
            .map_err(|e| e.to_string())?;

        let xp = if input.is_exam {
            if input.score >= 80 {
                70
            } else {
                45
            }
        } else if input.score >= 80 {
            35
        } else {
            20
        };

        let _ = self.record_activity(&RecordActivityInput {
            profile_id: input.profile_id.clone(),
            skill: "writing".to_string(),
            lesson_id: Some(input.topic_id.clone()),
            title: format!("Ngữ pháp Lớp {}: {}", input.grade, input.title),
            score: input.score,
            xp_earned: xp,
            duration_seconds: input.duration_seconds.max(30),
        });
        let _ = self.record_competency_snapshot(&input.profile_id);

        Ok(GrammarAttemptRecord {
            id,
            profile_id: input.profile_id.clone(),
            topic_id: input.topic_id.clone(),
            grade: input.grade,
            title: input.title.clone(),
            is_exam: input.is_exam,
            total_questions: input.total_questions,
            correct_count: input.correct_count,
            score: input.score,
            wrong_points: input.wrong_points.clone(),
            created_at: now,
        })
    }

    pub fn list_grammar_attempts(
        &self,
        profile_id: &str,
    ) -> Result<Vec<GrammarAttemptRecord>, String> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, profile_id, topic_id, grade, title, is_exam, total_questions, correct_count, score, wrong_points_json, created_at
                 FROM grammar_attempts
                 WHERE profile_id = ?1
                 ORDER BY created_at DESC",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![profile_id], |r| {
                let is_exam_int: i64 = r.get(5)?;
                let wp_raw: String = r.get(9)?;
                let wrong_points: Vec<String> = serde_json::from_str(&wp_raw).unwrap_or_default();
                Ok(GrammarAttemptRecord {
                    id: r.get(0)?,
                    profile_id: r.get(1)?,
                    topic_id: r.get(2)?,
                    grade: r.get(3)?,
                    title: r.get(4)?,
                    is_exam: is_exam_int != 0,
                    total_questions: r.get(6)?,
                    correct_count: r.get(7)?,
                    score: r.get(8)?,
                    wrong_points,
                    created_at: r.get(10)?,
                })
            })
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
    }

    pub fn list_grammar_progress(
        &self,
        profile_id: &str,
    ) -> Result<Vec<GrammarProgressItem>, String> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT ga.topic_id, ga.grade, COUNT(*), MAX(ga.score),
                        (SELECT ga2.score FROM grammar_attempts ga2
                         WHERE ga2.profile_id = ?1 AND ga2.topic_id = ga.topic_id
                         ORDER BY ga2.created_at DESC LIMIT 1) AS last_score,
                        MAX(ga.created_at) AS last_attempt_at
                 FROM grammar_attempts ga
                 WHERE ga.profile_id = ?1
                 GROUP BY ga.topic_id, ga.grade
                 ORDER BY last_attempt_at DESC",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![profile_id], |r| {
                Ok(GrammarProgressItem {
                    topic_id: r.get(0)?,
                    grade: r.get(1)?,
                    attempts: r.get(2)?,
                    best_score: r.get(3)?,
                    last_score: r.get(4)?,
                    last_attempt_at: r.get(5)?,
                })
            })
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seeds_profiles_lessons_and_placement_questions() {
        let db = Database::open_in_memory().unwrap();
        let profiles = db.list_profiles().unwrap();
        assert_eq!(profiles.len(), 3);

        let cap1_lessons = db.list_lessons(Some("cap1"), None).unwrap();
        let cap2_lessons = db.list_lessons(Some("cap2"), None).unwrap();
        let cap3_lessons = db.list_lessons(Some("cap3"), None).unwrap();
        assert_eq!(cap1_lessons.len(), 78);
        assert_eq!(cap2_lessons.len(), 72);
        assert_eq!(cap3_lessons.len(), 48);

        let pt = db.list_placement_questions().unwrap();
        assert_eq!(pt.len(), 15);

        let starter = &profiles[0];
        assert!(db.list_vocab_cards(&starter.id, false).unwrap().len() >= 24);
    }

    #[test]
    fn vocab_srs_and_activity_update_profile_progress() {
        let db = Database::open_in_memory().unwrap();
        let p = &db.list_profiles().unwrap()[0];

        let cards = db.list_vocab_cards(&p.id, false).unwrap();
        assert!(!cards.is_empty());

        let reviewed = db.review_vocab_card(&cards[0].id, 4).unwrap();
        assert_eq!(reviewed.repetitions, 1);
        assert_eq!(reviewed.interval_days, 1);

        let updated = db
            .record_activity(&RecordActivityInput {
                profile_id: p.id.clone(),
                skill: "listening".into(),
                lesson_id: Some("c1-listen-1".into()),
                title: "Test listening".into(),
                score: 90,
                xp_earned: 40,
                duration_seconds: 120,
            })
            .unwrap();
        assert_eq!(updated.xp, 40);

        let overview = db.get_progress_overview(&p.id).unwrap();
        assert_eq!(overview.total_minutes, 2);
        assert_eq!(overview.recent_logs.len(), 1);
    }

    #[test]
    fn masks_api_keys_in_public_settings() {
        let db = Database::open_in_memory().unwrap();
        let saved = db
            .save_settings(&UpdateAiSettingsInput {
                provider: "gemini".into(),
                gemini_api_key: Some("AIzaSySecretKey123456".into()),
                gemini_model: "gemini-2.5-flash".into(),
                openai_api_key: None,
                openai_base_url: "https://api.openai.com/v1".into(),
                openai_model: "gpt-4o-mini".into(),
                ollama_url: "http://localhost:11434".into(),
                ollama_model: "llama3.1:8b".into(),
                default_accent: "en-US".into(),
                default_speed: 0.9,
                parent_pin: Some("1234".into()),
                clear_parent_pin: Some(false),
                tts_provider: Some("vieneu_local".into()),
                vieneu_base_url: Some("http://127.0.0.1:8000/v1".into()),
                vieneu_api_key: Some("vn-secret-abcd1234".into()),
                vieneu_voice_en: Some("Binh".into()),
                vieneu_voice_vi: Some("NgocHuyen".into()),
                vieneu_repo_path: Some("D:\\VieNeu-TTS".into()),
                tts_provider_en: Some("edge_native".into()),
                tts_provider_vi: Some("vieneu_local".into()),
                native_voice_en: Some("en-US-AnaNeural".into()),
                auto_start_vieneu: Some(true),
            })
            .unwrap();

        let pub_view = saved.to_public();
        assert!(pub_view.has_gemini_key);
        assert!(!pub_view.gemini_key_masked.contains("AIzaSy"));
        assert!(pub_view.gemini_key_masked.ends_with("3456"));
        assert!(pub_view.has_vieneu_key);
        assert!(!pub_view.vieneu_key_masked.contains("vn-secret"));
        assert!(pub_view.vieneu_key_masked.ends_with("1234"));
        assert_eq!(pub_view.tts_provider, "vieneu_local");
        assert_eq!(pub_view.vieneu_voice_vi, "NgocHuyen");
        assert!(db.verify_parent_pin("1234").unwrap());
        assert!(!db.verify_parent_pin("9999").unwrap());

        // Sending masked sentinel again must preserve the stored secret
        let preserved = db
            .save_settings(&UpdateAiSettingsInput {
                provider: "gemini".into(),
                gemini_api_key: Some(pub_view.gemini_key_masked.clone()),
                gemini_model: "gemini-2.5-flash".into(),
                openai_api_key: None,
                openai_base_url: "https://api.openai.com/v1".into(),
                openai_model: "gpt-4o-mini".into(),
                ollama_url: "http://localhost:11434".into(),
                ollama_model: "llama3.1:8b".into(),
                default_accent: "en-US".into(),
                default_speed: 0.9,
                parent_pin: None,
                clear_parent_pin: Some(false),
                tts_provider: Some("vieneu_local".into()),
                vieneu_base_url: None,
                vieneu_api_key: Some(pub_view.vieneu_key_masked.clone()),
                vieneu_voice_en: None,
                vieneu_voice_vi: None,
                vieneu_repo_path: None,
                tts_provider_en: None,
                tts_provider_vi: None,
                native_voice_en: None,
                auto_start_vieneu: None,
            })
            .unwrap();
        assert_eq!(preserved.gemini_api_key, "AIzaSySecretKey123456");
        assert_eq!(preserved.vieneu_api_key, "vn-secret-abcd1234");
    }

    #[test]
    fn seeds_four_roleplay_scenarios_per_level_and_stores_coaching_messages() {
        let db = Database::open_in_memory().unwrap();
        for lv in ["cap1", "cap2", "cap3"] {
            let rp = db.list_lessons(Some(lv), Some("roleplay")).unwrap();
            assert!(rp.len() >= 4, "expected >= 4 roleplay scenarios for {}", lv);
        }

        let p = &db.list_profiles().unwrap()[0];
        let hint = RoleplayHint {
            en: "One cone please".into(),
            vi: "Một ốc quế ạ".into(),
        };
        let saved = db
            .append_chat_message(
                &p.id,
                "c1-roleplay-1",
                "assistant",
                "Here you go!",
                Some("Của con đây!"),
                &[hint],
                Some("Tốt lắm!"),
                Some("I really like chocolate."),
                Some("I'd love chocolate!"),
                None,
                &[0, 1],
            )
            .unwrap();
        assert_eq!(saved.completed_goals, vec![0, 1]);

        let list = db.list_chat_messages(&p.id, "c1-roleplay-1").unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].corrected_en.as_deref(), Some("I really like chocolate."));
        assert_eq!(list[0].hints[0].vi, "Một ốc quế ạ");
    }

    #[test]
    fn seeds_full_expanded_curriculum_counts_per_level_and_skill() {
        let db = Database::open_in_memory().unwrap();
        for lv in ["cap1", "cap2", "cap3"] {
            assert!(db.list_lessons(Some(lv), Some("listening")).unwrap().len() >= 10);
            assert!(db.list_lessons(Some(lv), Some("speaking")).unwrap().len() >= 10);
            assert!(db.list_lessons(Some(lv), Some("reading")).unwrap().len() >= 10);
            assert!(db.list_lessons(Some(lv), Some("writing")).unwrap().len() >= 9);
            assert!(db.list_lessons(Some(lv), Some("roleplay")).unwrap().len() >= 9);
        }
    }

    #[test]
    fn seed_curriculum_upgrades_legacy_nine_or_twelve_placement_bank_to_fifteen() {
        let db = Database::open_in_memory().unwrap();
        db.conn
            .execute(
                "DELETE FROM placement_questions WHERE id IN ('pt-10', 'pt-11', 'pt-12', 'pt-13', 'pt-14', 'pt-15')",
                [],
            )
            .unwrap();
        assert_eq!(db.list_placement_questions().unwrap().len(), 9);
        db.seed_curriculum().unwrap();
        assert_eq!(db.list_placement_questions().unwrap().len(), 15);
    }

    #[test]
    fn lesson_progress_daily_activity_and_profile_bundle_roundtrip() {
        let db = Database::open_in_memory().unwrap();
        let p = &db.list_profiles().unwrap()[0];

        let _ = db
            .record_activity(&RecordActivityInput {
                profile_id: p.id.clone(),
                skill: "reading".into(),
                lesson_id: Some("c1-read-1".into()),
                title: "A Picnic".into(),
                score: 80,
                xp_earned: 30,
                duration_seconds: 90,
            })
            .unwrap();
        let _ = db
            .record_activity(&RecordActivityInput {
                profile_id: p.id.clone(),
                skill: "reading".into(),
                lesson_id: Some("c1-read-1".into()),
                title: "A Picnic".into(),
                score: 95,
                xp_earned: 30,
                duration_seconds: 120,
            })
            .unwrap();

        let progress = db.list_lesson_progress(&p.id).unwrap();
        assert_eq!(progress.len(), 1);
        assert_eq!(progress[0].lesson_id, "c1-read-1");
        assert_eq!(progress[0].attempts, 2);
        assert_eq!(progress[0].best_score, 95);

        let overview = db.get_progress_overview(&p.id).unwrap();
        assert_eq!(overview.daily_activity.len(), 14);
        assert!(overview.daily_activity.last().unwrap().xp >= 60);

        let bundle = db.export_profile_bundle(&p.id).unwrap();
        let json_str = serde_json::to_string(&bundle).unwrap();
        let parsed: ProfileExportBundle = serde_json::from_str(&json_str).unwrap();

        let db2 = Database::open_in_memory().unwrap();
        let imported = db2.import_profile_bundle(&parsed).unwrap();
        assert_eq!(imported.xp, overview.profile.xp);
        assert_eq!(db2.list_lesson_progress(&imported.id).unwrap()[0].best_score, 95);
    }

    #[test]
    fn benchmark_assessment_and_competency_diagnostics_work() {
        let db = Database::open_in_memory().unwrap();
        let p = &db.list_profiles().unwrap()[0];

        let attempt = db
            .submit_assessment(&SubmitAssessmentInput {
                profile_id: p.id.clone(),
                assessment_id: "bench-cap1".into(),
                title: "Kiểm tra Cấp 1".into(),
                school_level: "cap1".into(),
                total_questions: 8,
                correct_count: 6,
                score: 75,
                skill_breakdown: vec![SkillStat {
                    skill: "listening".into(),
                    completed_count: 2,
                    average_score: 50.0,
                }],
                weak_skills: vec!["listening".into()],
                summary_vi: "Khá tốt, cần luyện thêm Nghe.".into(),
                duration_seconds: Some(240),
            })
            .unwrap();
        assert_eq!(attempt.score, 75);

        let report = db.get_competency_report(&p.id).unwrap();
        assert_eq!(report.radar_axes.len(), 6);
        assert_eq!(report.daily_quests.len(), 3);
        assert_eq!(report.achievements.len(), 10);
        assert_eq!(report.recent_assessments.len(), 1);
        assert!(report.achievements.iter().any(|a| a.id == "ach-assess-1" && a.unlocked));

        let bundle = db.export_profile_bundle(&p.id).unwrap();
        assert_eq!(bundle.assessment_attempts.len(), 1);

        let db2 = Database::open_in_memory().unwrap();
        let imported = db2.import_profile_bundle(&bundle).unwrap();
        assert_eq!(db2.list_assessment_attempts(&imported.id).unwrap().len(), 1);
    }

    #[test]
    fn mistake_notes_snapshots_mascot_and_v140_bundle_roundtrip() {
        let db = Database::open_in_memory().unwrap();
        let p = &db.list_profiles().unwrap()[0];

        let m1 = db
            .add_mistake_note(&AddMistakeNoteInput {
                profile_id: p.id.clone(),
                source_skill: "speaking".into(),
                item_text: "books".into(),
                correction_text: "/bʊks/".into(),
                note_vi: "Thiếu âm gió cuối /s/".into(),
            })
            .unwrap();
        // Deduplicates same unresolved item_text case-insensitively
        let m1_dup = db
            .add_mistake_note(&AddMistakeNoteInput {
                profile_id: p.id.clone(),
                source_skill: "speaking".into(),
                item_text: "BOOKS".into(),
                correction_text: "/bʊks/".into(),
                note_vi: "Thiếu âm gió cuối /s/".into(),
            })
            .unwrap();
        assert_eq!(m1.id, m1_dup.id);

        let cfg = db
            .save_mascot_config(&MascotProfileConfig {
                profile_id: p.id.clone(),
                equipped_accessory: "grad_cap".into(),
                unlocked_accessories: vec!["none".into(), "grad_cap".into()],
                theme_accent: "amber".into(),
            })
            .unwrap();
        assert_eq!(cfg.equipped_accessory, "grad_cap");

        let _ = db.record_competency_snapshot(&p.id).unwrap();
        let report = db.get_competency_report(&p.id).unwrap();
        assert!(!report.snapshots.is_empty());
        assert_eq!(report.recent_mistakes.len(), 1);
        assert_eq!(report.seven_day_plan_vi.len(), 3);

        let bundle = db.export_profile_bundle(&p.id).unwrap();
        assert_eq!(bundle.version, "1.7.0");
        assert_eq!(bundle.mistake_notes.len(), 1);
        assert!(!bundle.competency_snapshots.is_empty());

        let db2 = Database::open_in_memory().unwrap();
        let imported = db2.import_profile_bundle(&bundle).unwrap();
        assert_eq!(db2.list_mistake_notes(&imported.id, true).unwrap().len(), 1);
        assert!(!db2.list_competency_snapshots(&imported.id).unwrap().is_empty());

        db.resolve_mistake_note(&m1.id).unwrap();
        assert_eq!(db.list_mistake_notes(&p.id, false).unwrap().len(), 0);
    }

    #[test]
    fn guided_tutor_session_lifecycle_updates_progress_and_xp() {
        let db = Database::open_in_memory().unwrap();
        let p = &db.list_profiles().unwrap()[0];

        let s = db
            .create_guided_tutor_session(&p.id, "gt-c1-1", "Self-Intro", "cap1")
            .unwrap();
        assert_eq!(s.status, "active");
        assert_eq!(s.current_step, 1);

        db.update_guided_tutor_progress(
            &s.id,
            2,
            88,
            Some("Hey, I'm Minh, and I'm really into drawing!"),
        )
        .unwrap();

        let summary = db
            .complete_guided_tutor_session(&CompleteGuidedTutorInput {
                session_id: s.id.clone(),
                profile_id: p.id.clone(),
                avg_accuracy: 90,
                phrases_mastered: vec!["Hey, I'm Minh, and I'm really into drawing!".into()],
                duration_seconds: 180,
            })
            .unwrap();
        assert_eq!(summary.xp_earned, 60);
        assert_eq!(summary.profile.xp, 60);

        let sessions = db.list_guided_tutor_sessions(&p.id).unwrap();
        assert_eq!(sessions.len(), 1);
        assert_eq!(sessions[0].status, "completed");
        assert_eq!(sessions[0].phrases_mastered.len(), 1);
    }

    #[test]
    fn grammar_attempts_progress_xp_and_bundle_roundtrip() {
        let db = Database::open_in_memory().unwrap();
        let p = &db.list_profiles().unwrap()[0];

        let a1 = db
            .submit_grammar_attempt(&GrammarAttemptInput {
                profile_id: p.id.clone(),
                topic_id: "gr-5-exam".into(),
                grade: 5,
                title: "Ôn thi Chuyển cấp Lớp 5 → Lớp 6".into(),
                is_exam: true,
                total_questions: 12,
                correct_count: 10,
                score: 83,
                wrong_points: vec!["Quá khứ đơn".into()],
                duration_seconds: 320,
            })
            .unwrap();
        assert_eq!(a1.score, 83);
        assert!(a1.is_exam);

        let prog = db.list_grammar_progress(&p.id).unwrap();
        assert_eq!(prog.len(), 1);
        assert_eq!(prog[0].topic_id, "gr-5-exam");
        assert_eq!(prog[0].best_score, 83);

        let updated = db.get_profile(&p.id).unwrap();
        assert!(updated.xp >= 70);

        let bundle = db.export_profile_bundle(&p.id).unwrap();
        assert_eq!(bundle.grammar_attempts.len(), 1);

        let db2 = Database::open_in_memory().unwrap();
        let imported = db2.import_profile_bundle(&bundle).unwrap();
        assert_eq!(db2.list_grammar_progress(&imported.id).unwrap().len(), 1);
    }

    #[test]
    fn curriculum_lessons_carry_grade_tier_unit_and_voice_preset() {
        let db = Database::open_in_memory().unwrap();
        let cap1 = db.list_lessons(Some("cap1"), None).unwrap();
        assert_eq!(cap1.len(), 78);
        assert!(cap1.iter().all(|l| l.grade.is_some()));
        assert!(cap1.iter().all(|l| !l.difficulty_tier.is_empty()));
        assert!(cap1.iter().all(|l| !l.unit_tag.is_empty()));
        assert!(cap1.iter().all(|l| l.voice_preset.as_deref().unwrap_or("").contains("Neural")));

        let p = &db.list_profiles().unwrap()[0];
        let seeded = db.seed_grade_vocab_to_profile(&p.id, 5).unwrap();
        assert_eq!(seeded.len(), 15);
        assert!(seeded.iter().any(|c| c.grade == Some(5) && c.difficulty_tier == "advanced"));
    }

    #[test]
    fn sqlite_secondary_indexes_and_sha256_parent_pin_work() {
        let db = Database::open_in_memory().unwrap();
        let mut stmt = db
            .conn
            .prepare("SELECT name FROM sqlite_master WHERE type='index' AND name LIKE 'idx_%'")
            .unwrap();
        let idx_names: Vec<String> = stmt
            .query_map([], |r| r.get(0))
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        for expected in [
            "idx_activity_logs_profile_date",
            "idx_vocab_cards_profile_due",
            "idx_chat_messages_profile_scenario",
            "idx_grammar_attempts_profile_topic",
            "idx_lessons_grade_skill_tier",
            "idx_mistake_notes_profile_resolved",
        ] {
            assert!(
                idx_names.iter().any(|n| n == expected),
                "missing SQLite index {}",
                expected
            );
        }

        let hashed = hash_parent_pin("2468");
        assert!(hashed.starts_with("sha256:v1:"));
        assert!(!hashed.contains("2468"));
        assert!(verify_parent_pin_hash(&hashed, "2468"));
        assert!(!verify_parent_pin_hash(&hashed, "0000"));
        // Legacy plaintext backward compatibility
        assert!(verify_parent_pin_hash("1234", "1234"));
    }

    #[test]
    fn upgrades_legacy_v170_database_without_grade_column_and_creates_all_indexes() {
        let conn = Connection::open_in_memory().unwrap();
        // Simulate an existing v1.7.0 database where `lessons` and `vocab_cards` lack v2.0 columns
        conn.execute_batch(
            r#"
            CREATE TABLE lessons (
                id TEXT PRIMARY KEY,
                school_level TEXT NOT NULL,
                skill TEXT NOT NULL,
                title TEXT NOT NULL,
                title_vi TEXT NOT NULL,
                cefr TEXT NOT NULL,
                topic TEXT NOT NULL,
                duration_minutes INTEGER NOT NULL,
                content_json TEXT NOT NULL,
                is_custom INTEGER NOT NULL DEFAULT 0
            );
            CREATE TABLE vocab_cards (
                id TEXT PRIMARY KEY,
                profile_id TEXT NOT NULL,
                word TEXT NOT NULL,
                phonetic TEXT NOT NULL,
                meaning_vi TEXT NOT NULL,
                part_of_speech TEXT NOT NULL,
                example_en TEXT NOT NULL,
                example_vi TEXT NOT NULL,
                school_level TEXT NOT NULL,
                ease_factor REAL NOT NULL DEFAULT 2.5,
                interval_days INTEGER NOT NULL DEFAULT 0,
                repetitions INTEGER NOT NULL DEFAULT 0,
                due_at TEXT NOT NULL,
                last_reviewed_at TEXT
            );
            "#,
        )
        .unwrap();

        let db = Database { conn };
        db.init_schema_and_seed().unwrap();

        let total: i64 = db
            .conn
            .query_row("SELECT COUNT(*) FROM lessons", [], |r| r.get(0))
            .unwrap();
        assert_eq!(total, 198);

        let graded: i64 = db
            .conn
            .query_row("SELECT COUNT(*) FROM lessons WHERE grade BETWEEN 1 AND 9", [], |r| r.get(0))
            .unwrap();
        assert!(graded >= 54);
    }
}

fn parse_hints_json(raw: &str) -> Vec<RoleplayHint> {
    if let Ok(structured) = serde_json::from_str::<Vec<RoleplayHint>>(raw) {
        return structured;
    }
    if let Ok(legacy) = serde_json::from_str::<Vec<String>>(raw) {
        return legacy
            .into_iter()
            .map(|en| RoleplayHint {
                en,
                vi: String::new(),
            })
            .collect();
    }
    vec![]
}

