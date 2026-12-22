//! Common words in which some letters are replaced by similar characters, such as `p4ssw0rd`.

use super::dictionary::{Candidates, UserInputs};
use super::{Match, Pattern};
use alloc::collections::BTreeSet;
use alloc::vec;
use alloc::vec::Vec;

/// Letters, and the characters that commonly replace them.
const TABLE: [(char, &[char]); 12] = [
    ('a', &['4', '@']),
    ('b', &['8']),
    ('c', &['(', '{', '[', '<']),
    ('e', &['3']),
    ('g', &['6', '9']),
    ('i', &['1', '!', '|']),
    ('l', &['1', '|', '7']),
    ('o', &['0']),
    ('s', &['$', '5']),
    ('t', &['+', '7']),
    ('x', &['%']),
    ('z', &['2']),
];

/// Characters to replace by a letter, with that letter.
type Substitutions = Vec<(char, char)>;

/// Substitutions that give the same text so far, and the words that start with this text.
struct Group<'a> {
    /// Indices in the list of all substitutions, in increasing order.
    substitutions: Vec<usize>,
    candidates: Candidates<'a>,
}

/// Finds words, trying all the substitutions.
///
/// There can be hundreds of them. To be fast, those that give the same text are tried together,
/// until they differ, and are given up as soon as no word starts with this text.
pub(super) fn find(password: &[char], user_inputs: &UserInputs) -> Vec<Match> {
    let all = enumerate_substitutions(password);
    if all.is_empty() {
        return Vec::new();
    }
    let mut matches = Vec::new();
    for start in 0..password.len() {
        let mut groups = vec![Group {
            substitutions: (0..all.len()).collect(),
            candidates: Candidates::new(user_inputs),
        }];
        for (end, &c) in (1..).zip(password).skip(start) {
            groups = groups
                .into_iter()
                .flat_map(|group| split(group, &all, c))
                .collect();
            if groups.is_empty() {
                break;
            }
            // in the order of the substitutions, as if they were tried one after the other
            groups.sort_by_key(|group| group.substitutions[0]);
            // single characters are noise: `4` would be the very common word `a`
            if end - start > 1 {
                for group in &groups {
                    let token = &password[start..end];
                    matches.extend(to_matches(group, &all, token, start));
                }
            }
        }
    }
    matches
}

/// Adds a character to the text of a group, which is split if its substitutions differ. Those
/// that cannot give a word are removed.
fn split<'a>(group: Group<'a>, all: &[Substitutions], c: char) -> Vec<Group<'a>> {
    let mut by_letter: Vec<(char, Vec<usize>)> = Vec::new();
    for i in group.substitutions {
        let letter = all[i].iter().find(|(from, _)| *from == c);
        let letter = letter.map_or(c, |&(_, letter)| letter);
        match by_letter.iter_mut().find(|(other, _)| *other == letter) {
            Some((_, substitutions)) => substitutions.push(i),
            None => by_letter.push((letter, vec![i])),
        }
    }
    by_letter
        .into_iter()
        .filter_map(|(letter, substitutions)| {
            let mut candidates = group.candidates.clone();
            candidates.push(letter);
            (!candidates.is_dead_end()).then_some(Group {
                substitutions,
                candidates,
            })
        })
        .collect()
}

/// The matches for the text of a group, if it has a substitution.
fn to_matches(group: &Group, all: &[Substitutions], token: &[char], start: usize) -> Vec<Match> {
    let end = start + token.len();
    let used: Substitutions = all[group.substitutions[0]]
        .iter()
        .filter(|(from, _)| token.contains(from))
        .copied()
        .collect();
    group
        .candidates
        .words()
        .filter(|_| !used.is_empty())
        .map(|(dictionary, rank)| Match {
            start,
            end,
            pattern: Pattern::Dictionary {
                dictionary,
                rank,
                reversed: false,
                substitutions: used.clone(),
            },
        })
        .collect()
}

/// Lists the ways to replace the characters of a password by letters.
///
/// Each letter is given at most one character, and each character a single letter. The characters
/// are sorted, and there is no empty list of substitutions.
fn enumerate_substitutions(password: &[char]) -> Vec<Substitutions> {
    let mut all: Vec<Substitutions> = vec![Vec::new()];
    for (letter, characters) in TABLE {
        let mut next: Vec<Substitutions> = Vec::new();
        let mut known = BTreeSet::new();
        let mut add = |substitutions: Substitutions| {
            if known.insert(substitutions.clone()) {
                next.push(substitutions);
            }
        };
        for &c in characters.iter().filter(|c| password.contains(c)) {
            for substitutions in &all {
                let mut with_letter = substitutions.clone();
                match substitutions.binary_search_by_key(&c, |&(from, _)| from) {
                    Ok(i) => {
                        // another letter has this character: try both
                        add(substitutions.clone());
                        with_letter[i].1 = letter;
                    }
                    Err(i) => with_letter.insert(i, (c, letter)),
                }
                add(with_letter);
            }
        }
        if !next.is_empty() {
            all = next;
        }
    }
    all.retain(|substitutions| !substitutions.is_empty());
    all
}
