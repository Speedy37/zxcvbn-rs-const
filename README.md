# zxcvbn-rs-const

A Rust implementation of [zxcvbn](https://github.com/dropbox/zxcvbn), Dropbox's password strength
estimator. It finds common words, names, dates, keyboard patterns, repeats and sequences, and
estimates how many guesses an attacker needs.

```rust
use zxcvbn_rs_const::{Attack, Score, zxcvbn};

let estimate = zxcvbn("p4ssw0rd1991", &["alice", "example.com"]);
assert_eq!(estimate.score(), Score::One);
assert_eq!(estimate.crack_time(Attack::OfflineSlowHash).to_string(), "2 seconds");

let feedback = estimate.feedback().unwrap();
assert_eq!(
    feedback.warning.unwrap().to_string(),
    "This is similar to a commonly used password"
);
```

- No required dependencies, `no_std`, no unsafe code.
- Dictionaries are packed at build time into static tables: no setup on first use.
- Same results as the JavaScript version, which the tests use as a reference.

The `serde` feature implements `Serialize` for the results.

## Differences with the JavaScript version

- Only the first 100 characters of a password are taken into account.
- Years from 2020 to 2099 are recent years too, instead of only those from 1900 to 2019.
- The current year is not read from the clock: see `Estimator::reference_year`.
- Words like `constructor`, which are properties of JavaScript objects, are not in every dictionary.

## Layout

- `data/`: word lists, most common word first.
- `build.rs`: packs the word lists into the tables read by `src/dictionary`.
- `reference/`: the original JavaScript, and `generate.js`, which writes `tests/fixtures`
  (`node reference/generate.js`).

## Credits

Based on [zxcvbn](https://github.com/dropbox/zxcvbn) by Dan Wheeler and Dropbox, and on its port
[zxcvbn-rs](https://github.com/shssoichiro/zxcvbn-rs) by Josh Holmer. All are under the MIT license.
