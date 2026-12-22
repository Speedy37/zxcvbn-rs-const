//! Common words, and those given by the caller.

use super::{Match, Pattern};
use crate::dictionary::{Dictionary, Prefix};
use alloc::collections::BTreeMap;
use alloc::vec::Vec;

/// Words given by the caller, with their rank, in order.
#[derive(Clone, Debug, Default)]
pub(crate) struct UserInputs(Vec<(Vec<char>, usize)>);

impl UserInputs {
    pub(crate) fn new(words: &[&str]) -> Self {
        let ranks: BTreeMap<Vec<char>, usize> = words
            .iter()
            .map(|word| word.chars().map(to_lowercase).collect())
            .zip(1..)
            .collect();
        UserInputs(ranks.into_iter().collect())
    }
}

/// Lowercase of a character, or itself if that is not a single character, so that indices are the
/// same in a password and in its lowercase.
pub(crate) fn to_lowercase(c: char) -> char {
    let mut lowercase = c.to_lowercase();
    match (lowercase.next(), lowercase.next()) {
        (Some(lowercase), None) => lowercase,
        _ => c,
    }
}

/// The words of all dictionaries that start with some characters, which are given one at a time.
#[derive(Clone)]
pub(super) struct Candidates<'a> {
    common: Prefix,
    user_inputs: &'a [(Vec<char>, usize)],
    len: usize,
}

impl<'a> Candidates<'a> {
    pub(super) fn new(user_inputs: &'a UserInputs) -> Self {
        Candidates {
            common: Prefix::EMPTY,
            user_inputs: &user_inputs.0,
            len: 0,
        }
    }

    /// Only keeps the words whose next character is `c`, ignoring case.
    pub(super) fn push(&mut self, c: char) {
        let c = to_lowercase(c);
        self.common.push(c);

        // words are sorted, and those that end here are first
        let next = |(word, _): &(Vec<char>, usize)| word.get(self.len).copied();
        let words = self.user_inputs;
        let words = &words[words.partition_point(|word| next(word) < Some(c))..];
        self.user_inputs = &words[..words.partition_point(|word| next(word) == Some(c))];
        self.len += 1;
    }

    /// Whether no word starts with these characters.
    pub(super) fn is_dead_end(&self) -> bool {
        self.common.is_dead_end() && self.user_inputs.is_empty()
    }

    /// The dictionaries that contain the word made of these characters, with its rank there.
    pub(super) fn words(&self) -> impl Iterator<Item = (Dictionary, usize)> + use<> {
        let common = self.common.word();
        let common = common.map(|(dictionary, rank)| (dictionary, usize::from(rank)));
        let user_input = self.user_inputs.first();
        let user_input = user_input.filter(|(word, _)| word.len() == self.len);
        let user_input = user_input.map(|&(_, rank)| (Dictionary::UserInputs, rank));
        common.into_iter().chain(user_input)
    }
}

/// Finds words, in the direction of the iterator. Gives their start, end, dictionary and rank.
fn find_words(
    text: impl Iterator<Item = char> + Clone,
    user_inputs: &UserInputs,
    mut found: impl FnMut(usize, usize, Dictionary, usize),
) {
    let mut rest = text;
    for start in 0.. {
        let mut candidates = Candidates::new(user_inputs);
        for (end, c) in (start + 1..).zip(rest.clone()) {
            candidates.push(c);
            if candidates.is_dead_end() {
                break;
            }
            for (dictionary, rank) in candidates.words() {
                found(start, end, dictionary, rank);
            }
        }
        if rest.next().is_none() {
            break;
        }
    }
}

/// Finds words.
pub(super) fn find(password: &[char], user_inputs: &UserInputs, matches: &mut Vec<Match>) {
    let text = password.iter().copied();
    find_words(text, user_inputs, |start, end, dictionary, rank| {
        matches.push(to_match(start, end, dictionary, rank));
    });
}

/// A word that is written normally.
pub(super) fn to_match(start: usize, end: usize, dictionary: Dictionary, rank: usize) -> Match {
    Match {
        start,
        end,
        pattern: Pattern::Dictionary {
            dictionary,
            rank,
            reversed: false,
            substitutions: Vec::new(),
        },
    }
}

/// Finds words written backwards.
pub(super) fn find_reversed(password: &[char], user_inputs: &UserInputs, matches: &mut Vec<Match>) {
    let text = password.iter().rev().copied();
    find_words(text, user_inputs, |start, end, dictionary, rank| {
        matches.push(Match {
            start: password.len() - end,
            end: password.len() - start,
            pattern: Pattern::Dictionary {
                dictionary,
                rank,
                reversed: true,
                substitutions: Vec::new(),
            },
        });
    });
}
