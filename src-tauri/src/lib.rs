pub mod ai;
pub mod commands;
pub mod db;
pub mod guided_tutor;
pub mod models;
pub mod phonetics;
pub mod roleplay_offline;
pub mod safety;
pub mod seed;
pub mod srs;

use ai::AiService;
use commands::AppState;
use db::Database;
use std::sync::Mutex;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let app_dir = app
                .path()
                .app_data_dir()
                .map_err(|e| format!("Không xác định được AppData dir: {}", e))?;
            let db_path = app_dir.join("brightpath_english.sqlite3");
            let db = Database::open(&db_path)?;
            app.manage(AppState {
                db: Mutex::new(db),
                ai: AiService::new(),
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::list_profiles,
            commands::create_profile,
            commands::delete_profile,
            commands::update_profile_level,
            commands::get_progress_overview,
            commands::record_activity,
            commands::get_ai_settings,
            commands::save_ai_settings,
            commands::verify_parent_pin,
            commands::test_ai_connection,
            commands::list_lessons,
            commands::list_placement_questions,
            commands::generate_custom_reading_lesson,
            commands::generate_tts_audio,
            commands::list_vieneu_voices,
            commands::test_tts_connection,
            commands::start_vieneu_server,
            commands::evaluate_pronunciation,
            commands::lookup_reading_word,
            commands::explain_reading_answer,
            commands::grade_writing,
            commands::list_writing_submissions,
            commands::list_chat_messages,
            commands::send_roleplay_turn,
            commands::clear_chat_history,
            commands::create_custom_roleplay_scenario,
            commands::evaluate_roleplay_session,
            commands::list_vocab_cards,
            commands::add_vocab_card,
            commands::review_vocab_card,
            commands::delete_vocab_card,
            commands::list_lesson_progress,
            commands::export_profile_bundle,
            commands::import_profile_bundle,
            commands::list_benchmark_assessments,
            commands::submit_assessment,
            commands::list_assessment_attempts,
            commands::get_competency_report,
            commands::add_mistake_note,
            commands::list_mistake_notes,
            commands::resolve_mistake_note,
            commands::get_mascot_config,
            commands::save_mascot_config,
            commands::list_guided_tutor_tracks,
            commands::start_guided_tutor_session,
            commands::submit_guided_tutor_turn,
            commands::complete_guided_tutor_session,
            commands::list_guided_tutor_sessions,
        ])
        .run(tauri::generate_context!())
        .expect("Lỗi khi khởi chạy BrightPath English AI");
}

