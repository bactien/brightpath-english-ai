use brightpath_english_ai_lib::ai::native_tts::preset_native_voices;
use brightpath_english_ai_lib::ai::vieneu::preset_voices;
use brightpath_english_ai_lib::curriculum::all_grade_vocab_packs;
use brightpath_english_ai_lib::grammar::list_grammar_topics;
use brightpath_english_ai_lib::guided_tutor::list_all_guided_tutor_tracks;
use brightpath_english_ai_lib::seed::{
    default_benchmark_assessments, default_lessons, default_placement_questions,
    starter_vocab_for_level,
};
use serde_json::json;

fn main() {
    let payload = json!({
        "lessons": default_lessons(),
        "placementQuestions": default_placement_questions(),
        "benchmarkAssessments": default_benchmark_assessments(),
        "starterVocab": {
            "cap1": starter_vocab_for_level("template", "cap1"),
            "cap2": starter_vocab_for_level("template", "cap2"),
            "cap3": starter_vocab_for_level("template", "cap3"),
        },
        "vieneuVoices": preset_voices(),
        "nativeEnglishVoices": preset_native_voices(),
        "guidedTutorTracks": list_all_guided_tutor_tracks(),
        "grammarTopics": list_grammar_topics(None),
        "gradeVocabPacks": all_grade_vocab_packs(),
    });
    println!("{}", serde_json::to_string(&payload).expect("serialize seed"));
}

