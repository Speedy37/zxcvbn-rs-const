use core::fmt;

/// How an attacker tries passwords.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Attack {
    /// On a service that limits the number of attempts: 100 per hour.
    OnlineThrottled,
    /// On a service that does not limit the number of attempts, or that the attacker outsmarts: 10
    /// per second.
    OnlineUnthrottled,
    /// On leaked passwords that use a slow hash function, such as bcrypt, scrypt or Argon2: 10^4
    /// per second.
    OfflineSlowHash,
    /// On leaked passwords that use a fast hash function, such as MD5 or SHA-256: 10^10 per second.
    OfflineFastHash,
}

/// The time needed to find a password.
///
/// It is displayed approximately, for example as `3 hours` or `centuries`.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct CrackTime {
    seconds: f64,
}

impl CrackTime {
    pub(crate) fn new(guesses: f64, attack: Attack) -> Self {
        let guesses_per_second = match attack {
            Attack::OnlineThrottled => 100.0 / 3600.0,
            Attack::OnlineUnthrottled => 10.0,
            Attack::OfflineSlowHash => 1e4,
            Attack::OfflineFastHash => 1e10,
        };
        CrackTime {
            seconds: guesses / guesses_per_second,
        }
    }

    /// Number of seconds.
    #[must_use]
    pub fn as_secs_f64(self) -> f64 {
        self.seconds
    }
}

impl fmt::Display for CrackTime {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        const MINUTE: f64 = 60.0;
        const HOUR: f64 = 60.0 * MINUTE;
        const DAY: f64 = 24.0 * HOUR;
        const MONTH: f64 = 31.0 * DAY;
        const YEAR: f64 = 12.0 * MONTH;
        const CENTURY: f64 = 100.0 * YEAR;

        if self.seconds < 1.0 {
            return f.write_str("less than a second");
        }
        let units = [
            (MINUTE, 1.0, "second"),
            (HOUR, MINUTE, "minute"),
            (DAY, HOUR, "hour"),
            (MONTH, DAY, "day"),
            (YEAR, MONTH, "month"),
            (CENTURY, YEAR, "year"),
        ];
        let Some((_, unit, name)) = units.into_iter().find(|(limit, ..)| self.seconds < *limit)
        else {
            return f.write_str("centuries");
        };
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "from 1 to 100"
        )]
        let count = (self.seconds / unit + 0.5) as u8;
        let plural = if count == 1 { "" } else { "s" };
        write!(f, "{count} {name}{plural}")
    }
}
