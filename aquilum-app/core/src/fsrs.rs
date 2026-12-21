//! FSRS scheduling for Markdown flashcard notes (E7).
//!
//! Cards remain ordinary notes: the scheduler reads and writes plain
//! frontmatter fields (`due`, `state`, `stability`, `difficulty`, `reps`,
//! `lapses`, `last_review`) and leaves the body untouched.

use crate::frontmatter;
use crate::search::fields::note_fields;
use crate::search::note_date::{days_from_civil, days_in_month, to_civil_at};
use std::fmt;

/// FSRS-4.5 default weights.
const W: [f64; 19] = [
    0.4072, 1.1829, 3.1262, 15.4722, 7.2102, 0.5316, 1.0651, 0.0234, 1.616, 0.1544, 1.0, 1.9395,
    0.11, 0.296, 2.2698, 0.2315, 2.9898, 0.51655, 0.6621,
];
const TARGET_RETENTION: f64 = 0.9;
const MAX_INTERVAL: i64 = 3650;
const DAY_NANOS: i64 = 86_400 * 1_000_000_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rating {
    Again,
    Hard,
    Good,
    Easy,
}

impl Rating {
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "again" | "1" => Some(Rating::Again),
            "hard" | "2" => Some(Rating::Hard),
            "good" | "3" => Some(Rating::Good),
            "easy" | "4" => Some(Rating::Easy),
            _ => None,
        }
    }

    fn grade(self) -> usize {
        match self {
            Rating::Again => 1,
            Rating::Hard => 2,
            Rating::Good => 3,
            Rating::Easy => 4,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CardState {
    #[default]
    New,
    Learning,
    Review,
    Relearning,
}

impl CardState {
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "new" | "" => Some(CardState::New),
            "learning" => Some(CardState::Learning),
            "review" => Some(CardState::Review),
            "relearning" => Some(CardState::Relearning),
            _ => None,
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            CardState::New => "new",
            CardState::Learning => "learning",
            CardState::Review => "review",
            CardState::Relearning => "relearning",
        }
    }
}

impl fmt::Display for CardState {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.key())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Card {
    pub due: Option<String>,
    pub state: CardState,
    pub stability: f64,
    pub difficulty: f64,
    pub reps: u32,
    pub lapses: u32,
    pub last_review: Option<String>,
}

impl Default for Card {
    fn default() -> Self {
        Card {
            due: None,
            state: CardState::New,
            stability: 0.0,
            difficulty: 5.0,
            reps: 0,
            lapses: 0,
            last_review: None,
        }
    }
}

/// Whether a note's frontmatter marks it as a flashcard.
pub fn is_card(text: &str) -> bool {
    let fields = note_fields(text);
    let scalar = |names: &[&str]| {
        fields
            .iter()
            .find(|field| {
                names
                    .iter()
                    .any(|name| field.key.eq_ignore_ascii_case(name))
            })
            .map(|field| field.text.trim().to_owned())
    };
    let flag = scalar(&["fsrs", "card", "flashcard"]).unwrap_or_default();
    if matches!(
        flag.to_ascii_lowercase().as_str(),
        "true" | "yes" | "1" | "on"
    ) {
        return true;
    }
    let kind = scalar(&["type", "kind"]).unwrap_or_default();
    if matches!(kind.to_ascii_lowercase().as_str(), "card" | "flashcard") {
        return true;
    }
    scalar(&["deck"]).is_some_and(|deck| !deck.trim().is_empty())
}

fn field(fields: &[crate::search::fields::Field], names: &[&str]) -> String {
    names
        .iter()
        .find_map(|name| {
            fields
                .iter()
                .find(|field| field.key.eq_ignore_ascii_case(name))
        })
        .map(|field| field.text.trim().to_owned())
        .unwrap_or_default()
}

/// Read the scheduling fields from a note's frontmatter.
pub fn parse_card(text: &str) -> Card {
    let fields = note_fields(text);
    let reps = field(&fields, &["reps", "reviews"])
        .parse::<u32>()
        .unwrap_or(0);
    let fallback = if reps > 0 {
        CardState::Review
    } else {
        CardState::New
    };
    let state_text = field(&fields, &["state", "fsrs_state"]);
    let state = if state_text.is_empty() {
        fallback
    } else {
        CardState::parse(&state_text).unwrap_or(fallback)
    };
    let due = Some(field(&fields, &["due", "next_review"])).filter(|due| !due.is_empty());
    let last_review =
        Some(field(&fields, &["last_review", "reviewed"])).filter(|last| !last.is_empty());
    Card {
        due,
        state,
        stability: field(&fields, &["stability"])
            .parse::<f64>()
            .unwrap_or(0.0)
            .max(0.0),
        difficulty: field(&fields, &["difficulty"])
            .parse::<f64>()
            .unwrap_or(5.0)
            .clamp(1.0, 10.0),
        reps,
        lapses: field(&fields, &["lapses"]).parse::<u32>().unwrap_or(0),
        last_review,
    }
}

fn parse_date(value: &str) -> Option<(i64, i64, i64)> {
    let text = value.trim().get(..10)?;
    let mut parts = text.split('-');
    let year = parts.next()?.parse::<i64>().ok()?;
    let month = parts.next()?.parse::<i64>().ok()?;
    let day = parts.next()?.parse::<i64>().ok()?;
    if !(1..=12).contains(&month) || day < 1 || day > days_in_month(year, month) {
        return None;
    }
    Some((year, month, day))
}

fn day_number(value: &str) -> Option<i64> {
    let (year, month, day) = parse_date(value)?;
    Some(days_from_civil(year, month, day))
}

fn add_days(date: &str, offset: i64) -> String {
    let days = day_number(date).unwrap_or(0).saturating_add(offset);
    let (year, month, day, _) = to_civil_at(days.saturating_mul(DAY_NANOS), 0);
    format!("{year:04}-{month:02}-{day:02}")
}

fn retrievability(elapsed_days: f64, stability: f64) -> f64 {
    if stability <= 0.0 {
        return 0.0;
    }
    let decay = -W[18];
    let factor = 0.9_f64.powf(1.0 / decay) - 1.0;
    (1.0 + factor * elapsed_days.max(0.0) / stability).powf(decay)
}

fn initial_difficulty(rating: Rating) -> f64 {
    (W[4] - (rating.grade() as f64 - 3.0) * W[5]).clamp(1.0, 10.0)
}

fn next_difficulty(difficulty: f64, rating: Rating) -> f64 {
    let delta = difficulty - (rating.grade() as f64 - 3.0) * W[6];
    (W[7] * initial_difficulty(Rating::Easy) + (1.0 - W[7]) * delta).clamp(1.0, 10.0)
}

fn recall_stability(difficulty: f64, stability: f64, retrievability: f64, rating: Rating) -> f64 {
    let hard = if rating == Rating::Hard { W[15] } else { 1.0 };
    let easy = if rating == Rating::Easy { W[16] } else { 1.0 };
    let growth = 1.0
        + W[8].exp()
            * (11.0 - difficulty)
            * stability.max(0.1).powf(-W[9])
            * (((1.0 - retrievability) * W[10]).exp() - 1.0)
            * hard
            * easy;
    (stability * growth).clamp(0.1, MAX_INTERVAL as f64)
}

fn forget_stability(difficulty: f64, stability: f64, retrievability: f64) -> f64 {
    let next = W[11]
        * difficulty.max(1.0).powf(-W[12])
        * ((stability + 1.0).powf(W[13]) - 1.0)
        * (((1.0 - retrievability) * W[14]).exp());
    next.clamp(0.1, MAX_INTERVAL as f64)
}

fn interval_days(stability: f64) -> i64 {
    let decay = -W[18];
    let factor = 0.9_f64.powf(1.0 / decay) - 1.0;
    let days = (stability / factor * (TARGET_RETENTION.powf(1.0 / decay) - 1.0)).round();
    if days.is_finite() {
        (days as i64).clamp(1, MAX_INTERVAL)
    } else {
        1
    }
}

/// Apply one review grade to a card on the local `today` date.
pub fn schedule(card: &Card, rating: Rating, today: &str) -> Card {
    let new_card = card.state == CardState::New || card.reps == 0;
    if new_card {
        let stability = W[rating.grade() - 1].clamp(0.1, MAX_INTERVAL as f64);
        let difficulty = initial_difficulty(rating);
        let state = if rating == Rating::Again {
            CardState::Learning
        } else {
            CardState::Review
        };
        let offset = if rating == Rating::Again {
            0
        } else {
            interval_days(stability)
        };
        return Card {
            due: Some(add_days(today, offset)),
            state,
            stability,
            difficulty,
            reps: card.reps.saturating_add(1),
            lapses: card.lapses,
            last_review: Some(today.to_owned()),
        };
    }

    let elapsed = card
        .last_review
        .as_deref()
        .and_then(day_number)
        .and_then(|last| day_number(today).map(|today| (today - last).max(0) as f64))
        .unwrap_or(0.0);
    let stability = if card.stability > 0.0 {
        card.stability
    } else {
        W[rating.grade() - 1]
    };
    let r = retrievability(elapsed, stability);
    let difficulty = next_difficulty(card.difficulty, rating);
    if rating == Rating::Again {
        let next_stability = forget_stability(difficulty, stability, r);
        Card {
            due: Some(add_days(today, 0)),
            state: CardState::Relearning,
            stability: next_stability,
            difficulty,
            reps: card.reps.saturating_add(1),
            lapses: card.lapses.saturating_add(1),
            last_review: Some(today.to_owned()),
        }
    } else {
        let next_stability = recall_stability(difficulty, stability, r, rating);
        Card {
            due: Some(add_days(today, interval_days(next_stability))),
            state: CardState::Review,
            stability: next_stability,
            difficulty,
            reps: card.reps.saturating_add(1),
            lapses: card.lapses,
            last_review: Some(today.to_owned()),
        }
    }
}

/// Review a Markdown card note and return the updated text with frontmatter
/// scheduling fields rewritten in place. Body text and other fields stay
/// untouched.
pub fn review_document(text: &str, rating: Rating, today: &str) -> Result<String, String> {
    if parse_date(today).is_none() {
        return Err(format!("invalid review date: {today}"));
    }
    if !is_card(text) {
        return Err("note is not a flashcard (missing fsrs/card/deck frontmatter)".to_owned());
    }
    let card = parse_card(text);
    let next = schedule(&card, rating, today);
    let updates = [
        ("due", next.due.clone().unwrap_or_else(|| today.to_owned())),
        ("state", next.state.key().to_owned()),
        ("stability", format!("{:.2}", next.stability)),
        ("difficulty", format!("{:.2}", next.difficulty)),
        ("reps", next.reps.to_string()),
        ("lapses", next.lapses.to_string()),
        ("last_review", today.to_owned()),
    ];
    let Some((range, insert)) = frontmatter::set(text, &updates) else {
        return Err("card note needs YAML frontmatter".to_owned());
    };
    Ok(format!(
        "{}{insert}{}",
        &text[..range.start],
        &text[range.end..]
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    const CARD: &str =
        "---\nfsrs: true\ndeck: Spanish\nfront: \"go\"\nback: \"went\"\n---\n\nBody stays.\n";

    #[test]
    fn ratings_and_states_parse() {
        assert_eq!(Rating::parse("Again"), Some(Rating::Again));
        assert_eq!(Rating::parse(" 3 "), Some(Rating::Good));
        assert_eq!(Rating::parse("easy"), Some(Rating::Easy));
        assert_eq!(Rating::parse("bad"), None);
        assert_eq!(CardState::parse("RELEARNING"), Some(CardState::Relearning));
        assert_eq!(CardState::parse(""), Some(CardState::New));
        assert_eq!(CardState::parse("other"), None);
    }

    #[test]
    fn a_new_card_is_scheduled_by_grade_and_dates_advance() {
        let card = Card::default();
        let again = schedule(&card, Rating::Again, "2026-12-21");
        assert_eq!(again.state, CardState::Learning);
        assert_eq!(again.reps, 1);
        assert_eq!(again.due.as_deref(), Some("2026-12-21"));
        assert_eq!(again.last_review.as_deref(), Some("2026-12-21"));

        let hard = schedule(&card, Rating::Hard, "2026-12-21");
        let good = schedule(&card, Rating::Good, "2026-12-21");
        let easy = schedule(&card, Rating::Easy, "2026-12-21");
        assert_eq!(hard.state, CardState::Review);
        assert!(hard.stability < good.stability && good.stability < easy.stability);
        assert!(good.due.as_deref().unwrap() > "2026-12-21");
        assert!(hard.due.as_deref().unwrap() <= good.due.as_deref().unwrap());
        assert!(easy.due.as_deref().unwrap() >= good.due.as_deref().unwrap());
        assert!(hard.difficulty > good.difficulty && good.difficulty > easy.difficulty);
    }

    #[test]
    fn reviewing_after_delay_uses_retrievability_and_again_lapses() {
        let mut card = schedule(&Card::default(), Rating::Good, "2026-12-21");
        card.due = Some("2026-12-24".into());
        let good = schedule(&card, Rating::Good, "2026-12-25");
        assert_eq!(good.state, CardState::Review);
        assert_eq!(good.reps, 2);
        assert_eq!(good.lapses, 0);
        assert!(good.stability > 0.1);
        assert!(good.due.as_deref().unwrap() > "2026-12-25");

        let again = schedule(&card, Rating::Again, "2026-12-25");
        assert_eq!(again.state, CardState::Relearning);
        assert_eq!(again.lapses, 1);
        assert_eq!(again.due.as_deref(), Some("2026-12-25"));
        assert!(again.stability < good.stability);
    }

    #[test]
    fn review_document_rewrites_only_schedule_fields() {
        let updated = review_document(CARD, Rating::Good, "2026-12-21").unwrap();
        assert!(updated.contains("fsrs: true\ndeck: Spanish\nfront: \"go\"\nback: \"went\"\n"));
        assert!(updated.contains("due: 2026-12-"));
        assert!(updated.contains("state: review"));
        assert!(updated.contains("reps: 1"));
        assert!(updated.contains("lapses: 0"));
        assert!(updated.contains("last_review: 2026-12-21"));
        assert!(updated.ends_with("\n\nBody stays.\n"), "{updated}");
        let card = parse_card(&updated);
        assert_eq!(card.reps, 1);
        assert!(card.difficulty >= 1.0 && card.difficulty <= 10.0);
        assert!(review_document("plain note", Rating::Good, "2026-12-21").is_err());
        assert!(review_document(CARD, Rating::Good, "bad-date").is_err());
        assert!(is_card(CARD));
        assert!(!is_card("---\ntitle: Note\n---\nbody"));
        assert!(is_card("---\ndeck: Math\n---\n"));
    }

    #[test]
    fn alias_fields_and_missing_state_keep_review_history() {
        let legacy =
            "---\ncard: true\nreviews: 2\nnext_review: 2026-12-20\nreviewed: 2026-12-18\nstability: 3\n---\nBody\n";
        let card = parse_card(legacy);
        assert_eq!(card.reps, 2);
        assert_eq!(card.state, CardState::Review);
        assert_eq!(card.last_review.as_deref(), Some("2026-12-18"));

        let updated = review_document(legacy, Rating::Good, "2026-12-21").unwrap();
        assert!(updated.contains("reps: 3"), "{updated}");
        assert!(updated.contains("state: review"), "{updated}");
        let next = parse_card(&updated);
        assert_eq!(next.reps, 3);
        let due = next.due.as_deref().expect("due date");
        assert!(due > "2026-12-21", "{updated}");
        assert_ne!(next.due.as_deref(), Some("2026-12-20"));
    }
}
