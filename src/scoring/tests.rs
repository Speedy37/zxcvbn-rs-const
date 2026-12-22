//! Compares the estimates with those of the original implementation.

use super::*;
use serde::Deserialize;
use std::string::String;

#[derive(Deserialize)]
struct Reference {
    password: String,
    user_inputs: Vec<String>,
    guesses: f64,
    score: u8,
    sequence: Vec<ReferencePart>,
}

#[derive(Deserialize)]
struct ReferencePart {
    pattern: String,
    i: usize,
    j: usize,
    guesses: f64,
}

/// `reference/generate.js` uses this year.
const REFERENCE_YEAR: i32 = 2026;

/// Equal but for the rounding of the last digits.
fn is_close(a: f64, b: f64) -> bool {
    (a - b).abs() <= b.abs() * 1e-12
}

fn name(pattern: &Pattern) -> &'static str {
    match pattern {
        Pattern::BruteForce => "bruteforce",
        Pattern::Dictionary { .. } => "dictionary",
        Pattern::Spatial { .. } => "spatial",
        Pattern::Repeat { .. } => "repeat",
        Pattern::Sequence { .. } => "sequence",
        Pattern::RecentYear { .. } => "regex",
        Pattern::Date { .. } => "date",
    }
}

#[test]
fn estimates_are_the_same_as_the_reference() {
    let results = include_str!("../../tests/fixtures/results.jsonl");
    for line in results.lines() {
        let reference: Reference = serde_json::from_str(line).unwrap();
        let password: Vec<char> = reference.password.chars().collect();
        let user_inputs: Vec<&str> = reference.user_inputs.iter().map(|s| &**s).collect();
        let actual = estimate(&password, &UserInputs::new(&user_inputs), REFERENCE_YEAR);

        let actual_parts: Vec<_> = actual
            .parts
            .iter()
            .map(|p| {
                (
                    name(&p.found.pattern),
                    p.found.start,
                    p.found.end,
                    p.guesses,
                )
            })
            .collect();
        let expected_parts: Vec<_> = reference
            .sequence
            .iter()
            .map(|p| (&*p.pattern, p.i, p.j + 1, p.guesses))
            .collect();
        let same_parts = actual_parts.len() == expected_parts.len()
            && actual_parts
                .iter()
                .zip(&expected_parts)
                .all(|(a, e)| (a.0, a.1, a.2) == (e.0, e.1, e.2) && is_close(a.3, e.3));
        assert!(
            same_parts && is_close(actual.guesses, reference.guesses),
            "{:?}\nactual:   {} {actual_parts:?}\nexpected: {} {expected_parts:?}",
            reference.password,
            actual.guesses,
            reference.guesses
        );
        assert_eq!(
            Score::from_guesses(actual.guesses) as u8,
            reference.score,
            "{:?}",
            reference.password
        );
    }
}
