//! Generates the dictionary lookup tables read by `src/dictionary/mod.rs`.

use std::collections::HashSet;
use std::ops::RangeInclusive;
use std::path::Path;
use std::{env, fs};

#[path = "src/dictionary/alphabet.rs"]
mod alphabet;

/// Word lists, most common word first. Same order as `DICTIONARIES` in the crate.
const DICTIONARIES: [&str; 6] = [
    "passwords",
    "english_wiki",
    "female_names",
    "male_names",
    "surnames",
    "us_tv_and_film",
];

/// No word can be longer than this. Same as in the crate.
const MAX_WORD_LEN: usize = 24;

struct Word {
    text: String,
    rank: u16,
    dictionary: u8,
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=src/dictionary/alphabet.rs");
    println!("cargo:rerun-if-changed=data");

    let words = read_words();
    let out_dir = env::var_os("OUT_DIR").expect("OUT_DIR is set by cargo");
    let out_dir = Path::new(&out_dir);
    // same tables as in the crate
    write_table::<6>(out_dir, &words, 1..=8);
    write_table::<9>(out_dir, &words, 9..=12);
    write_table::<12>(out_dir, &words, 13..=16);
    write_table::<18>(out_dir, &words, 17..=MAX_WORD_LEN);
}

/// Reads all the dictionaries, checking what the crate assumes about their words.
fn read_words() -> Vec<Word> {
    let mut words = Vec::new();
    let mut seen = HashSet::new();
    for (dictionary, name) in (0..).zip(DICTIONARIES) {
        let path = format!("data/{name}.txt");
        let content = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
        for (i, text) in content.lines().enumerate() {
            assert!(
                (1..=MAX_WORD_LEN).contains(&text.len()),
                "{path}: {text:?} is not 1 to {MAX_WORD_LEN} bytes long"
            );
            assert!(
                seen.insert(text.to_owned()),
                "{path}: {text:?} is already in a dictionary"
            );
            words.push(Word {
                text: text.to_owned(),
                rank: u16::try_from(i + 1).expect("ranks fit in 16 bits"),
                dictionary,
            });
        }
    }
    words
}

/// Writes the columns of the table of words whose length is in `lengths`, sorted by key.
fn write_table<const K: usize>(out_dir: &Path, words: &[Word], lengths: RangeInclusive<usize>) {
    let mut rows: Vec<([u8; K], &Word)> = words
        .iter()
        .filter(|word| lengths.contains(&word.text.len()))
        .map(|word| {
            let key = pack(&word.text)
                .unwrap_or_else(|| panic!("{:?} has a character missing from ALPHABET", word.text));
            (key, word)
        })
        .collect();
    rows.sort_unstable_by_key(|(key, _)| *key);

    let write = |column: &str, bytes: Vec<u8>| {
        let path = out_dir.join(format!("words{K}.{column}"));
        fs::write(&path, bytes).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    };
    write("keys", rows.iter().flat_map(|(key, _)| *key).collect());
    write(
        "ranks",
        rows.iter()
            .flat_map(|(_, word)| word.rank.to_le_bytes())
            .collect(),
    );
    write(
        "dictionaries",
        rows.iter().map(|(_, word)| word.dictionary).collect(),
    );
}

/// Packs the 6-bit codes of a word, starting from the high bits. The rest of the key is zeros.
///
/// Keys are thus in the same order as words, and a word is before those that it starts.
fn pack<const K: usize>(word: &str) -> Option<[u8; K]> {
    let mut key = [0; K];
    for (i, c) in word.bytes().enumerate() {
        let code = alphabet::code(c)?;
        for bit in (0..6).filter(|bit| code >> (5 - bit) & 1 == 1) {
            let position = i * 6 + bit;
            key[position / 8] |= 0x80 >> (position % 8);
        }
    }
    Some(key)
}
