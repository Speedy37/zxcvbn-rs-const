#![doc = include_str!("../README.md")]
#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

extern crate alloc;
#[cfg(test)]
extern crate std;

mod crack_time;
mod dictionary;
mod feedback;
mod keyboard;
mod matching;
mod scoring;

pub use crack_time::{Attack, CrackTime};
pub use dictionary::Dictionary;
pub use feedback::{Feedback, Suggestion, Warning};
pub use keyboard::Keyboard;
pub use matching::Pattern;
pub use scoring::Score;

use alloc::vec::Vec;
use core::ops::Range;
use matching::UserInputs;

/// Estimates the strength of a password.
///
/// `user_inputs` are words that an attacker would try first, such as the name and email address of
/// the user or the name of the service: see [`Estimator::new`].
///
/// Only the first 100 characters are taken into account, and years and dates are easier to guess the
/// closer they are to 2026. Use an [`Estimator`] to change this, or to estimate several passwords
/// with the same words.
#[must_use]
pub fn zxcvbn<'p>(password: &'p str, user_inputs: &[&str]) -> Estimate<'p> {
    Estimator::new(user_inputs).estimate(password)
}

/// Estimates the strength of passwords, with options.
///
/// ```
/// use zxcvbn_const::{Estimator, Score};
///
/// let current_year = 2030;
/// let estimator = Estimator::new(&["alice", "example.com"])
///     .reference_year(current_year)
///     .max_len(256);
///
/// assert_eq!(estimator.estimate("alice2030").score(), Score::One);
/// assert_eq!(estimator.estimate("purple walrus on a tightrope").score(), Score::Four);
/// ```
#[derive(Clone, Debug)]
pub struct Estimator {
    user_inputs: UserInputs,
    reference_year: i32,
    max_len: usize,
}

impl Estimator {
    /// Reference year of a new estimator, see [`Estimator::reference_year`].
    pub const DEFAULT_REFERENCE_YEAR: i32 = 2026;

    /// Number of characters that a new estimator takes into account, see [`Estimator::max_len`].
    pub const DEFAULT_MAX_LEN: usize = 100;

    /// Creates an estimator that also knows the words an attacker would try first against this
    /// user, such as their name, their email address or the name of the service.
    ///
    /// They are ranked like those of a [`Dictionary`]: the first ones are the easiest to guess.
    /// They are found anywhere in a password, whatever their case, even backwards or with
    /// replaced letters.
    ///
    /// Each one is only found whole: also give the parts of an email address or of a full name.
    ///
    /// Their number and length are not limited. Do not give long texts written by the user, as
    /// hundreds of words can be chosen to make estimates slow.
    ///
    /// ```
    /// use zxcvbn_const::Estimator;
    ///
    /// let estimator = Estimator::new(&["alice@example.com", "alice", "example"]);
    /// let guesses = estimator.estimate("4lice1987").guesses();
    /// assert!(guesses < Estimator::default().estimate("4lice1987").guesses());
    /// ```
    #[must_use]
    pub fn new(user_inputs: &[&str]) -> Self {
        Estimator {
            user_inputs: UserInputs::new(user_inputs),
            reference_year: Self::DEFAULT_REFERENCE_YEAR,
            max_len: Self::DEFAULT_MAX_LEN,
        }
    }

    /// Sets the year from which attackers try dates, starting with the closest ones.
    ///
    /// This should be about the current year. It is not read from the clock, which is not available
    /// everywhere, but a few years have little effect: those that are up to 20 years away are
    /// considered as easy to guess as each other.
    #[must_use]
    pub fn reference_year(mut self, year: i32) -> Self {
        self.reference_year = year;
        self
    }

    /// Sets how many characters of a password are taken into account. The following ones are
    /// ignored, as if the password stopped there.
    ///
    /// The time needed for an estimate grows like the square of this length, or faster: a password
    /// chosen to be slow can take 0.4 ms with 100 characters, but 30 ms with 1000. Keep a limit if
    /// passwords come from the network.
    #[must_use]
    pub fn max_len(mut self, characters: usize) -> Self {
        self.max_len = characters;
        self
    }

    /// Estimates the strength of a password.
    #[must_use]
    pub fn estimate<'p>(&self, password: &'p str) -> Estimate<'p> {
        let mut characters = Vec::with_capacity(password.len().min(self.max_len));
        characters.extend(password.chars().take(self.max_len));

        let scoring::Estimate { guesses, parts } =
            scoring::estimate(&characters, &self.user_inputs, self.reference_year);
        // the parts are consecutive
        let mut end = 0;
        let matches = parts
            .into_iter()
            .map(|part| {
                let start = end;
                let part_characters = &characters[part.found.start..part.found.end];
                end += part_characters.iter().map(|c| c.len_utf8()).sum::<usize>();
                let range = start..end;
                Match {
                    token: &password[range.clone()],
                    range,
                    pattern: part.found.pattern,
                    guesses: part.guesses,
                }
            })
            .collect();
        Estimate { guesses, matches }
    }
}

impl Default for Estimator {
    fn default() -> Self {
        Self::new(&[])
    }
}

/// The strength of a password.
#[derive(Clone, Debug, PartialEq)]
pub struct Estimate<'p> {
    guesses: f64,
    matches: Vec<Match<'p>>,
}

impl<'p> Estimate<'p> {
    /// Number of guesses needed to find the password.
    #[must_use]
    pub fn guesses(&self) -> f64 {
        self.guesses
    }

    /// Overall strength of the password.
    #[must_use]
    pub fn score(&self) -> Score {
        Score::from_guesses(self.guesses)
    }

    /// Time needed to find the password.
    #[must_use]
    pub fn crack_time(&self, attack: Attack) -> CrackTime {
        CrackTime::new(self.guesses, attack)
    }

    /// Advice to choose a better password, or `None` if it is strong enough: if its score is more
    /// than [`Score::Two`].
    #[must_use]
    pub fn feedback(&self) -> Option<Feedback> {
        Feedback::new(self.score(), &self.matches)
    }

    /// The consecutive parts of the password, in the way that makes it the easiest to guess.
    #[must_use]
    pub fn matches(&self) -> &[Match<'p>] {
        &self.matches
    }
}

/// A part of a password.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Match<'p> {
    /// The part of the password.
    pub token: &'p str,
    /// Position of the part in the password, in bytes.
    pub range: Range<usize>,
    /// What makes this part easy to guess.
    pub pattern: Pattern,
    /// Number of guesses needed to find this part.
    pub guesses: f64,
}
