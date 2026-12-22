//! Keys that are next to each other on a keyboard, such as `qwerty` or `7894`.

use super::{Match, Pattern};
use crate::keyboard::Keyboard;
use alloc::vec::Vec;

pub(super) fn find(password: &[char]) -> Vec<Match> {
    Keyboard::ALL
        .into_iter()
        .flat_map(|keyboard| find_on(keyboard, password))
        .collect()
}

fn find_on(keyboard: Keyboard, password: &[char]) -> Vec<Match> {
    let mut matches = Vec::new();
    let mut start = 0;
    while start < password.len() {
        let mut end = start + 1;
        let mut turns = 0;
        let mut shifted_count = usize::from(keyboard.is_shifted(password[start]));
        let mut last_direction = None;
        while let Some(&c) = password.get(end) {
            let Some(step) = keyboard.step(password[end - 1], c) else {
                break;
            };
            // the first direction counts as a turn
            turns += usize::from(last_direction != Some(step.direction));
            last_direction = Some(step.direction);
            shifted_count += usize::from(step.shifted);
            end += 1;
        }
        if end - start > 2 {
            matches.push(Match {
                start,
                end,
                pattern: Pattern::Spatial {
                    keyboard,
                    turns,
                    shifted_count,
                },
            });
        }
        start = end;
    }
    matches
}
