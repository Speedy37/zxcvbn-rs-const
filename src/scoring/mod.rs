//! Finds the easiest way to guess a password: the sequence of matches that needs the fewest guesses.

mod guesses;
mod score;

pub use score::Score;

use crate::matching::{self, Match, Pattern, UserInputs};
use alloc::vec::Vec;
use core::iter;

/// Guesses that an attacker makes with short sequences before trying longer ones.
const MIN_GUESSES_BEFORE_GROWING_SEQUENCE: f64 = 10_000.0;

/// What is needed to guess a password.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Estimate {
    pub(crate) guesses: f64,
    /// Consecutive parts that make up the whole password.
    pub(crate) parts: Vec<Part>,
}

/// A part of a password, and the guesses it needs.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Part {
    pub(crate) found: Match,
    pub(crate) guesses: f64,
}

/// Estimates the guesses needed to find a password.
pub(crate) fn estimate(
    password: &[char],
    user_inputs: &UserInputs,
    reference_year: i32,
) -> Estimate {
    let parts = matching::find_matches(password, user_inputs, reference_year)
        .into_iter()
        .map(|found| {
            let guesses = guesses::of_match(&found, password, user_inputs, reference_year);
            Part { found, guesses }
        })
        .collect();
    easiest_sequence(password.len(), parts)
}

/// The best sequence of a given length found for the start of a password.
#[derive(Clone, Copy)]
struct Best<'a> {
    /// Number of parts of the sequence.
    len: usize,
    /// The last part, or `None` if it is found by brute force.
    last: Option<&'a Part>,
    /// Start of the last part.
    start: usize,
    /// Product of the guesses of all the parts.
    product: f64,
    /// Guesses for the sequence.
    guesses: f64,
}

/// For each end, the best sequences by increasing length. They are all in the same list, to avoid an
/// allocation for each end.
struct BestSequences<'a> {
    sequences: Vec<Best<'a>>,
    /// For each end, the index after its last sequence.
    ends: Vec<usize>,
}

impl<'a> BestSequences<'a> {
    /// There is no sequence at the start of the password.
    fn new(password_len: usize) -> Self {
        let mut ends = Vec::with_capacity(password_len + 1);
        ends.push(0);
        BestSequences {
            sequences: Vec::with_capacity(password_len),
            ends,
        }
    }

    /// Adds the sequences for the next end.
    fn push(&mut self, sequences: &[Best<'a>]) {
        self.sequences.extend_from_slice(sequences);
        self.ends.push(self.sequences.len());
    }

    fn ending_at(&self, end: usize) -> &[Best<'a>] {
        let from = end.checked_sub(1).map_or(0, |previous| self.ends[previous]);
        &self.sequences[from..self.ends[end]]
    }
}

/// The guesses of a sequence that depend on its length only.
#[derive(Clone, Copy)]
struct LenCost {
    /// Number of orders of the parts.
    orders: f64,
    /// Guesses made with shorter sequences.
    shorter: f64,
}

/// The costs of sequences of 1 to `max_len` parts.
fn len_costs(max_len: usize) -> Vec<LenCost> {
    let first = LenCost {
        orders: 1.0,
        shorter: 1.0,
    };
    let others = (2..=max_len).scan(first, |cost, len| {
        cost.orders *= to_f64(len);
        cost.shorter *= MIN_GUESSES_BEFORE_GROWING_SEQUENCE;
        Some(*cost)
    });
    iter::once(first).chain(others).collect()
}

/// Finds the consecutive parts that need the fewest guesses, filling the gaps with brute force.
///
/// For a sequence of `n` parts, an attacker who does not know their order needs up to
/// `n! * product(guesses of each part)`, after having tried the shorter sequences:
/// `MIN_GUESSES_BEFORE_GROWING_SEQUENCE ^ (n - 1)`.
///
/// This goes through the ends of the parts from left to right. The best sequences for an end are
/// those for the start of a part, followed by this part.
fn easiest_sequence(password_len: usize, mut parts: Vec<Part>) -> Estimate {
    // stable: the order of the matches that cover the same characters is significant
    parts.sort_by_key(|part| (part.found.end, part.found.start));

    let costs = len_costs(password_len);
    let brute_force: Vec<f64> = (0..=password_len).map(guesses::of_brute_force).collect();

    let mut best = BestSequences::new(password_len);
    // reused, as this is filled for each end
    let mut sequences = Vec::new();
    for (end, parts) in (1..=password_len).map(|end| (end, ending_at(&parts, end))) {
        for part in parts {
            let start = part.found.start;
            add_part(
                &mut sequences,
                &costs,
                Some(part),
                start,
                part.guesses,
                best.ending_at(start),
            );
        }
        for start in 0..end {
            // two brute force parts in a row are always worse than a single one
            let previous = best
                .ending_at(start)
                .iter()
                .filter(|best| best.last.is_some());
            let guesses = brute_force[end - start];
            add_part(&mut sequences, &costs, None, start, guesses, previous);
        }
        best.push(&sequences);
        sequences.clear();
    }

    let easiest = |end: usize| {
        best.ending_at(end)
            .iter()
            .min_by(|a, b| a.guesses.total_cmp(&b.guesses))
    };
    let Some(mut last) = easiest(password_len) else {
        return Estimate {
            guesses: 1.0,
            parts: Vec::new(),
        };
    };
    let guesses = last.guesses;
    let mut sequence = Vec::with_capacity(last.len);
    let mut end = password_len;
    loop {
        sequence.push(last.last.cloned().unwrap_or_else(|| Part {
            found: Match {
                start: last.start,
                end,
                pattern: Pattern::BruteForce,
            },
            guesses: brute_force[end - last.start],
        }));
        end = last.start;
        // there is one for each sequence that was extended, and none at the start of the password
        let mut previous = best.ending_at(end).iter();
        let Some(previous) = previous.find(|best| best.len == last.len - 1) else {
            break;
        };
        last = previous;
    }
    sequence.reverse();
    Estimate {
        guesses,
        parts: sequence,
    }
}

/// The parts that end at `end`, `parts` being sorted by end.
fn ending_at(parts: &[Part], end: usize) -> &[Part] {
    let from = parts.partition_point(|part| part.found.end < end);
    let to = parts.partition_point(|part| part.found.end <= end);
    &parts[from..to]
}

/// Adds to `sequences` those made of a previous one followed by a part, if they are better than
/// those that are not longer.
fn add_part<'a, 'b: 'a>(
    sequences: &mut Vec<Best<'b>>,
    costs: &[LenCost],
    part: Option<&'b Part>,
    start: usize,
    part_guesses: f64,
    previous: impl IntoIterator<Item = &'a Best<'b>>,
) {
    let mut add = |previous_len: usize, previous_product: f64| {
        let len = previous_len + 1;
        let product = part_guesses * previous_product;
        let cost = costs[previous_len];
        let guesses = cost.orders * product + cost.shorter;
        let mut not_longer = 0;
        for best in sequences.iter().take_while(|best| best.len <= len) {
            if best.guesses <= guesses {
                return;
            }
            not_longer += 1;
        }
        let new = Best {
            len,
            last: part,
            start,
            product,
            guesses,
        };
        match sequences[..not_longer].last_mut() {
            Some(best) if best.len == len => *best = new,
            _ => sequences.insert(not_longer, new),
        }
    };
    if start == 0 {
        add(0, 1.0);
    }
    for best in previous {
        add(best.len, best.product);
    }
}

// `powi` is not available without the standard library
fn power(base: f64, exponent: usize) -> f64 {
    (0..exponent).map(|_| base).product()
}

#[expect(clippy::cast_precision_loss, reason = "lengths and ranks are small")]
fn to_f64(n: usize) -> f64 {
    n as f64
}

#[cfg(test)]
mod tests;
