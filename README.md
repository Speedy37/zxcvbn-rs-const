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
| Slowest 100 characters found[^slowest] |     440 µs |      11,000 µs |  47,000 µs |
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

## Complexity

For a password of `n` characters:

| Step                                   | Time                                                          |
| -------------------------------------- | ------------------------------------------------------------- |
| Common words, also reversed            | `O(n)`: words have at most 24 characters                      |
| Words with replaced letters            | `O(n)`, times the ways to read the characters as a word       |
| Keyboard patterns, sequences and years | `O(n)`                                                        |
| Dates                                  | `O(n²)` if there are only digits                              |
| Repeats                                | `O(n²)` in general, `O(n³)` at worst                          |
| Easiest sequence of these patterns     | `O(n² s²)`, with `s` the number of sequences kept at each end |

`s` could reach `n`, but it stays small: each additional part multiplies the guesses by 10,000.

In practice, the time grows at most like `n²`, and is bounded as only the first 100 characters are
taken into account, unless `Estimator::max_len` is changed:

| Password                   | 12 characters |    25 |     50 |    100 |
| -------------------------- | ------------: | ----: | -----: | -----: |
| Common words               |          5 µs | 11 µs |  27 µs |  90 µs |
| Random                     |          5 µs | 11 µs |  22 µs |  58 µs |
| Digits, with many dates    |         15 µs | 42 µs |  81 µs | 240 µs |
| `aaaa…`                    |          9 µs | 26 µs |  64 µs | 210 µs |
| All replacement characters |          9 µs | 72 µs | 163 µs | 218 µs |
| Slowest found[^slowest]    |         15 µs | 38 µs |  95 µs | 404 µs |

[^slowest]: By a random search among passwords of 100 characters, mostly made of `1`. It is the first
    one of the slow passwords in `reference/generate.js`.

Words given by the caller are searched like the common ones, but neither their number nor their length
is limited: 300 words chosen to be slow can take 7 ms. Do not give long texts written by the user.

## Differences with the JavaScript version

- Only the first 100 characters of a password are taken into account: see `Estimator::max_len`.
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
