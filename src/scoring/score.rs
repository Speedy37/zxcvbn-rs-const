/// Strength of a password, from the number of guesses it needs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub enum Score {
    /// Too guessable: fewer than 10^3 guesses.
    Zero = 0,
    /// Very guessable, protects from throttled online attacks: fewer than 10^6 guesses.
    One = 1,
    /// Somewhat guessable, protects from unthrottled online attacks: fewer than 10^8 guesses.
    Two = 2,
    /// Safely unguessable, moderately protects from offline attacks on a slow hash: fewer than
    /// 10^10 guesses.
    Three = 3,
    /// Very unguessable, strongly protects from offline attacks on a slow hash.
    Four = 4,
}

impl Score {
    pub(crate) fn from_guesses(guesses: f64) -> Self {
        /// For the passwords whose guesses are just above a power of 10.
        const DELTA: f64 = 5.0;

        [
            (1e3, Score::Zero),
            (1e6, Score::One),
            (1e8, Score::Two),
            (1e10, Score::Three),
        ]
        .into_iter()
        .find(|(limit, _)| guesses < limit + DELTA)
        .map_or(Score::Four, |(_, score)| score)
    }
}
