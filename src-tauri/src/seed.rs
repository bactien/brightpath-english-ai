use crate::models::{
    AddVocabInput, BenchmarkAssessment, LessonRecord, PlacementQuestion,
};
use std::collections::HashMap;
use std::sync::OnceLock;

const LESSONS_JSON: &str = include_str!("../data/lessons.json");
const PLACEMENT_JSON: &str = include_str!("../data/placement_questions.json");
const BENCHMARKS_JSON: &str = include_str!("../data/benchmarks.json");
const STARTER_VOCAB_JSON: &str = include_str!("../data/starter_vocab.json");

static LESSONS_CACHE: OnceLock<Vec<LessonRecord>> = OnceLock::new();
static PLACEMENT_CACHE: OnceLock<Vec<PlacementQuestion>> = OnceLock::new();
static BENCHMARKS_CACHE: OnceLock<Vec<BenchmarkAssessment>> = OnceLock::new();
static STARTER_VOCAB_CACHE: OnceLock<HashMap<String, Vec<AddVocabInput>>> = OnceLock::new();

pub fn default_lessons() -> Vec<LessonRecord> {
    LESSONS_CACHE
        .get_or_init(|| {
            serde_json::from_str(LESSONS_JSON).expect("invalid embedded data/lessons.json")
        })
        .clone()
}

pub fn default_placement_questions() -> Vec<PlacementQuestion> {
    PLACEMENT_CACHE
        .get_or_init(|| {
            serde_json::from_str(PLACEMENT_JSON)
                .expect("invalid embedded data/placement_questions.json")
        })
        .clone()
}

pub fn default_benchmark_assessments() -> Vec<BenchmarkAssessment> {
    BENCHMARKS_CACHE
        .get_or_init(|| {
            serde_json::from_str(BENCHMARKS_JSON).expect("invalid embedded data/benchmarks.json")
        })
        .clone()
}

pub fn starter_vocab_for_level(profile_id: &str, school_level: &str) -> Vec<AddVocabInput> {
    let map = STARTER_VOCAB_CACHE.get_or_init(|| {
        serde_json::from_str(STARTER_VOCAB_JSON)
            .expect("invalid embedded data/starter_vocab.json")
    });
    let key = match school_level {
        "cap1" | "cap2" | "cap3" => school_level,
        _ => "cap1",
    };
    map.get(key)
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .map(|mut v| {
            v.profile_id = profile_id.to_string();
            v
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn curriculum_integrity_across_all_three_levels() {
        let lessons = default_lessons();
        let mut ids = HashSet::new();
        for l in &lessons {
            assert!(ids.insert(l.id.clone()), "Duplicate lesson id: {}", l.id);
            if l.skill == "reading" {
                let glossary = l.content["glossary"].as_object().expect("glossary object");
                assert!(!glossary.is_empty(), "Empty glossary for {}", l.id);
                let qs = l.content["questions"].as_array().expect("questions array");
                assert!(!qs.is_empty(), "Empty questions for {}", l.id);
            }
        }
        assert_eq!(lessons.len(), 198);
        assert_eq!(default_placement_questions().len(), 15);
        let benchmarks = default_benchmark_assessments();
        assert_eq!(benchmarks.len(), 12);
        for b in &benchmarks {
            assert!(b.questions.len() >= 8, "Expected >= 8 questions for {}", b.id);
        }
        assert_eq!(lessons.iter().filter(|l| l.school_level == "cap1").count(), 78);
        assert_eq!(lessons.iter().filter(|l| l.school_level == "cap2").count(), 72);
        assert_eq!(lessons.iter().filter(|l| l.school_level == "cap3").count(), 48);
        for lv in ["cap1", "cap2", "cap3"] {
            assert_eq!(starter_vocab_for_level("p", lv).len(), 24);
        }
    }
}
