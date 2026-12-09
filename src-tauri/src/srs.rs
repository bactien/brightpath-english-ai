use chrono::{DateTime, Duration, Utc};

/// Rating buttons exposed to the student during SRS review.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReviewRating {
    Again = 1,
    Hard = 3,
    Good = 4,
    Easy = 5,
}

impl ReviewRating {
    pub fn from_score(score: i32) -> Self {
        match score {
            0..=1 => ReviewRating::Again,
            2..=3 => ReviewRating::Hard,
            4 => ReviewRating::Good,
            _ => ReviewRating::Easy,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct SrsUpdate {
    pub ease_factor: f64,
    pub interval_days: i32,
    pub repetitions: i32,
    pub due_at: String,
    pub last_reviewed_at: String,
}

/// Computes the next SM-2 Spaced Repetition state for a vocabulary card.
pub fn compute_next_sm2(
    current_ease: f64,
    current_interval: i32,
    current_reps: i32,
    rating: ReviewRating,
    now: DateTime<Utc>,
) -> SrsUpdate {
    let q = rating as i32 as f64;
    let base_ease = if current_ease < 1.3 { 2.5 } else { current_ease };

    let (next_reps, next_interval) = if rating == ReviewRating::Again {
        (0, 1)
    } else {
        let reps = current_reps + 1;
        let interval = match reps {
            1 => 1,
            2 => 6,
            _ => {
                let raw = (current_interval.max(1) as f64 * base_ease).round() as i32;
                let bonus = if rating == ReviewRating::Easy { 1.3 } else { 1.0 };
                ((raw as f64) * bonus).round().max(1.0) as i32
            }
        };
        (reps, interval)
    };

    // Standard SM-2 ease factor formula clamped at 1.3
    let delta = 0.1 - (5.0 - q) * (0.08 + (5.0 - q) * 0.02);
    let next_ease = (base_ease + delta).max(1.3);

    let due = now + Duration::days(next_interval as i64);
    SrsUpdate {
        ease_factor: (next_ease * 100.0).round() / 100.0,
        interval_days: next_interval,
        repetitions: next_reps,
        due_at: due.to_rfc3339(),
        last_reviewed_at: now.to_rfc3339(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn sm2_progresses_and_resets_on_lapse() {
        let t0 = Utc.with_ymd_and_hms(2026, 12, 1, 8, 0, 0).unwrap();

        let r1 = compute_next_sm2(2.5, 0, 0, ReviewRating::Good, t0);
        assert_eq!(r1.repetitions, 1);
        assert_eq!(r1.interval_days, 1);
        assert!(r1.ease_factor >= 2.4);

        let r2 = compute_next_sm2(r1.ease_factor, r1.interval_days, r1.repetitions, ReviewRating::Good, t0);
        assert_eq!(r2.repetitions, 2);
        assert_eq!(r2.interval_days, 6);

        let r3 = compute_next_sm2(r2.ease_factor, r2.interval_days, r2.repetitions, ReviewRating::Easy, t0);
        assert_eq!(r3.repetitions, 3);
        assert!(r3.interval_days > 10);

        let lapse = compute_next_sm2(r3.ease_factor, r3.interval_days, r3.repetitions, ReviewRating::Again, t0);
        assert_eq!(lapse.repetitions, 0);
        assert_eq!(lapse.interval_days, 1);
        assert!(lapse.ease_factor >= 1.3);
    }

    #[test]
    fn sm2_clamps_ease_factor_at_minimum() {
        let t0 = Utc.with_ymd_and_hms(2026, 12, 1, 8, 0, 0).unwrap();
        let res = compute_next_sm2(1.3, 1, 1, ReviewRating::Again, t0);
        assert_eq!(res.ease_factor, 1.3);
    }
}

