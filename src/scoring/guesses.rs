//! Number of guesses needed for each kind of match.

use super::{estimate, power, to_f64};
use crate::keyboard::Keyboard;
use crate::matching::{Match, Pattern, UserInputs, to_lowercase};

/// Possibilities for each character found by brute force. This is low on purpose, as these are
/// often words that are not in the dictionaries.
const BRUTE_FORCE_CARDINALITY: f64 = 10.0;

/// A part of a password needs at least this many guesses.
const MIN_GUESSES_SINGLE_CHAR: f64 = 10.0;
const MIN_GUESSES_MULTI_CHAR: f64 = 50.0;

/// Even if a year is closer to the present, this many years are tried.
const MIN_YEAR_SPACE: u32 = 20;

/// Estimates the guesses needed for a match.
pub(super) fn of_match(
    found: &Match,
    password: &[char],
    user_inputs: &UserInputs,
    reference_year: i32,
) -> f64 {
    let token = &password[found.start..found.end];
    let year_space = |year: i32| f64::from(year.abs_diff(reference_year).max(MIN_YEAR_SPACE));
    let guesses = match &found.pattern {
        Pattern::BruteForce => return of_brute_force(token.len()),
        Pattern::Dictionary {
            rank,
            reversed,
            substitutions,
            ..
        } => {
            to_f64(*rank)
                * uppercase_variations(token)
                * leet_variations(token, substitutions)
                * if *reversed { 2.0 } else { 1.0 }
        }
        Pattern::Spatial {
            keyboard,
            turns,
            shifted_count,
        } => spatial(*keyboard, token.len(), *turns, *shifted_count),
        Pattern::Repeat { base_len, count } => {
            let base = estimate(&token[..*base_len], user_inputs, reference_year);
            base.guesses * to_f64(*count)
        }
        Pattern::Sequence { ascending } => sequence(token, *ascending),
        Pattern::RecentYear { year } => year_space(*year),
        Pattern::Date {
            separator, year, ..
        } => {
            // an attacker also has to choose between about 4 separators
            let separators = if separator.is_some() { 4.0 } else { 1.0 };
            year_space(*year) * 365.0 * separators
        }
    };
    let min_guesses = if token.len() == password.len() {
        1.0
    } else if token.len() == 1 {
        MIN_GUESSES_SINGLE_CHAR
    } else {
        MIN_GUESSES_MULTI_CHAR
    };
    guesses.max(min_guesses)
}

/// Estimates the guesses needed to find `len` characters by brute force.
pub(super) fn of_brute_force(len: usize) -> f64 {
    if len == 1 {
        // more than for a match of the same character, which is preferred
        MIN_GUESSES_SINGLE_CHAR + 1.0
    } else {
        power(BRUTE_FORCE_CARDINALITY, len).min(f64::MAX)
    }
}

/// Number of ways to capitalize a word that has as many uppercase letters, or fewer.
fn uppercase_variations(token: &[char]) -> f64 {
    let uppercase = token.iter().filter(|c| c.is_ascii_uppercase()).count();
    let lowercase = token.iter().filter(|c| c.is_ascii_lowercase()).count();
    let is_uppercase = |c: Option<&char>| c.is_some_and(char::is_ascii_uppercase);
    if uppercase == 0 {
        1.0
    } else if lowercase == 0
        || (uppercase == 1 && (is_uppercase(token.first()) || is_uppercase(token.last())))
    {
        // the most common capitalizations: `WORD`, `Word` and `worD`
        2.0
    } else {
        variations(uppercase, lowercase)
    }
}

/// Number of ways to replace letters of a word.
fn leet_variations(token: &[char], substitutions: &[(char, char)]) -> f64 {
    let count = |expected| {
        token
            .iter()
            .filter(|&&c| to_lowercase(c) == expected)
            .count()
    };
    substitutions
        .iter()
        .map(|&(from, to)| match (count(from), count(to)) {
            // either all or none of the letters are replaced
            (_, 0) => 2.0,
            (replaced, kept) => variations(replaced, kept),
        })
        .product()
}

/// Number of patterns that are not longer and do not turn more.
fn spatial(keyboard: Keyboard, len: usize, turns: usize, shifted_count: usize) -> f64 {
    let (characters, degree) = keyboard.stats();
    let patterns: f64 = (2..=len)
        .flat_map(|len| (1..=turns.min(len - 1)).map(move |turns| (len, turns)))
        .map(|(len, turns)| combinations(len - 1, turns - 1) * characters * power(degree, turns))
        .sum();
    patterns
        * match (shifted_count, len - shifted_count) {
            (0, _) => 1.0,
            (_, 0) => 2.0,
            (shifted, unshifted) => variations(shifted, unshifted),
        }
}

fn sequence(token: &[char], ascending: bool) -> f64 {
    let starts = match token[0] {
        // the obvious ones
        'a' | 'A' | 'z' | 'Z' | '0' | '1' | '9' => 4.0,
        '0'..='9' => 10.0,
        // uppercase could have more, but this is on the safe side
        _ => 26.0,
    };
    let directions = if ascending { 1.0 } else { 2.0 };
    starts * directions * to_f64(token.len())
}

/// Number of ways to change some of `a + b` characters, up to the smallest of `a` and `b`.
fn variations(a: usize, b: usize) -> f64 {
    (1..=a.min(b)).map(|k| combinations(a + b, k)).sum()
}

/// Number of ways to choose `k` items among `n`.
fn combinations(n: usize, k: usize) -> f64 {
    // http://blog.plover.com/math/choose.html
    (0..k).fold(1.0, |r, i| r * to_f64(n - i) / to_f64(i + 1))
}
