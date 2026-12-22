//! Finds the predictable patterns of a password.

mod date;
mod dictionary;
mod leet;
mod recent_year;
mod repeat;
mod sequence;
mod spatial;

pub(crate) use dictionary::{UserInputs, to_lowercase};

use crate::dictionary::Dictionary;
use crate::keyboard::Keyboard;
use alloc::vec::Vec;

/// A predictable part of a password.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Match {
    /// Index of the first character.
    pub(crate) start: usize,
    /// Index after the last character.
    pub(crate) end: usize,
    pub(crate) pattern: Pattern,
}

/// What makes a part of a password predictable.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[non_exhaustive]
pub enum Pattern {
    /// Nothing predictable: every possibility has to be tried.
    BruteForce,
    /// A common word.
    Dictionary {
        /// The dictionary that contains the word.
        dictionary: Dictionary,
        /// Position of the word in its dictionary: 1 is the most common.
        rank: usize,
        /// Whether the word is written backwards.
        reversed: bool,
        /// The characters that replace a letter of the word, such as `4` for `a`, with that
        /// letter.
        substitutions: Vec<(char, char)>,
    },
    /// Keys that are next to each other on a keyboard.
    Spatial {
        /// The layout of the keyboard.
        keyboard: Keyboard,
        /// Number of straight lines followed by the keys.
        turns: usize,
        /// Number of characters typed with shift.
        shifted_count: usize,
    },
    /// Repeated characters, such as `aaa` or `abcabc`.
    Repeat {
        /// Number of characters of the repeated group.
        base_len: usize,
        /// Number of times the group is present.
        count: usize,
    },
    /// Characters at a constant distance, such as `abc` or `9753`.
    Sequence {
        /// Whether the characters are in increasing order.
        ascending: bool,
    },
    /// A year close to the present.
    RecentYear {
        /// The year.
        year: i32,
    },
    /// A day.
    Date {
        /// The character between the day, month and year, if any.
        separator: Option<char>,
        /// The year, always with its century.
        year: i32,
        /// The month, from 1 to 12.
        month: u8,
        /// The day, from 1 to 31.
        day: u8,
    },
}

/// Finds all the matches, sorted by start then end. They can overlap.
pub(crate) fn find_matches(
    password: &[char],
    user_inputs: &UserInputs,
    reference_year: i32,
) -> Vec<Match> {
    let mut matches = Vec::new();
    let mut leet_words = Vec::new();
    leet::find_with_words(password, user_inputs, &mut matches, &mut leet_words);
    dictionary::find_reversed(password, user_inputs, &mut matches);
    matches.append(&mut leet_words);
    spatial::find(password, &mut matches);
    repeat::find(password, &mut matches);
    sequence::find(password, &mut matches);
    recent_year::find(password, &mut matches);
    date::find(password, reference_year, &mut matches);
    // stable: scoring depends on the order of the matches that cover the same characters
    matches.sort_by_key(|m| (m.start, m.end));
    matches
}

/// Value of ASCII digits, or `None` if there is another character. There must be few enough
/// digits for the value to fit.
fn parse_digits(digits: &[char]) -> Option<i32> {
    digits.iter().try_fold(0, |value, c| {
        Some(value * 10 + i32::try_from(c.to_digit(10)?).ok()?)
    })
}

#[cfg(test)]
mod tests;
