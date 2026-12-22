//! Years from 1900 to 2099.

use super::{Match, Pattern, parse_digits};
use alloc::vec::Vec;

const LEN: usize = 4;

pub(super) fn find(password: &[char]) -> Vec<Match> {
    let mut matches = Vec::new();
    let mut start = 0;
    while let Some(digits) = password.get(start..start + LEN) {
        match parse_digits(digits) {
            Some(year @ 1900..=2099) => {
                matches.push(Match {
                    start,
                    end: start + LEN,
                    pattern: Pattern::RecentYear { year },
                });
                start += LEN;
            }
            _ => start += 1,
        }
    }
    matches
}
