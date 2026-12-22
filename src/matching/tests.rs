//! Compares the matches with those of the original implementation.

use super::*;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::string::String;

#[derive(Deserialize)]
struct Reference {
    password: String,
    user_inputs: Vec<String>,
    matches: Vec<ReferenceMatch>,
}

#[derive(Deserialize)]
struct ReferenceMatch {
    i: usize,
    j: usize,
    #[serde(flatten)]
    pattern: ReferencePattern,
}

#[derive(Deserialize)]
#[serde(tag = "pattern", rename_all = "lowercase")]
enum ReferencePattern {
    Dictionary {
        dictionary_name: String,
        rank: usize,
        reversed: bool,
        #[serde(default)]
        sub: BTreeMap<char, char>,
    },
    Spatial {
        graph: String,
        turns: usize,
        shifted_count: usize,
    },
    Repeat {
        base_token: String,
        repeat_count: usize,
    },
    Sequence {
        ascending: bool,
    },
    Regex {
        token: String,
    },
    Date {
        separator: String,
        year: i32,
        month: u8,
        day: u8,
    },
}

impl From<ReferenceMatch> for Match {
    fn from(m: ReferenceMatch) -> Self {
        let pattern = match m.pattern {
            ReferencePattern::Dictionary {
                dictionary_name,
                rank,
                reversed,
                sub,
            } => Pattern::Dictionary {
                dictionary: match &*dictionary_name {
                    "passwords" => Dictionary::Passwords,
                    "english_wikipedia" => Dictionary::English,
                    "female_names" => Dictionary::FemaleNames,
                    "male_names" => Dictionary::MaleNames,
                    "surnames" => Dictionary::Surnames,
                    "us_tv_and_film" => Dictionary::UsTvAndFilm,
                    "user_inputs" => Dictionary::UserInputs,
                    name => panic!("unknown dictionary {name}"),
                },
                rank,
                reversed,
                substitutions: sub.into_iter().collect(),
            },
            ReferencePattern::Spatial {
                graph,
                turns,
                shifted_count,
            } => Pattern::Spatial {
                keyboard: match &*graph {
                    "qwerty" => Keyboard::Qwerty,
                    "dvorak" => Keyboard::Dvorak,
                    "keypad" => Keyboard::Keypad,
                    "mac_keypad" => Keyboard::MacKeypad,
                    name => panic!("unknown keyboard {name}"),
                },
                turns,
                shifted_count,
            },
            ReferencePattern::Repeat {
                base_token,
                repeat_count,
            } => Pattern::Repeat {
                base_len: base_token.chars().count(),
                count: repeat_count,
            },
            ReferencePattern::Sequence { ascending } => Pattern::Sequence { ascending },
            ReferencePattern::Regex { token } => Pattern::RecentYear {
                year: token.parse().unwrap(),
            },
            ReferencePattern::Date {
                separator,
                year,
                month,
                day,
            } => Pattern::Date {
                separator: separator.chars().next(),
                year,
                month,
                day,
            },
        };
        Match {
            start: m.i,
            end: m.j + 1,
            pattern,
        }
    }
}

/// `reference/generate.js` uses this year.
const REFERENCE_YEAR: i32 = 2026;

#[test]
fn matches_are_the_same_as_the_reference() {
    let results = include_str!("../../tests/fixtures/results.jsonl");
    for line in results.lines() {
        let reference: Reference = serde_json::from_str(line).unwrap();
        let mut expected: Vec<Match> = Vec::new();
        for m in reference.matches.into_iter().map(Match::from) {
            // the original can find the same l33t word several times
            if !expected.contains(&m) {
                expected.push(m);
            }
        }

        let password: Vec<char> = reference.password.chars().collect();
        let user_inputs: Vec<&str> = reference.user_inputs.iter().map(|s| &**s).collect();
        let actual = find_matches(&password, &UserInputs::new(&user_inputs), REFERENCE_YEAR);

        let missing: Vec<_> = expected.iter().filter(|m| !actual.contains(m)).collect();
        let unexpected: Vec<_> = actual.iter().filter(|m| !expected.contains(m)).collect();
        assert!(
            missing.is_empty() && unexpected.is_empty(),
            "{:?}\nmissing: {missing:#?}\nunexpected: {unexpected:#?}",
            reference.password
        );
        assert_eq!(actual, expected, "order of {:?}", reference.password);
    }
}
