//! Compares the public results with those of the original implementation.

use serde::Deserialize;
use zxcvbn_const::{Attack, Estimator, zxcvbn};

#[derive(Deserialize)]
struct Reference {
    password: String,
    user_inputs: Vec<String>,
    score: u8,
    feedback: ReferenceFeedback,
    crack_times_display: ReferenceCrackTimes,
}

#[derive(Deserialize)]
struct ReferenceFeedback {
    warning: String,
    suggestions: Vec<String>,
}

#[derive(Debug, Deserialize, PartialEq)]
struct ReferenceCrackTimes {
    online_throttling_100_per_hour: String,
    online_no_throttling_10_per_second: String,
    offline_slow_hashing_1e4_per_second: String,
    offline_fast_hashing_1e10_per_second: String,
}

#[test]
fn results_are_the_same_as_the_reference() {
    for line in include_str!("fixtures/results.jsonl").lines() {
        let reference: Reference = serde_json::from_str(line).unwrap();
        let password = &reference.password;
        let user_inputs: Vec<&str> = reference.user_inputs.iter().map(|s| &**s).collect();
        // `reference/generate.js` uses this year
        let estimate = Estimator::new(&user_inputs)
            .reference_year(2026)
            .max_len(usize::MAX)
            .estimate(password);

        assert_eq!(estimate.score() as u8, reference.score, "{password:?}");

        let feedback = estimate.feedback();
        let warning = feedback.as_ref().and_then(|f| f.warning);
        let warning = warning.map(|w| w.to_string()).unwrap_or_default();
        assert_eq!(warning, reference.feedback.warning, "{password:?}");
        let suggestions = feedback.map(|f| f.suggestions).unwrap_or_default();
        let suggestions: Vec<_> = suggestions.iter().map(ToString::to_string).collect();
        assert_eq!(suggestions, reference.feedback.suggestions, "{password:?}");

        let crack_time = |attack| estimate.crack_time(attack).to_string();
        let crack_times = ReferenceCrackTimes {
            online_throttling_100_per_hour: crack_time(Attack::OnlineThrottled),
            online_no_throttling_10_per_second: crack_time(Attack::OnlineUnthrottled),
            offline_slow_hashing_1e4_per_second: crack_time(Attack::OfflineSlowHash),
            offline_fast_hashing_1e10_per_second: crack_time(Attack::OfflineFastHash),
        };
        assert_eq!(crack_times, reference.crack_times_display, "{password:?}");

        let tokens: String = estimate.matches().iter().map(|m| m.token).collect();
        assert_eq!(tokens, *password);
        for m in estimate.matches() {
            assert_eq!(m.token, &password[m.range.clone()]);
        }
    }
}

#[test]
fn accepts_any_string() {
    for password in [
        "\0",
        "\0\0\0\0",
        "\n",
        "\n\n",
        "\u{130}",
        "ẞß",
        "ﬀ",
        "日本語日本語",
        "👨‍👩‍👧‍👦",
        "\u{301}\u{301}",
        "٣٣٣٣",
        "9999",
        "0000",
        "12345678",
    ] {
        let estimate = zxcvbn(password, &["", "ẞß", "\0"]);
        assert!(estimate.guesses() >= 1.0, "{password:?}");
        let tokens: String = estimate.matches().iter().map(|m| m.token).collect();
        assert_eq!(tokens, password);
    }
}

#[test]
fn accepts_any_reference_year() {
    for year in [i32::MIN, -1, 0, i32::MAX] {
        for password in ["1991", "111991", "11/11/1991"] {
            let estimate = Estimator::default().reference_year(year).estimate(password);
            assert!(estimate.guesses() >= 1.0, "{year}: {password}");
        }
    }
}

#[test]
fn ignores_the_end_of_long_passwords() {
    let password = "é1".repeat(Estimator::DEFAULT_MAX_LEN);
    let start = |len: usize| &password[..len / 2 * "é1".len()];
    let default = Estimator::default();
    assert_eq!(zxcvbn(&password, &[]), default.estimate(start(100)));

    let all = default.clone().max_len(usize::MAX);
    for len in [0, 2, 50, 150, 200] {
        let limited = default.clone().max_len(len);
        assert_eq!(limited.estimate(&password), all.estimate(start(len)));
    }
}
