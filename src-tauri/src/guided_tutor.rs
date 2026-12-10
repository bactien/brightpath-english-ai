use crate::models::{
    GuidedTutorStep, GuidedTutorTrack, GuidedTutorTurnInput, GuidedTutorTurnResponse,
    GuidedTutorWordScore,
};
use crate::phonetics::evaluate_pronunciation_offline;
use crate::safety::check_child_safety;
use serde_json::Value;

fn step(
    step_index: i32,
    phase: &str,
    title_vi: &str,
    teacher_prompt_en: &str,
    teacher_prompt_vi: &str,
    target_phrase_en: &str,
    target_ipa: &str,
    native_upgrade_en: &str,
    native_why_vi: &str,
    model_hint_en: &str,
) -> GuidedTutorStep {
    GuidedTutorStep {
        step_index,
        phase: phase.to_string(),
        title_vi: title_vi.to_string(),
        teacher_prompt_en: teacher_prompt_en.to_string(),
        teacher_prompt_vi: teacher_prompt_vi.to_string(),
        target_phrase_en: target_phrase_en.to_string(),
        target_ipa: target_ipa.to_string(),
        native_upgrade_en: native_upgrade_en.to_string(),
        native_why_vi: native_why_vi.to_string(),
        model_hint_en: model_hint_en.to_string(),
    }
}


const GUIDED_TRACKS_JSON: &str = include_str!("../data/guided_tutor_tracks.json");
static GUIDED_TRACKS_CACHE: std::sync::OnceLock<Vec<GuidedTutorTrack>> = std::sync::OnceLock::new();

pub fn list_all_guided_tutor_tracks() -> Vec<GuidedTutorTrack> {
    GUIDED_TRACKS_CACHE
        .get_or_init(|| {
            serde_json::from_str(GUIDED_TRACKS_JSON)
                .expect("invalid embedded data/guided_tutor_tracks.json")
        })
        .clone()
}
pub fn list_guided_tutor_tracks(school_level: &str) -> Vec<GuidedTutorTrack> {
    list_all_guided_tutor_tracks()
        .into_iter()
        .filter(|t| t.school_level == school_level)
        .collect()
}

pub fn find_guided_tutor_track(track_id: &str) -> Option<GuidedTutorTrack> {
    list_all_guided_tutor_tracks()
        .into_iter()
        .find(|t| t.id == track_id)
}

pub fn pick_track_for_weakness(school_level: &str, weak_hint: Option<&str>) -> GuidedTutorTrack {
    let tracks = list_guided_tutor_tracks(school_level);
    let fallback = tracks
        .first()
        .cloned()
        .unwrap_or_else(|| list_all_guided_tutor_tracks().remove(0));

    let hint = weak_hint.unwrap_or("").to_lowercase();
    if hint.is_empty() {
        return fallback;
    }

    if hint.contains("th") || hint.contains("cafe") || hint.contains("order") || hint.contains("please") {
        if let Some(found) = tracks.iter().find(|t| t.id.ends_with("-2") || t.id.ends_with("-3")) {
            return found.clone();
        }
    }
    if hint.contains("-ed") || hint.contains("trip") || hint.contains("weekend") || hint.contains("past") {
        if let Some(found) = tracks.iter().find(|t| t.id.ends_with("-5") || t.id.ends_with("-4")) {
            return found.clone();
        }
    }
    if hint.contains("speaking") || hint.contains("pronunciation") {
        if let Some(found) = tracks.iter().find(|t| t.id.ends_with("-2")) {
            return found.clone();
        }
    }
    fallback
}

pub fn build_custom_guided_track(school_level: &str, topic: &str) -> Result<GuidedTutorTrack, String> {
    let clean = topic.trim();
    if clean.is_empty() {
        return Err("Vui lòng nhập chủ đề bạn muốn luyện nói với Gia sư.".to_string());
    }
    let safety = check_child_safety(clean, school_level);
    if !safety.allowed {
        return Err(safety.redirect_message_vi.unwrap_or_else(|| {
            "Chủ đề này chưa phù hợp môi trường học tập K-12. Em hãy chọn chủ đề tích cực nhé!"
                .to_string()
        }));
    }

    let safe_topic = if clean.chars().count() > 64 {
        clean.chars().take(64).collect::<String>()
    } else {
        clean.to_string()
    };

    let (p1, p1_native, p2, p2_native, p3, p3_native, p4, p4_native) = match school_level {
        "cap1" => (
            format!("Today let's talk about {}", safe_topic),
            format!("Hi! I'm really excited to talk about {}!", safe_topic),
            "I think it is very fun and interesting",
            "Honestly, it's super fun and cool!",
            "I want to learn more with my friends",
            "I'd love to explore more about this with my friends!",
            "Thank you for practicing with me today",
            "Thanks a bunch for practicing with me today!",
        ),
        "cap2" => (
            format!("I'd like to practice speaking about {}", safe_topic),
            format!("I'm really keen on exploring {} today.", safe_topic),
            "In my opinion this topic is useful in daily life",
            "The reason this matters to me is how practical it is day-to-day.",
            "Could you tell me how to say this more naturally",
            "How would a native speaker phrase that naturally?",
            "I feel much more confident talking about this now",
            "I feel way more confident talking through this topic now!",
        ),
        _ => (
            format!("Let's examine {} from a practical angle", safe_topic),
            format!("I'd like to unpack {} from a practical standpoint.", safe_topic),
            "One clear example shows why this matters today",
            "A concrete example really underscores why this matters today.",
            "Although there are challenges we can improve step by step",
            "While challenges remain, steady iteration leads to real progress.",
            "To sum up consistency makes our communication stronger",
            "The bottom line is that consistent practice elevates fluency.",
        ),
    };

    Ok(GuidedTutorTrack {
        id: format!("custom-{}", uuid::Uuid::new_v4()),
        school_level: school_level.to_string(),
        title: format!("Chủ đề tự chọn: {}", safe_topic),
        topic_vi: safe_topic.clone(),
        focus_skill_vi: "Nói theo mẫu, chỉnh âm từng từ & nâng cấp bản xứ".to_string(),
        cefr: match school_level {
            "cap1" => "Pre-A1 – A1",
            "cap2" => "A2 – B1",
            _ => "B1 – B2+",
        }
        .to_string(),
        estimated_minutes: 6,
        grade: match school_level {
            "cap1" => Some(3),
            "cap2" => Some(7),
            _ => Some(11),
        },
        difficulty_tier: "intermediate".to_string(),
        unit_tag: "Chủ đề tự chọn".to_string(),
        voice_preset: None,
        steps: vec![
            step(
                1,
                "warmup",
                "Khởi động & Câu mẫu",
                &format!("Welcome! Today our custom topic is '{}'. Listen first and repeat: {}.", safe_topic, p1),
                &format!("Chào em! Chủ đề tự chọn hôm nay là '{}'. Nghe gia sư đọc mẫu rồi nói theo nhé!", safe_topic),
                &p1,
                "/præktɪs ˈspiːkɪŋ ˈklɪrli/",
                &p1_native,
                "Mở đầu bằng cụm tự nhiên giúp người nghe thấy sự hào hứng và mạch lạc ngay.",
                &p1,
            ),
            step(
                2,
                "drill",
                "Nói theo từng câu",
                &format!("Great start! Let's focus on crisp endings and rhythm: {}.", p2),
                "Giỏi lắm! Giờ luyện nói rõ từng từ và chú ý bật âm cuối câu này nhé:",
                p2,
                "/ˈfɔːrkəs ɑːn ˈrɪðəm/",
                p2_native,
                "Thêm từ nhấn mạnh tự nhiên thay vì dùng tính từ chung chung.",
                p2,
            ),
            step(
                3,
                "dialogue",
                "Hội thoại dẫn dắt",
                &format!("Now tell me in your own words: Why does '{}' matter to you, or what do you think about it?", safe_topic),
                &format!("Bây giờ em hãy tự diễn đạt ý của mình về '{}' nhé (có thể dựa theo gợi ý bên dưới):", safe_topic),
                p3,
                "/ʃer jʊr oʊn aɪˈdiːə/",
                p3_native,
                "Dùng cấu trúc mệnh đề tự nhiên giúp câu trả lời trôi chảy và chuyên nghiệp.",
                p3,
            ),
            step(
                4,
                "polish",
                "Nâng cấp Bản xứ & Tổng kết",
                &format!("Final native polish! Repeat this confident wrap-up line: {}.", p4),
                "Bước cuối! Em lặp lại câu chốt chuẩn bản xứ để hoàn tất buổi học nhé:",
                p4,
                "/ˈneɪtɪv ˈpɑːlɪʃ/",
                p4_native,
                "Câu tổng kết gọn gàng, tự tin như người bản xứ.",
                p4_native,
            ),
        ],
    })
}

fn lookup_ipa_hint(word: &str) -> Option<&'static str> {
    let clean = word
        .trim_matches(|c: char| !c.is_alphanumeric() && c != '\'')
        .to_lowercase();
    match clean.as_str() {
        "name" => Some("/neɪm/"),
        "drawing" => Some("/ˈdrɔːɪŋ/"),
        "cats" => Some("/kæts/"),
        "books" => Some("/bʊks/"),
        "comic" => Some("/ˈkɑːmɪk/"),
        "puppy" | "puppies" => Some("/ˈpʌpi(z)/"),
        "favorite" => Some("/ˈfeɪvərɪt/"),
        "please" => Some("/pliːz/"),
        "orange" => Some("/ˈɔːrɪndʒ/"),
        "juice" => Some("/dʒuːs/"),
        "cookies" => Some("/ˈkʊkiz/"),
        "water" => Some("/ˈwɔːtər/"),
        "thank" | "thanks" => Some("/θæŋk(s)/"),
        "there" => Some("/ðer/"),
        "people" => Some("/ˈpiːpəl/"),
        "family" => Some("/ˈfæməli/"),
        "mother" => Some("/ˈmʌðər/"),
        "father" => Some("/ˈfɑːðər/"),
        "borrow" => Some("/ˈbɑːroʊ/"),
        "pencil" => Some("/ˈpensəl/"),
        "visited" => Some("/ˈvɪzɪtɪd/"),
        "watched" => Some("/wɑːtʃt/"),
        "played" => Some("/pleɪd/"),
        "saturday" => Some("/ˈsætərdeɪ/"),
        "afternoon" => Some("/ˌæftərˈnuːn/"),
        "bookstore" => Some("/ˈbʊkstɔːr/"),
        "robotics" => Some("/roʊˈbɑːtɪks/"),
        "creatively" => Some("/kriˈeɪtɪvli/"),
        "problems" => Some("/ˈprɑːbləmz/"),
        "sandwich" => Some("/ˈsænwɪtʃ/"),
        "receipt" => Some("/rɪˈsiːt/"),
        "breathtaking" => Some("/ˈbreθteɪkɪŋ/"),
        "unforgettable" => Some("/ˌʌnfərˈɡetəbəl/"),
        "schedule" => Some("/ˈskedʒuːl/"),
        "prototype" => Some("/ˈproʊtətaɪp/"),
        "passionate" => Some("/ˈpæʃənət/"),
        "technology" => Some("/tekˈnɑːlədʒi/"),
        "perspective" => Some("/pərˈspektɪv/"),
        "efficiency" => Some("/ɪˈfɪʃənsi/"),
        "irreplaceable" => Some("/ˌɪrɪˈpleɪsəbəl/"),
        "consistency" => Some("/kənˈsɪstənsi/"),
        "intensity" => Some("/ɪnˈtensəti/"),
        "definitely" => Some("/ˈdefɪnətli/"),
        _ => None,
    }
}

pub fn evaluate_guided_tutor_turn_offline(
    input: &GuidedTutorTurnInput,
    step_def: &GuidedTutorStep,
    next_step_def: Option<&GuidedTutorStep>,
    provider_label: &str,
) -> GuidedTutorTurnResponse {
    let spoken = input.user_message.trim();
    if !spoken.is_empty() {
        let safety = check_child_safety(spoken, &input.school_level);
        if !safety.allowed {
            let safe_msg = safety.redirect_message_vi.unwrap_or_else(|| {
                "Chúng mình hãy giữ cuộc trò chuyện vui vẻ, tích cực và phù hợp lứa tuổi nhé!"
                    .to_string()
            });
            return GuidedTutorTurnResponse {
                transcript: spoken.to_string(),
                accuracy_score: 0,
                fluency_score: 0,
                word_scores: vec![],
                pronunciation_tips_vi: vec![safe_msg.clone()],
                corrected_en: None,
                native_upgrade_en: step_def.native_upgrade_en.clone(),
                native_why_vi: step_def.native_why_vi.clone(),
                teacher_reply_en: "Let's keep our English practice safe and positive! Try the sample phrase below.".to_string(),
                teacher_reply_vi: safe_msg,
                next_target_phrase_en: Some(step_def.target_phrase_en.clone()),
                next_target_ipa: Some(step_def.target_ipa.clone()),
                should_retry: true,
                step_completed: false,
                next_step_index: step_def.step_index,
                session_completed: false,
                provider_used: "safety-guard".to_string(),
            };
        }
    }

    let expected = if input.expected_phrase_en.trim().is_empty() {
        step_def.target_phrase_en.trim()
    } else {
        input.expected_phrase_en.trim()
    };

    if spoken.is_empty() {
        return GuidedTutorTurnResponse {
            transcript: String::new(),
            accuracy_score: 0,
            fluency_score: 0,
            word_scores: expected
                .split_whitespace()
                .map(|w| GuidedTutorWordScore {
                    word: w.to_string(),
                    status: "missing".to_string(),
                    ipa: lookup_ipa_hint(w).map(|s| s.to_string()),
                    tip_vi: Some("Thử đọc to rõ từ này gần micro hơn nhé.".to_string()),
                })
                .collect(),
            pronunciation_tips_vi: vec![
                "Gia sư chưa nghe thấy lời nói rõ. Bạn hãy giữ nút Mic, nói gần hơn hoặc nhập câu vừa nói để chấm từng chữ.".to_string(),
            ],
            corrected_en: Some(expected.to_string()),
            native_upgrade_en: step_def.native_upgrade_en.clone(),
            native_why_vi: step_def.native_why_vi.clone(),
            teacher_reply_en: "I didn't quite catch that—take a breath and try saying the phrase again!".to_string(),
            teacher_reply_vi: "Gia sư chưa nghe rõ câu vừa rồi — bạn hít thở nhẹ rồi đọc lại chậm rãi nhé!".to_string(),
            next_target_phrase_en: Some(expected.to_string()),
            next_target_ipa: Some(step_def.target_ipa.clone()),
            should_retry: true,
            step_completed: false,
            next_step_index: step_def.step_index,
            session_completed: false,
            provider_used: provider_label.to_string(),
        };
    }

    let is_free_dialogue = step_def.phase == "dialogue" && !input.is_respeak_mode;
    let eval = evaluate_pronunciation_offline(expected, spoken, &input.school_level, provider_label);

    let word_scores: Vec<GuidedTutorWordScore> = if is_free_dialogue && spoken.split_whitespace().count() >= 3 {
        spoken
            .split_whitespace()
            .map(|w| {
                let clean = w.trim_matches(|c: char| !c.is_alphanumeric() && c != '\'');
                let ipa = lookup_ipa_hint(clean).map(|s| s.to_string());
                if clean.ends_with("s") || clean.ends_with("ed") || clean.contains("th") {
                    GuidedTutorWordScore {
                        word: w.to_string(),
                        status: "exact".to_string(),
                        ipa,
                        tip_vi: Some("Chú ý bật nhẹ âm cuối / trọng âm của từ này.".to_string()),
                    }
                } else {
                    GuidedTutorWordScore {
                        word: w.to_string(),
                        status: "exact".to_string(),
                        ipa,
                        tip_vi: None,
                    }
                }
            })
            .collect()
    } else {
        eval.word_scores
            .into_iter()
            .map(|ws| GuidedTutorWordScore {
                ipa: lookup_ipa_hint(&ws.word).map(|s| s.to_string()),
                word: ws.word,
                status: ws.status,
                tip_vi: ws.tip_vi,
            })
            .collect()
    };

    let effective_accuracy = if is_free_dialogue && spoken.split_whitespace().count() >= 4 {
        eval.accuracy_score.max(82)
    } else {
        eval.accuracy_score
    };
    let effective_fluency = if is_free_dialogue && spoken.split_whitespace().count() >= 4 {
        eval.fluency_score.max(84)
    } else {
        eval.fluency_score
    };

    let corrected_en = if effective_accuracy < 92 && !is_free_dialogue {
        Some(expected.to_string())
    } else if spoken.split_whitespace().count() <= 3 {
        Some(step_def.model_hint_en.clone())
    } else {
        None
    };

    let passed_threshold = effective_accuracy >= 78 || input.attempt_in_step >= 2 || input.is_respeak_mode;
    let should_retry = !passed_threshold;

    let (step_completed, next_step_index, session_completed) = if should_retry {
        (false, step_def.step_index, false)
    } else if let Some(nxt) = next_step_def {
        (true, nxt.step_index, false)
    } else {
        (true, step_def.step_index, true)
    };

    let (teacher_reply_en, teacher_reply_vi, next_phrase, next_ipa) = if should_retry {
        (
            format!("Nice effort! Watch the highlighted words and say it one more time: {}", expected),
            format!("Cố gắng tốt lắm! Bạn xem các từ tô màu vàng/đỏ rồi đọc chậm lại một lượt nữa cho tròn âm nhé: \"{}\"", expected),
            Some(expected.to_string()),
            Some(step_def.target_ipa.clone()),
        )
    } else if input.is_respeak_mode {
        if let Some(nxt) = next_step_def {
            (
                format!("Spot on! That sounded super natural. Let's move to Step {}: {}", nxt.step_index, nxt.teacher_prompt_en),
                format!("Chuẩn bản xứ luôn! Giờ mình sang Bước {} — {}: {}", nxt.step_index, nxt.title_vi, nxt.teacher_prompt_vi),
                Some(nxt.target_phrase_en.clone()),
                Some(nxt.target_ipa.clone()),
            )
        } else {
            (
                "Bravo! You nailed the native version and completed this entire guided session!".to_string(),
                "Xuất sắc! Bạn đã nói chuẩn câu bản xứ và hoàn thành trọn vẹn lộ trình buổi học hôm nay!".to_string(),
                None,
                None,
            )
        }
    } else if let Some(nxt) = next_step_def {
        (
            format!("Well done! Look at the Native Upgrade card if you'd like to re-speak it, or let's continue to Step {}: {}", nxt.step_index, nxt.teacher_prompt_en),
            format!("Làm tốt lắm! Bạn có thể bấm 'Nói lại câu bản xứ' để luyện nâng cấp, hoặc tiếp tục Bước {}: {}", nxt.step_index, nxt.teacher_prompt_vi),
            Some(nxt.target_phrase_en.clone()),
            Some(nxt.target_ipa.clone()),
        )
    } else {
        (
            "Fantastic work! You finished all 4 steps—try repeating the native polish line once or wrap up to claim your XP!".to_string(),
            "Tuyệt vời! Bạn đã đi qua đủ 4 chặng. Hãy nói lại câu chuẩn bản xứ một lần nữa hoặc bấm Hoàn thành để nhận XP!".to_string(),
            None,
            None,
        )
    };

    GuidedTutorTurnResponse {
        transcript: spoken.to_string(),
        accuracy_score: effective_accuracy,
        fluency_score: effective_fluency,
        word_scores,
        pronunciation_tips_vi: eval.vietnamese_tips,
        corrected_en,
        native_upgrade_en: step_def.native_upgrade_en.clone(),
        native_why_vi: step_def.native_why_vi.clone(),
        teacher_reply_en,
        teacher_reply_vi,
        next_target_phrase_en: next_phrase,
        next_target_ipa: next_ipa,
        should_retry,
        step_completed,
        next_step_index,
        session_completed,
        provider_used: provider_label.to_string(),
    }
}

pub fn parse_guided_tutor_json(
    val: &Value,
    fallback: GuidedTutorTurnResponse,
    current_step: &GuidedTutorStep,
    next_step: Option<&GuidedTutorStep>,
    provider_used: &str,
) -> GuidedTutorTurnResponse {
    let transcript = val["transcript"]
        .as_str()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| fallback.transcript.clone());

    let accuracy_score = val["accuracyScore"]
        .as_i64()
        .map(|n| n.clamp(0, 100) as i32)
        .unwrap_or(fallback.accuracy_score);

    let fluency_score = val["fluencyScore"]
        .as_i64()
        .map(|n| n.clamp(0, 100) as i32)
        .unwrap_or(fallback.fluency_score);

    let word_scores: Vec<GuidedTutorWordScore> = val["wordScores"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|item| {
                    let word = item["word"].as_str()?.trim().to_string();
                    if word.is_empty() {
                        return None;
                    }
                    let status_raw = item["status"].as_str().unwrap_or("exact");
                    let status = match status_raw {
                        "exact" | "close" | "missing" | "stress_issue" => status_raw.to_string(),
                        _ => "close".to_string(),
                    };
                    Some(GuidedTutorWordScore {
                        ipa: item["ipa"]
                            .as_str()
                            .map(|s| s.trim().to_string())
                            .filter(|s| !s.is_empty())
                            .or_else(|| lookup_ipa_hint(&word).map(|s| s.to_string())),
                        word,
                        status,
                        tip_vi: item["tipVi"]
                            .as_str()
                            .map(|s| s.trim().to_string())
                            .filter(|s| !s.is_empty()),
                    })
                })
                .collect()
        })
        .filter(|v: &Vec<GuidedTutorWordScore>| !v.is_empty())
        .unwrap_or(fallback.word_scores);

    let pronunciation_tips_vi: Vec<String> = val["pronunciationTipsVi"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str().map(|s| s.trim().to_string()))
                .filter(|s| !s.is_empty())
                .collect()
        })
        .filter(|v: &Vec<String>| !v.is_empty())
        .unwrap_or(fallback.pronunciation_tips_vi);

    let corrected_en = val["correctedEn"]
        .as_str()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("null"))
        .or(fallback.corrected_en);

    let native_upgrade_en = val["nativeUpgradeEn"]
        .as_str()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or(fallback.native_upgrade_en);

    let native_why_vi = val["nativeWhyVi"]
        .as_str()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or(fallback.native_why_vi);

    let teacher_reply_en = val["teacherReplyEn"]
        .as_str()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or(fallback.teacher_reply_en);

    let teacher_reply_vi = val["teacherReplyVi"]
        .as_str()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or(fallback.teacher_reply_vi);

    let should_retry = val["shouldRetry"].as_bool().unwrap_or(fallback.should_retry);

    let (step_completed, next_step_index, session_completed, next_target_phrase_en, next_target_ipa) =
        if should_retry {
            (
                false,
                current_step.step_index,
                false,
                Some(current_step.target_phrase_en.clone()),
                Some(current_step.target_ipa.clone()),
            )
        } else if let Some(nxt) = next_step {
            (
                true,
                nxt.step_index,
                false,
                Some(nxt.target_phrase_en.clone()),
                Some(nxt.target_ipa.clone()),
            )
        } else {
            (true, current_step.step_index, true, None, None)
        };

    GuidedTutorTurnResponse {
        transcript,
        accuracy_score,
        fluency_score,
        word_scores,
        pronunciation_tips_vi,
        corrected_en,
        native_upgrade_en,
        native_why_vi,
        teacher_reply_en,
        teacher_reply_vi,
        next_target_phrase_en,
        next_target_ipa,
        should_retry,
        step_completed,
        next_step_index,
        session_completed,
        provider_used: provider_used.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn guided_tutor_has_15_tracks_across_3_levels_with_4_steps_each() {
        let all = list_all_guided_tutor_tracks();
        assert_eq!(all.len(), 15);
        for level in ["cap1", "cap2", "cap3"] {
            let subset = list_guided_tutor_tracks(level);
            assert_eq!(subset.len(), 5);
            for t in subset {
                assert_eq!(t.steps.len(), 4);
                assert_eq!(t.steps[0].phase, "warmup");
                assert_eq!(t.steps[1].phase, "drill");
                assert_eq!(t.steps[2].phase, "dialogue");
                assert_eq!(t.steps[3].phase, "polish");
            }
        }
    }

    #[test]
    fn custom_guided_track_enforces_child_safety() {
        let blocked = build_custom_guided_track("cap1", "talk about heroin and cocaine");
        assert!(blocked.is_err());

        let allowed = build_custom_guided_track("cap2", "School Science Fair");
        assert!(allowed.is_ok());
        let tr = allowed.unwrap();
        assert_eq!(tr.steps.len(), 4);
    }

    #[test]
    fn offline_guided_turn_evaluates_words_and_state_transitions() {
        let tracks = list_guided_tutor_tracks("cap1");
        let t = &tracks[0];
        let step1 = &t.steps[0];
        let step2 = &t.steps[1];

        let poor_turn = evaluate_guided_tutor_turn_offline(
            &GuidedTutorTurnInput {
                session_id: "s1".into(),
                profile_id: "p1".into(),
                school_level: "cap1".into(),
                track_id: t.id.clone(),
                step_index: 1,
                attempt_in_step: 1,
                is_respeak_mode: false,
                expected_phrase_en: step1.target_phrase_en.clone(),
                user_message: "hello".into(),
                audio_base64: None,
                audio_mime_type: None,
            },
            step1,
            Some(step2),
            "offline",
        );
        assert!(poor_turn.should_retry);
        assert!(!poor_turn.step_completed);
        assert_eq!(poor_turn.next_step_index, 1);

        let good_turn = evaluate_guided_tutor_turn_offline(
            &GuidedTutorTurnInput {
                session_id: "s1".into(),
                profile_id: "p1".into(),
                school_level: "cap1".into(),
                track_id: t.id.clone(),
                step_index: 1,
                attempt_in_step: 1,
                is_respeak_mode: false,
                expected_phrase_en: step1.target_phrase_en.clone(),
                user_message: step1.target_phrase_en.clone(),
                audio_base64: None,
                audio_mime_type: None,
            },
            step1,
            Some(step2),
            "offline",
        );
        assert!(!good_turn.should_retry);
        assert!(good_turn.step_completed);
        assert_eq!(good_turn.next_step_index, 2);
        assert!(good_turn.word_scores.iter().all(|w| w.status == "exact"));
    }

    #[test]
    fn parses_four_layer_guided_tutor_json() {
        let t = &list_guided_tutor_tracks("cap3")[0];
        let fallback = evaluate_guided_tutor_turn_offline(
            &GuidedTutorTurnInput {
                session_id: "s1".into(),
                profile_id: "p1".into(),
                school_level: "cap3".into(),
                track_id: t.id.clone(),
                step_index: 1,
                attempt_in_step: 1,
                is_respeak_mode: false,
                expected_phrase_en: t.steps[0].target_phrase_en.clone(),
                user_message: "I am high school student passionate about technology".into(),
                audio_base64: None,
                audio_mime_type: None,
            },
            &t.steps[0],
            Some(&t.steps[1]),
            "gemini",
        );

        let val = json!({
            "transcript": "I am high school student passionate about technology",
            "accuracyScore": 86,
            "fluencyScore": 84,
            "wordScores": [
                { "word": "passionate", "status": "stress_issue", "ipa": "/ˈpæʃənət/", "tipVi": "Nhấn âm đầu PA-shuh-nət." }
            ],
            "pronunciationTipsVi": ["Nhấn rõ trọng âm ở 'passionate' và thêm 'a' trước 'high school student'."],
            "correctedEn": "I'm a high school student passionate about technology.",
            "nativeUpgradeEn": "I'm a high school junior with a strong passion for tech-driven projects.",
            "nativeWhyVi": "Cách dùng 'with a strong passion for' chuyên nghiệp và tự nhiên khi phỏng vấn.",
            "teacherReplyEn": "Great energy! Watch the article 'a' and try the native version!",
            "teacherReplyVi": "Rất tự tin! Chú ý mạo từ 'a' và thử nói lại câu bản xứ nhé!",
            "shouldRetry": false
        });

        let parsed = parse_guided_tutor_json(
            &val,
            fallback,
            &t.steps[0],
            Some(&t.steps[1]),
            "gemini-voice:gemini-2.5-flash",
        );
        assert_eq!(parsed.accuracy_score, 86);
        assert_eq!(parsed.word_scores[0].status, "stress_issue");
        assert_eq!(
            parsed.corrected_en.as_deref(),
            Some("I'm a high school student passionate about technology.")
        );
        assert_eq!(parsed.provider_used, "gemini-voice:gemini-2.5-flash");
    }
}
