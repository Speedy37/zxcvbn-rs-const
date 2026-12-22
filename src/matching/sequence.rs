//! Characters at a constant distance from each other, such as `abc` or `9753`.

use super::{Match, Pattern};
use alloc::vec::Vec;

/// Characters further apart are not a sequence.
const MAX_DELTA: u32 = 5;

pub(super) fn find(password: &[char]) -> Vec<Match> {
    let delta =
        |i: usize| i64::from(u32::from(password[i])) - i64::from(u32::from(password[i - 1]));

    let mut matches = Vec::new();
    let mut start = 0;
    // sequences share the character between them: `abcb` is `abc` then `cb`
    while start + 1 < password.len() {
        let step = delta(start + 1);
        let end = (start + 2..password.len())
            .find(|&i| delta(i) != step)
            .unwrap_or(password.len());
        let distance = step.unsigned_abs();
        if (1..=u64::from(MAX_DELTA)).contains(&distance) && (end - start > 2 || distance == 1) {
            matches.push(Match {
                start,
                end,
                pattern: Pattern::Sequence {
                    ascending: step > 0,
                },
            });
        }
        start = end - 1;
    }
    matches
}
