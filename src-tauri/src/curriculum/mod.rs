use crate::models::{AddVocabInput, LessonRecord};
use std::collections::HashMap;
use std::sync::OnceLock;

const GRADE_VOCAB_JSON: &str = include_str!("../../data/grade_vocab_packs.json");

static GRADE_VOCAB_CACHE: OnceLock<HashMap<String, Vec<AddVocabInput>>> = OnceLock::new();

/// Returns the 54 dedicated Grade 1–9 multi-tier lessons (ids starting with `gr`).
pub fn expanded_grade1_to_9_lessons() -> Vec<LessonRecord> {
    crate::seed::default_lessons()
        .into_iter()
        .filter(|l| l.id.starts_with("gr"))
        .collect()
}

/// Returns a grade-specific 15-word vocabulary pack (5 basic, 5 intermediate, 5 advanced) for Grades 1–9.
pub fn grade_vocab_pack(profile_id: &str, grade: i32) -> Vec<AddVocabInput> {
    let g = grade.clamp(1, 9).to_string();
    let map = GRADE_VOCAB_CACHE.get_or_init(|| {
        serde_json::from_str(GRADE_VOCAB_JSON)
            .expect("invalid embedded data/grade_vocab_packs.json")
    });
    map.get(&g)
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .map(|mut item| {
            item.profile_id = profile_id.to_string();
            item
        })
        .collect()
}

/// Returns a map of grade 1..=9 -> template AddVocabInput packs for PWA seed export.
pub fn all_grade_vocab_packs() -> serde_json::Value {
    let mut map = serde_json::Map::new();
    for g in 1..=9 {
        let pack = grade_vocab_pack("template", g);
        map.insert(
            g.to_string(),
            serde_json::to_value(pack).unwrap_or(serde_json::Value::Array(vec![])),
        );
    }
    serde_json::Value::Object(map)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn grades_1_to_9_cover_all_three_tiers_all_five_skills_and_native_dialogues() {
        let expanded = expanded_grade1_to_9_lessons();
        assert_eq!(expanded.len(), 54);

        let mut seen_ids = HashSet::new();
        for g in 1..=9 {
            let for_grade: Vec<&LessonRecord> =
                expanded.iter().filter(|l| l.grade == Some(g)).collect();
            assert_eq!(for_grade.len(), 6, "grade {} must have 6 lessons", g);

            let tiers: HashSet<&str> =
                for_grade.iter().map(|l| l.difficulty_tier.as_str()).collect();
            for req in ["basic", "intermediate", "advanced"] {
                assert!(tiers.contains(req), "grade {} missing tier {}", g, req);
            }

            let skills: HashSet<&str> = for_grade.iter().map(|l| l.skill.as_str()).collect();
            for sk in ["listening", "speaking", "reading", "writing", "roleplay"] {
                assert!(skills.contains(sk), "grade {} missing skill {}", g, sk);
            }

            for l in for_grade {
                assert!(seen_ids.insert(l.id.clone()), "duplicate id {}", l.id);
                assert!(
                    l.voice_preset.as_deref().unwrap_or("").contains("Neural"),
                    "missing native voice preset on {}",
                    l.id
                );
                if l.skill == "listening" {
                    let script = l.content["script"].as_str().unwrap_or("");
                    assert!(
                        script.contains(':') && script.contains('\n'),
                        "listening lesson {} should feature multi-speaker dialogue",
                        l.id
                    );
                }
                if l.skill == "reading" {
                    let gloss = l.content["glossary"].as_object().expect("glossary");
                    assert!(!gloss.is_empty(), "empty glossary on {}", l.id);
                    let qs = l.content["questions"].as_array().expect("questions");
                    assert!(qs.len() >= 2, "expected >= 2 questions on {}", l.id);
                }
            }
        }
    }

    #[test]
    fn every_grade_1_to_9_has_15_tiered_vocab_cards() {
        for g in 1..=9 {
            let cards = grade_vocab_pack("p1", g);
            assert!(
                cards.len() >= 15,
                "grade {} vocab pack should have >= 15 words, got {}",
                g,
                cards.len()
            );
            let tiers: HashSet<&str> = cards.iter().map(|c| c.difficulty_tier.as_str()).collect();
            for t in ["basic", "intermediate", "advanced"] {
                assert!(tiers.contains(t), "grade {} vocab missing tier {}", g, t);
            }
        }
    }
}
