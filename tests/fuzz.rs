//! Estimates random passwords, with random options.
//!
//! `FUZZ_COUNT` is the number of passwords, and `FUZZ_SEED` changes them.

use std::env;
use std::panic;
use zxcvbn_const::{Attack, Estimator};

/// xorshift64
struct Random(u64);

impl Random {
    fn below(&mut self, end: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        ((self.0 >> 32) % end as u64) as usize
    }

    fn pick<T: Copy>(&mut self, items: &[T]) -> T {
        items[self.below(items.len())]
    }

    fn char(&mut self, end: u32) -> char {
        char::from_u32(self.below(end as usize) as u32).unwrap_or('\0')
    }

    /// Something that a matcher could find, or that is unusual.
    fn part(&mut self, words: &[&str]) -> String {
        // some are several characters once in lowercase or uppercase
        const UNUSUAL: [&str; 10] = [
            "\0",
            "\n",
            "\u{2028}",
            "\u{130}",
            "ß",
            "ẞ",
            "ﬀ",
            "\u{301}",
            "٣",
            "👨‍👩‍👧",
        ];
        const SEPARATORS: [&str; 5] = ["", "/", "-", " ", "\u{3000}"];
        match self.below(9) {
            0 | 1 => self.pick(words).into(),
            2 => self.pick(words).to_uppercase(),
            3 => self.pick(words).chars().rev().collect(),
            4 => {
                let separator = self.pick(&SEPARATORS);
                let (day, month, year) = (self.below(32), self.below(13), self.below(2100));
                format!("{day}{separator}{month}{separator}{year}")
            }
            5 => {
                let characters = "4@8({[<3691!|70$5+%2".chars();
                characters.skip(self.below(20)).collect()
            }
            6 => self.char(0x7f).to_string().repeat(1 + self.below(40)),
            7 => self.char(0x11_0000).into(),
            _ => self.pick(&UNUSUAL).into(),
        }
    }

    fn text(&mut self, words: &[&str], max_parts: usize) -> String {
        let count = self.below(max_parts + 1);
        let text: String = (0..count).map(|_| self.part(words)).collect();
        text.repeat(1 + self.below(6) / 4)
    }
}

fn setting(name: &str, default: u64) -> u64 {
    env::var(name).map_or(default, |value| value.parse().expect(name))
}

#[test]
fn random_passwords() {
    let words: Vec<&str> = include_str!("../data/passwords.txt").lines().collect();
    let seed = setting("FUZZ_SEED", 1);
    // well spread, and never 0
    let mut random = Random(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);

    for _ in 0..setting("FUZZ_COUNT", 2_000) {
        let password = random.text(&words, 6);
        let user_inputs: Vec<String> = (0..random.below(4))
            .map(|_| random.text(&words, 2))
            .collect();
        let user_inputs: Vec<&str> = user_inputs.iter().map(|word| &**word).collect();
        let year = random.pick(&[2026, 2026, 1000, 0, -1, i32::MIN, i32::MAX]);
        let max_len = random.pick(&[100, 100, 0, 1, 2, 150, usize::MAX]);

        let check = || {
            let estimate = Estimator::new(&user_inputs)
                .reference_year(year)
                .max_len(max_len)
                .estimate(&password);
            assert!(estimate.guesses().is_finite() && estimate.guesses() >= 1.0);
            assert!(estimate.matches().iter().all(|m| m.guesses >= 1.0));
            let tokens: String = estimate.matches().iter().map(|m| m.token).collect();
            assert_eq!(tokens, password.chars().take(max_len).collect::<String>());
            let _ = estimate.feedback();
            let _ = estimate.crack_time(Attack::OfflineSlowHash).to_string();
        };
        assert!(
            panic::catch_unwind(check).is_ok(),
            "failed for {password:?}, {user_inputs:?}, year {year}, max_len {max_len}"
        );
    }
}
