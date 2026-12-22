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

## Benchmarks

Time to estimate a password, with its feedback:

| Password                               | This crate | `zxcvbn` 3.1.2 | JavaScript |
| -------------------------------------- | ---------: | -------------: | ---------: |
| `password1`                            |     7.7 µs |          40 µs |     173 µs |
| `r0sebudmaelstrom11/20/91aaaa`         |      21 µs |         340 µs |   2,200 µs |
| 100 letters and spaces (common words)  |      93 µs |       5,700 µs |  23,000 µs |
| First call, `password1`                |    0.14 ms |          13 ms |      69 ms |

This crate has nothing to set up: its first call is only slower because the system maps the code and
the parts of the tables that it uses. The others first build their dictionaries, and JavaScript also
loads the script.

Size:

|                                        | This crate | `zxcvbn` 3.1.2 | JavaScript |
| -------------------------------------- | ---------: | -------------: | ---------: |
| Added to a native program              |     1.0 MB |         3.2 MB |          - |
| WebAssembly module or script, gzipped  |     598 kB |         905 kB |     398 kB |

Measured in December 2026 on an AMD Ryzen 9 5950X, on Linux (WSL 2), with Rust 1.100 and Node.js 22.
Times are the best of several runs, except for the first call, which is the median of new processes.
Native programs use the default release profile, and WebAssembly modules `opt-level = "s"` and LTO.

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
