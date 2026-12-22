//! Common words in which some letters are replaced by similar characters, such as `p4ssw0rd`.

use super::dictionary::{self, Candidates, UserInputs};
use super::{Match, Pattern};
use crate::dictionary::Dictionary;
use alloc::vec;
use alloc::vec::Vec;
use core::mem;

/// Characters, and the letters that they commonly replace.
const REPLACEMENTS: [(char, &[char]); 20] = [
    ('4', &['a']),
    ('@', &['a']),
    ('8', &['b']),
    ('(', &['c']),
    ('{', &['c']),
    ('[', &['c']),
    ('<', &['c']),
    ('3', &['e']),
    ('6', &['g']),
    ('9', &['g']),
    ('1', &['i', 'l']),
    ('!', &['i']),
    ('|', &['i', 'l']),
    ('0', &['o']),
    ('$', &['s']),
    ('5', &['s']),
    ('+', &['t']),
    ('7', &['l', 't']),
    ('%', &['x']),
    ('2', &['z']),
];

/// The letters that have replacements, in the order in which the original tries them.
const LETTERS: [char; 12] = ['a', 'b', 'c', 'e', 'g', 'i', 'l', 'o', 's', 't', 'x', 'z'];

/// For each item of `REPLACEMENTS`, the letter that is replaced, as 2 bits: 0 if the character is
/// not a replacement, or else 1 + the index of the letter.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Substitutions(u64);

impl Substitutions {
    const NONE: Self = Substitutions(0);

    fn get(self, replacement: usize) -> usize {
        (self.0 >> (2 * replacement) & 0b11) as usize
    }

    fn with(self, replacement: usize, choice: usize) -> Self {
        let others = self.0 & !Self::mask(replacement);
        Substitutions(others | (choice as u64) << (2 * replacement))
    }

    fn mask(replacement: usize) -> u64 {
        0b11 << (2 * replacement)
    }

    /// The characters that are replacements with their letter, sorted.
    fn to_vec(self) -> Vec<(char, char)> {
        let mut substitutions: Vec<(char, char)> = REPLACEMENTS
            .iter()
            .enumerate()
            .filter_map(|(i, &(c, letters))| Some((c, letters[self.get(i).checked_sub(1)?])))
            .collect();
        substitutions.sort_unstable();
        substitutions
    }
}

/// A way to read the characters since the start of a possible word.
#[derive(Clone)]
struct Reading<'a> {
    substitutions: Substitutions,
    /// Bits of `substitutions` for the characters that have been read. The others are 0.
    known: u64,
    /// The words that start with these characters once replaced.
    candidates: Candidates<'a>,
}

impl Reading<'_> {
    /// Adds a letter, unless no word starts this way.
    fn push(mut self, letter: char) -> Option<Self> {
        self.candidates.push(letter);
        (!self.candidates.is_dead_end()).then_some(self)
    }

    /// Adds to `readings` the ways to read this and the character `c`.
    fn read(self, c: char, readings: &mut Vec<Self>) {
        let Some(i) = REPLACEMENTS.iter().position(|&(from, _)| from == c) else {
            readings.extend(self.push(c));
            return;
        };
        let letters = REPLACEMENTS[i].1;
        let choices = if self.known & Substitutions::mask(i) == 0 {
            0..=letters.len()
        } else {
            // a character always replaces the same letter
            let choice = self.substitutions.get(i);
            choice..=choice
        };
        readings.extend(choices.filter_map(|choice| {
            let mut reading = self.clone();
            reading.substitutions = self.substitutions.with(i, choice);
            reading.known |= Substitutions::mask(i);
            reading.push(choice.checked_sub(1).map_or(c, |letter| letters[letter]))
        }));
    }
}

/// Adds to `words` the words of a password, and to `leet_words` those in which some characters are
/// replaced.
///
/// There can be hundreds of ways to replace characters. To be fast, this only follows the readings
/// that can give a word, then checks that a word is given by one of the valid substitutions.
///
/// One of these readings is the password itself, so that words do not have to be searched twice.
pub(super) fn find_with_words(
    password: &[char],
    user_inputs: &UserInputs,
    words: &mut Vec<Match>,
    leet_words: &mut Vec<Match>,
) {
    let all = enumerate_substitutions(password);
    if all.is_empty() {
        dictionary::find(password, user_inputs, words);
        return;
    }
    // reused, as these are filled for each character
    let mut readings = Vec::new();
    let mut previous = Vec::new();
    let mut found = Vec::new();
    for start in 0..password.len() {
        readings.clear();
        readings.push(Reading {
            substitutions: Substitutions::NONE,
            known: 0,
            candidates: Candidates::new(user_inputs),
        });
        for (end, &c) in (1..).zip(password).skip(start) {
            mem::swap(&mut readings, &mut previous);
            for reading in previous.drain(..) {
                reading.read(c, &mut readings);
            }
            if readings.is_empty() {
                break;
            }
            let unchanged = readings
                .iter()
                .find(|r| r.substitutions == Substitutions::NONE);
            for (dictionary, rank) in unchanged.into_iter().flat_map(|r| r.candidates.words()) {
                words.push(dictionary::to_match(start, end, dictionary, rank));
            }
            // single characters are noise: `4` would be the very common word `a`
            if end - start > 1 {
                find_leet_words(&readings, &all, &mut found);
                leet_words.extend(found.drain(..).map(|word| word.into_match(start, end)));
            }
        }
    }
}

/// A word given by a reading.
struct Word {
    /// Index of the first valid substitutions that give this word.
    order: usize,
    substitutions: Substitutions,
    dictionary: Dictionary,
    rank: usize,
}

impl Word {
    fn into_match(self, start: usize, end: usize) -> Match {
        Match {
            start,
            end,
            pattern: Pattern::Dictionary {
                dictionary: self.dictionary,
                rank: self.rank,
                reversed: false,
                substitutions: self.substitutions.to_vec(),
            },
        }
    }
}

/// Adds to `words` those given by some readings of the same characters, once replaced.
fn find_leet_words(readings: &[Reading], all: &[Substitutions], words: &mut Vec<Word>) {
    for reading in readings {
        let Reading {
            substitutions,
            known,
            ..
        } = *reading;
        if substitutions == Substitutions::NONE {
            continue;
        }
        for (dictionary, rank) in reading.candidates.words() {
            let Some(order) = all.iter().position(|s| s.0 & known == substitutions.0) else {
                continue;
            };
            words.push(Word {
                order,
                substitutions,
                dictionary,
                rank,
            });
        }
    }
    // as if the substitutions were tried one after the other
    words.sort_by_key(|word| word.order);
}

/// Lists the ways to replace the characters of a password by letters.
///
/// Each letter is given at most one character, and each character a single letter. There is at
/// least one substitution in each.
fn enumerate_substitutions(password: &[char]) -> Vec<Substitutions> {
    let mut all = vec![Substitutions::NONE];
    let mut next = Vec::new();
    // those of `next`, sorted
    let mut known = Vec::new();
    for letter in LETTERS {
        let mut add = |substitutions| {
            if let Err(index) = known.binary_search(&substitutions) {
                known.insert(index, substitutions);
                next.push(substitutions);
            }
        };
        for (i, (c, letters)) in REPLACEMENTS.iter().enumerate() {
            let Some(index) = letters.iter().position(|&l| l == letter) else {
                continue;
            };
            if !password.contains(c) {
                continue;
            }
            for &substitutions in &all {
                if substitutions.get(i) != 0 {
                    // another letter has this character: try both
                    add(substitutions);
                }
                add(substitutions.with(i, index + 1));
            }
        }
        if !next.is_empty() {
            mem::swap(&mut all, &mut next);
            next.clear();
            known.clear();
        }
    }
    all.retain(|&substitutions| substitutions != Substitutions::NONE);
    all
}
