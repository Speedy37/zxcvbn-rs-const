//! Repeated characters or groups of characters, such as `aaa` or `abcabc`.

use super::{Match, Pattern};
use alloc::vec::Vec;

pub(super) fn find(password: &[char]) -> Vec<Match> {
    let mut matches = Vec::new();
    let mut start = 0;
    while start < password.len() {
        let Some((base_len, count)) = repeated_prefix(&password[start..]) else {
            start += 1;
            continue;
        };
        let end = start + base_len * count;
        matches.push(Match {
            start,
            end,
            pattern: Pattern::Repeat { base_len, count },
        });
        start = end;
    }
    matches
}

/// Finds the length of the group repeated at the start of `text`, and how many times it is there.
///
/// This is what the shortest group (`^(.+?)\1+`) or the longest one (`^(.+)\1+`) matches,
/// whichever covers the most characters: `a` in `aaaaa`, but `aab` in `aabaab`.
fn repeated_prefix(text: &[char]) -> Option<(usize, usize)> {
    // like `.` in a regex, groups do not contain line terminators
    let max_len = text
        .iter()
        .position(|c| matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}'))
        .unwrap_or(text.len())
        .min(text.len() / 2);
    let is_repeated = |len: &usize| text[..*len] == text[*len..*len * 2];
    let count = |len| {
        text.chunks_exact(len)
            .take_while(|group| *group == &text[..len])
            .count()
    };

    let shortest = (1..=max_len).find(is_repeated)?;
    let longest = (shortest..=max_len).rfind(is_repeated)?;
    let covered = longest * count(longest);
    if covered <= shortest * count(shortest) {
        return Some((shortest, count(shortest)));
    }
    // the longest group can itself be a repetition: `aabaab` in `aabaabaabaab`
    let base_len = (1..=longest).find(|&len| covered % len == 0 && count(len) * len >= covered)?;
    Some((base_len, covered / base_len))
}
