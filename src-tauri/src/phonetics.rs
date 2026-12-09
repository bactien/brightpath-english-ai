use crate::models::{
    PronunciationFeedback, WordPronunciationScore, WritingCorrection, WritingCriteria,
    WritingFeedback,
};

fn tokenize_words(input: &str) -> Vec<String> {
    input
        .split(|c: char| !c.is_alphanumeric() && c != '\'')
        .map(|w| w.trim_matches('\'').to_lowercase())
        .filter(|w| !w.is_empty())
        .collect()
}

fn levenshtein(a: &str, b: &str) -> usize {
    let va: Vec<char> = a.chars().collect();
    let vb: Vec<char> = b.chars().collect();
    let mut dp = vec![vec![0usize; vb.len() + 1]; va.len() + 1];
    for i in 0..=va.len() {
        dp[i][0] = i;
    }
    for j in 0..=vb.len() {
        dp[0][j] = j;
    }
    for i in 1..=va.len() {
        for j in 1..=vb.len() {
            let cost = if va[i - 1] == vb[j - 1] { 0 } else { 1 };
            dp[i][j] = (dp[i - 1][j] + 1)
                .min(dp[i][j - 1] + 1)
                .min(dp[i - 1][j - 1] + cost);
        }
    }
    dp[va.len()][vb.len()]
}

/// Deterministic offline pronunciation & word-accuracy analyzer tailored for Vietnamese learners.
pub fn evaluate_pronunciation_offline(
    expected: &str,
    spoken: &str,
    school_level: &str,
    provider_label: &str,
) -> PronunciationFeedback {
    let exp_words = tokenize_words(expected);
    let spk_words = tokenize_words(spoken);

    if exp_words.is_empty() {
        return PronunciationFeedback {
            accuracy_score: 0,
            fluency_score: 0,
            transcript: spoken.to_string(),
            word_scores: vec![],
            vietnamese_tips: vec!["Chưa có câu mẫu để đối chiếu.".to_string()],
            encouragement_vi: "Hãy chọn một bài đọc và thử ghi âm lại nhé!".to_string(),
            provider_used: provider_label.to_string(),
        };
    }

    if spk_words.is_empty() {
        let word_scores = exp_words
            .iter()
            .map(|w| WordPronunciationScore {
                word: w.clone(),
                status: "missing".to_string(),
                tip_vi: Some("Chưa nghe rõ từ này.".to_string()),
            })
            .collect();
        return PronunciationFeedback {
            accuracy_score: 0,
            fluency_score: 0,
            transcript: spoken.to_string(),
            word_scores,
            vietnamese_tips: vec![
                "Hệ thống chưa nhận diện được giọng nói. Hãy nói to, rõ gần micro hoặc gõ lại câu bạn vừa đọc để kiểm tra.".to_string(),
            ],
            encouragement_vi: "Đừng ngại nhé, thử hít thở sâu và đọc lại một lần nữa nào!".to_string(),
            provider_used: provider_label.to_string(),
        };
    }

    let mut word_scores = Vec::with_capacity(exp_words.len());
    let mut vietnamese_tips: Vec<String> = Vec::new();
    let mut score_sum = 0.0f64;
    let mut spk_cursor = 0usize;

    for exp in &exp_words {
        // Search in a small lookahead window for alignment
        let window_end = (spk_cursor + 4).min(spk_words.len());
        let mut best_idx = None;
        let mut best_dist = usize::MAX;

        for idx in spk_cursor..window_end {
            let d = levenshtein(exp, &spk_words[idx]);
            if d < best_dist {
                best_dist = d;
                best_idx = Some(idx);
            }
            if d == 0 {
                break;
            }
        }

        // Also allow checking anywhere if nothing matched in window
        if best_dist > 2 {
            for (idx, spk) in spk_words.iter().enumerate() {
                let d = levenshtein(exp, spk);
                if d < best_dist {
                    best_dist = d;
                    best_idx = Some(idx);
                }
            }
        }

        let max_len = exp.chars().count().max(1);
        let threshold_close = if max_len <= 3 { 1 } else { (max_len / 2).max(1) };

        if best_dist == 0 {
            score_sum += 1.0;
            if let Some(idx) = best_idx {
                if idx >= spk_cursor {
                    spk_cursor = idx + 1;
                }
            }
            word_scores.push(WordPronunciationScore {
                word: exp.clone(),
                status: "exact".to_string(),
                tip_vi: None,
            });
        } else if best_dist <= threshold_close {
            score_sum += 0.65;
            let matched = best_idx.map(|i| spk_words[i].as_str()).unwrap_or("");
            let tip = diagnose_vietnamese_error(exp, matched);
            if !vietnamese_tips.contains(&tip) {
                vietnamese_tips.push(tip.clone());
            }
            if let Some(idx) = best_idx {
                if idx >= spk_cursor {
                    spk_cursor = idx + 1;
                }
            }
            word_scores.push(WordPronunciationScore {
                word: exp.clone(),
                status: "close".to_string(),
                tip_vi: Some(tip),
            });
        } else {
            word_scores.push(WordPronunciationScore {
                word: exp.clone(),
                status: "missing".to_string(),
                tip_vi: Some(format!("Cần bật rõ âm của từ '{}'.", exp)),
            });
        }
    }

    if exp_words.iter().any(|w| w.contains("th")) {
        let th_tip = "Lưu ý âm /θ/ và /ð/ (th): đặt nhẹ đầu lưỡi giữa hai hàm răng trước khi thổi hơi.".to_string();
        if !vietnamese_tips.contains(&th_tip) && score_sum < exp_words.len() as f64 {
            vietnamese_tips.push(th_tip);
        }
    }

    let accuracy = ((score_sum / exp_words.len() as f64) * 100.0).round().clamp(0.0, 100.0) as i32;
    let length_ratio = (spk_words.len() as f64 / exp_words.len() as f64).min(1.0);
    let fluency = ((accuracy as f64 * 0.75) + (length_ratio * 25.0)).round().clamp(0.0, 100.0) as i32;

    if vietnamese_tips.is_empty() {
        vietnamese_tips.push("Phát âm rất tốt! Giữ vững nhịp điệu tự nhiên và chú ý nối âm nhẹ ở các cụm quen thuộc.".to_string());
    }

    let encouragement_vi = match (accuracy, school_level) {
        (85..=100, "cap1") => "Xuất sắc quá! Giọng tiếng Anh của con nghe rất chuẩn và tự tin! 🌟".to_string(),
        (85..=100, _) => "Rất ấn tượng! Độ chính xác và độ trôi chảy của bạn đạt mức tốt.".to_string(),
        (60..=84, "cap1") => "Khá lắm! Con chỉ cần bật rõ thêm vài âm cuối nữa là tròn trịa ngay!".to_string(),
        (60..=84, _) => "Khá tốt! Hãy tập trung vào các từ được tô vàng/đỏ để cải thiện âm cuối và trọng âm.".to_string(),
        (_, "cap1") => "Cố lên nào! Nghe lại giọng mẫu chậm 0.75x rồi đọc từng cụm ngắn theo nhé!".to_string(),
        _ => "Bạn đã bắt đầu tốt rồi. Hãy nghe mẫu chế độ Shadowing chậm rồi lặp lại từng cụm để tăng độ chính xác.".to_string(),
    };

    PronunciationFeedback {
        accuracy_score: accuracy,
        fluency_score: fluency,
        transcript: spoken.to_string(),
        word_scores,
        vietnamese_tips,
        encouragement_vi,
        provider_used: provider_label.to_string(),
    }
}

fn diagnose_vietnamese_error(expected: &str, spoken: &str) -> String {
    if expected.ends_with('s') && !spoken.ends_with('s') && expected.trim_end_matches('s') == spoken {
        return format!("Thiếu âm gió cuối /s/ hoặc /z/ ở từ '{}'. Người Việt rất hay bỏ quên âm đuôi này!", expected);
    }
    if expected.ends_with("ed") && !spoken.ends_with("ed") && !spoken.ends_with('d') && !spoken.ends_with('t') {
        return format!("Chú ý âm đuôi quá khứ '-ed' (/t/, /d/ hoặc /ɪd/) ở từ '{}'.", expected);
    }
    if expected.ends_with('t') || expected.ends_with('d') || expected.ends_with('k') || expected.ends_with('p') {
        return format!("Bật rõ phụ âm cuối của '{}' (nghe khác với '{}').", expected, spoken);
    }
    format!("Từ '{}' nghe gần giống '{}', hãy chú ý nguyên âm và trọng âm.", expected, spoken)
}

/// Deterministic offline writing checker when no external LLM key is configured.
pub fn evaluate_writing_offline(
    text: &str,
    school_level: &str,
    _prompt_title: &str,
) -> WritingFeedback {
    let trimmed = text.trim();
    let words: Vec<&str> = trimmed.split_whitespace().collect();
    let word_count = words.len();

    let mut corrections: Vec<WritingCorrection> = Vec::new();
    let mut improved = trimmed.to_string();

    if trimmed.is_empty() {
        return WritingFeedback {
            overall_score: 0,
            criteria: WritingCriteria {
                task_response: 0,
                coherence: 0,
                vocabulary: 0,
                grammar: 0,
            },
            summary_vi: "Bạn chưa nhập nội dung bài viết. Hãy thử viết ít nhất vài câu theo gợi ý nhé!".to_string(),
            corrections: vec![],
            paraphrased_version: String::new(),
            vocabulary_upgrades: vec![],
            provider_used: "offline-analyzer".to_string(),
        };
    }

    // Check capitalization at start
    if let Some(first) = trimmed.chars().next() {
        if first.is_lowercase() {
            let cap = first.to_uppercase().collect::<String>() + &trimmed[first.len_utf8()..];
            corrections.push(WritingCorrection {
                original: words.first().copied().unwrap_or("").to_string(),
                corrected: cap.split_whitespace().next().unwrap_or("").to_string(),
                error_type: "Capitalization".to_string(),
                explanation_vi: "Chữ cái đầu câu cần viết hoa.".to_string(),
            });
            improved = cap;
        }
    }

    // Check ending punctuation
    if !matches!(trimmed.chars().last(), Some('.' | '!' | '?')) {
        corrections.push(WritingCorrection {
            original: words.last().copied().unwrap_or("").to_string(),
            corrected: format!("{}.", words.last().copied().unwrap_or("")),
            error_type: "Punctuation".to_string(),
            explanation_vi: "Cuối câu cần có dấu chấm (.), chấm hỏi (?) hoặc chấm than (!).".to_string(),
        });
        improved.push('.');
    }

    // Common ESL patterns for Vietnamese students
    let rules: &[(&str, &str, &str, &str)] = &[
        (" i ", " I ", "Capitalization", "Đại từ nhân xưng 'I' (tôi) luôn phải viết hoa."),
        (" i'm ", " I'm ", "Capitalization", "'I'm' luôn viết hoa chữ 'I'."),
        ("he go ", "he goes ", "Subject-Verb Agreement", "Ngôi thứ 3 số ít 'he' đi với động từ thêm '-es' ở thì hiện tại đơn: 'goes'."),
        ("she go ", "she goes ", "Subject-Verb Agreement", "Ngôi thứ 3 số ít 'she' đi với động từ 'goes'."),
        ("she have ", "she has ", "Subject-Verb Agreement", "'she' dùng 'has' thay vì 'have'."),
        ("he have ", "he has ", "Subject-Verb Agreement", "'he' dùng 'has' thay vì 'have'."),
        ("there is many", "there are many", "Subject-Verb Agreement", "Danh từ số nhiều đi với 'there are' thay vì 'there is'."),
        ("a apple", "an apple", "Article", "Trước nguyên âm (a, e, i, o, u) dùng mạo từ 'an'."),
        ("a orange", "an orange", "Article", "Trước âm nguyên âm dùng mạo từ 'an'."),
        ("very good", "excellent / remarkable", "Vocabulary", "Có thể thay 'very good' bằng từ nâng cao tự nhiên hơn."),
        ("very big", "enormous / significant", "Vocabulary", "Có thể nâng cấp 'very big' để bài viết phong phú hơn."),
    ];

    let lower_padded = format!(" {} ", improved.to_lowercase());
    for (pat, rep, etype, exp) in rules {
        if lower_padded.contains(pat) {
            corrections.push(WritingCorrection {
                original: pat.trim().to_string(),
                corrected: rep.trim().to_string(),
                error_type: (*etype).to_string(),
                explanation_vi: (*exp).to_string(),
            });
            if *etype != "Vocabulary" {
                improved = replace_case_insensitive(&improved, pat.trim(), rep.trim());
            }
        }
    }

    let (target_min, target_label) = match school_level {
        "cap1" => (6usize, "6–20 từ"),
        "cap2" => (35usize, "35–90 từ"),
        _ => (90usize, "90–200 từ"),
    };

    let length_ratio = (word_count as f64 / target_min as f64).min(1.0);
    let task_response = (45.0 + length_ratio * 50.0).round() as i32;
    let grammar_penalty = (corrections.iter().filter(|c| c.error_type != "Vocabulary").count() as i32) * 8;
    let grammar = (92 - grammar_penalty).clamp(40, 96);
    let unique_words: std::collections::HashSet<String> = words.iter().map(|w| w.to_lowercase()).collect();
    let lexical_diversity = unique_words.len() as f64 / (word_count.max(1) as f64);
    let vocabulary = (55.0 + lexical_diversity * 38.0).round().clamp(45.0, 95.0) as i32;
    let sentence_count = trimmed.split(['.', '!', '?']).filter(|s| !s.trim().is_empty()).count();
    let coherence = if sentence_count >= 3 { 84 } else if sentence_count == 2 { 74 } else { 62 };
    let overall_score = ((task_response + grammar + vocabulary + coherence) as f64 / 4.0).round() as i32;

    let upgrades = match school_level {
        "cap1" => vec![
            "like -> love / enjoy (thích hơn)".to_string(),
            "big -> huge (to lớn)".to_string(),
            "happy -> cheerful / excited (vui vẻ)".to_string(),
        ],
        "cap2" => vec![
            "good -> beneficial / helpful (có ích)".to_string(),
            "important -> essential (thiết yếu)".to_string(),
            "because -> since / as (bởi vì - nối câu hay hơn)".to_string(),
        ],
        _ => vec![
            "good -> advantageous / compelling (thuyết phục, có lợi)".to_string(),
            "a lot of -> a wide range of / numerous (đa dạng, nhiều)".to_string(),
            "in my opinion -> from my perspective / I firmly believe that".to_string(),
        ],
    };

    let summary_vi = format!(
        "Bài viết dài {} từ (khuyến nghị cho cấp học này: {}). Chế độ Offline đã kiểm tra ngữ pháp cơ bản và độ đa dạng từ vựng; hãy nhập Gemini/OpenAI Key hoặc kết nối Ollama trong Cài đặt để nhận phân tích AI chuyên sâu theo ngữ cảnh!",
        word_count, target_label
    );

    WritingFeedback {
        overall_score,
        criteria: WritingCriteria {
            task_response,
            coherence,
            vocabulary,
            grammar,
        },
        summary_vi,
        corrections,
        paraphrased_version: improved,
        vocabulary_upgrades: upgrades,
        provider_used: "offline-analyzer".to_string(),
    }
}

fn replace_case_insensitive(source: &str, needle: &str, replacement: &str) -> String {
    let lower_src = source.to_lowercase();
    let lower_needle = needle.to_lowercase();
    if let Some(pos) = lower_src.find(&lower_needle) {
        let mut out = String::with_capacity(source.len() + replacement.len());
        out.push_str(&source[..pos]);
        out.push_str(replacement);
        out.push_str(&source[pos + needle.len()..]);
        out
    } else {
        source.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_missing_final_s_for_vietnamese_learners() {
        let fb = evaluate_pronunciation_offline(
            "She likes apples and bananas",
            "She like apple and banana",
            "cap1",
            "offline",
        );
        assert!(fb.accuracy_score < 95);
        assert!(fb.vietnamese_tips.iter().any(|t| t.contains("/s/")));
    }

    #[test]
    fn perfect_pronunciation_scores_100() {
        let fb = evaluate_pronunciation_offline(
            "Good morning teacher!",
            "good morning teacher",
            "cap1",
            "offline",
        );
        assert_eq!(fb.accuracy_score, 100);
        assert_eq!(fb.fluency_score, 100);
    }

    #[test]
    fn offline_writing_catches_basic_grammar_and_punctuation() {
        let fb = evaluate_writing_offline(
            "yesterday i go to school and he have a apple",
            "cap2",
            "My school day",
        );
        assert!(fb.corrections.iter().any(|c| c.error_type == "Capitalization"));
        assert!(fb.corrections.iter().any(|c| c.error_type == "Punctuation"));
        assert!(fb.corrections.iter().any(|c| c.error_type == "Article"));
    }
}

