use crate::models::{
    ActivityLog, AddVocabInput, AiSettings, ChatMessageRecord, CreateProfileInput, LessonRecord,
    PlacementQuestion, ProgressOverview, RecordActivityInput, RoleplayHint, SkillStat,
    StudentProfile, UpdateAiSettingsInput, VocabCard, WritingFeedback, WritingSubmissionRecord,
};
use crate::models::{DailyActivityPoint, LessonProgressItem, ProfileExportBundle};
use crate::seed::{default_lessons, default_placement_questions, starter_vocab_for_level};
use crate::srs::{compute_next_sm2, ReviewRating};
use chrono::Utc;
use rusqlite::{params, Connection, OptionalExtension};
use std::path::Path;
use uuid::Uuid;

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
                is_custom INTEGER NOT NULL DEFAULT 0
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
            "#,
            )
            .map_err(|e| format!("Lỗi khởi tạo schema SQLite: {}", e))?;

        self.migrate_chat_columns()?;
        self.seed_curriculum()?;
        self.seed_default_profiles()?;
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
                "INSERT INTO lessons (id, school_level, skill, title, title_vi, cefr, topic, duration_minutes, content_json, is_custom)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, 0)
                 ON CONFLICT(id) DO UPDATE SET
                   school_level = excluded.school_level,
                   skill = excluded.skill,
                   title = excluded.title,
                   title_vi = excluded.title_vi,
                   cefr = excluded.cefr,
                   topic = excluded.topic,
                   duration_minutes = excluded.duration_minutes,
                   content_json = excluded.content_json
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
                ],
            )
            .map_err(|e| format!("Lỗi đồng bộ bài học mẫu: {}", e))?;
        Ok(())
    }

    fn insert_lesson_internal(&self, lesson: &LessonRecord) -> Result<(), String> {
        let content_str = serde_json::to_string(&lesson.content).map_err(|e| e.to_string())?;
        self.conn
            .execute(
                "INSERT INTO lessons (id, school_level, skill, title, title_vi, cefr, topic, duration_minutes, content_json, is_custom)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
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
                    if lesson.is_custom { 1 } else { 0 }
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

        // Seed starter SRS vocabulary matching the student's level
        for vocab in starter_vocab_for_level(&id, &profile.school_level) {
            self.add_vocab_card(&vocab)?;
        }

        Ok(profile)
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
        if input.clear_parent_pin.unwrap_or(false) {
            current.parent_pin.clear();
        } else if let Some(ref pin) = input.parent_pin {
            if !pin.trim().is_empty() {
                current.parent_pin = pin.trim().to_string();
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
        if settings.parent_pin.trim().is_empty() {
            return Ok(true);
        }
        Ok(settings.parent_pin.trim() == pin.trim())
    }

    pub fn list_lessons(
        &self,
        school_level: Option<&str>,
        skill: Option<&str>,
    ) -> Result<Vec<LessonRecord>, String> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, school_level, skill, title, title_vi, cefr, topic, duration_minutes, content_json, is_custom
                 FROM lessons
                 WHERE (?1 IS NULL OR school_level = ?1)
                   AND (?2 IS NULL OR skill = ?2)
                 ORDER BY is_custom DESC, school_level ASC, id ASC",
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
            "SELECT id, profile_id, word, phonetic, meaning_vi, part_of_speech, example_en, example_vi, school_level, ease_factor, interval_days, repetitions, due_at, last_reviewed_at
             FROM vocab_cards WHERE profile_id = ?1 AND due_at <= ?2 ORDER BY due_at ASC"
        } else {
            "SELECT id, profile_id, word, phonetic, meaning_vi, part_of_speech, example_en, example_vi, school_level, ease_factor, interval_days, repetitions, due_at, last_reviewed_at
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
        };

        self.conn
            .execute(
                "INSERT INTO vocab_cards (id, profile_id, word, phonetic, meaning_vi, part_of_speech, example_en, example_vi, school_level, ease_factor, interval_days, repetitions, due_at, last_reviewed_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, NULL)",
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
                    card.due_at
                ],
            )
            .map_err(|e| e.to_string())?;
        Ok(card)
    }

    pub fn get_vocab_card(&self, card_id: &str) -> Result<VocabCard, String> {
        self.conn
            .query_row(
                "SELECT id, profile_id, word, phonetic, meaning_vi, part_of_speech, example_en, example_vi, school_level, ease_factor, interval_days, repetitions, due_at, last_reviewed_at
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

        Ok(ProfileExportBundle {
            version: "1.2.0".to_string(),
            exported_at: Utc::now().to_rfc3339(),
            profile,
            vocab_cards,
            activity_logs,
            writing_submissions,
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

        self.get_profile(&target_id)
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
        assert_eq!(cap1_lessons.len(), 33);
        assert_eq!(cap2_lessons.len(), 33);
        assert_eq!(cap3_lessons.len(), 33);

        let pt = db.list_placement_questions().unwrap();
        assert_eq!(pt.len(), 15);

        let starter = &profiles[0];
        assert!(db.list_vocab_cards(&starter.id, false).unwrap().len() >= 18);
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
            assert!(db.list_lessons(Some(lv), Some("listening")).unwrap().len() >= 6);
            assert!(db.list_lessons(Some(lv), Some("speaking")).unwrap().len() >= 6);
            assert!(db.list_lessons(Some(lv), Some("reading")).unwrap().len() >= 6);
            assert!(db.list_lessons(Some(lv), Some("writing")).unwrap().len() >= 6);
            assert!(db.list_lessons(Some(lv), Some("roleplay")).unwrap().len() >= 7);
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

