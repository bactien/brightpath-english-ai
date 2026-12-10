use brightpath_english_ai_lib::ai::vieneu::preset_voices;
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
    });
    println!("{}", serde_json::to_string(&payload).expect("serialize seed"));
}

