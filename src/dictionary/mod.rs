//! Words ranked by frequency, looked up in tables that `build.rs` generates from `data/*.txt`.

mod alphabet;

use core::cmp::Ordering;
use core::ops::Range;

/// A list of common words.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub enum Dictionary {
    /// Common passwords.
    Passwords,
    /// Words of the English Wikipedia.
    English,
    /// Female first names.
    FemaleNames,
    /// Male first names.
    MaleNames,
    /// Surnames.
    Surnames,
    /// Words of US television and film.
    UsTvAndFilm,
    /// Words given by the caller, such as the name of the user.
    UserInputs,
}

/// The generated dictionaries, in the order `build.rs` numbers them.
const DICTIONARIES: [Dictionary; 6] = [
    Dictionary::Passwords,
    Dictionary::English,
    Dictionary::FemaleNames,
    Dictionary::MaleNames,
    Dictionary::Surnames,
    Dictionary::UsTvAndFilm,
];

/// Words packed into `K` bytes, with 6 bits for the code of each character.
///
/// The columns are kept apart, and the keys sorted, so that they compress well.
struct WordTable<const K: usize> {
    /// Sorted keys of `K` bytes.
    keys: &'static [u8],
    /// Rank (`u16`) of the word of each key in its dictionary.
    ranks: &'static [u8],
    /// Index in `DICTIONARIES` of the dictionary of each key.
    dictionaries: &'static [u8],
    /// For each code, index of the first word whose first character has this code or a higher one.
    starts: [u32; CODE_COUNT + 1],
}

/// Where the code of a character is in a key.
#[derive(Clone, Copy)]
struct CodeLocation {
    /// The first of the two bytes that contain it.
    byte: usize,
    /// Number of bits before it in these bytes.
    shift: usize,
}

/// Codes have 6 bits.
const CODE_COUNT: usize = 1 << 6;

macro_rules! word_table {
    ($key_len:literal) => {
        WordTable::<$key_len>::new(
            include_bytes!(concat!(env!("OUT_DIR"), "/words", $key_len, ".keys")),
            include_bytes!(concat!(env!("OUT_DIR"), "/words", $key_len, ".ranks")),
            include_bytes!(concat!(
                env!("OUT_DIR"),
                "/words",
                $key_len,
                ".dictionaries"
            )),
        )
    };
}

// words of up to 8, 12, 16 and 24 characters
static WORDS_8: WordTable<6> = word_table!(6);
static WORDS_12: WordTable<9> = word_table!(9);
static WORDS_16: WordTable<12> = word_table!(12);
static WORDS_24: WordTable<18> = word_table!(18);

impl<const K: usize> WordTable<K> {
    const fn new(keys: &'static [u8], ranks: &'static [u8], dictionaries: &'static [u8]) -> Self {
        let mut starts = [0; CODE_COUNT + 1];
        let mut code = 0;
        while code <= CODE_COUNT {
            let (mut start, mut end) = (0, dictionaries.len());
            while start < end {
                let middle = start + (end - start) / 2;
                // the first code is in the high bits of the key
                if ((keys[middle * K] >> 2) as usize) < code {
                    start = middle + 1;
                } else {
                    end = middle;
                }
            }
            starts[code] = start as u32;
            code += 1;
        }
        WordTable {
            keys,
            ranks,
            dictionaries,
            starts,
        }
    }

    const fn len(&self) -> usize {
        self.dictionaries.len()
    }

    /// Finds where the code of a character is in the keys, or `None` if they are too short.
    ///
    /// This is the same for all words, so that searches only do it once.
    fn locate(position: usize) -> Option<CodeLocation> {
        let bit = position * 6;
        if bit >= K * 8 {
            return None;
        }
        // the last code is in a single byte: also read the one before
        let byte = (bit / 8).min(K - 2);
        Some(CodeLocation {
            byte,
            shift: bit - byte * 8,
        })
    }

    /// Code of a character of a word, or 0 after its end.
    #[inline]
    fn code(&self, word: usize, location: CodeLocation) -> u8 {
        let byte = word * K + location.byte;
        let bytes = u16::from_be_bytes([self.keys[byte], self.keys[byte + 1]]);
        (bytes << location.shift >> 10) as u8
    }

    /// Among `words`, which all start with the same `position` characters, finds those whose next
    /// character has this code.
    ///
    /// This is the hottest function. `binary_search_by_key` then `partition_point` on each side
    /// would be simpler, but made estimates of typical passwords 60% slower.
    fn narrow(&self, words: &mut Range<usize>, position: usize, code: u8) {
        if position == 0 {
            // `words` are all the words: this would be the slowest search
            let start = |code: usize| self.starts[code] as usize;
            *words = start(usize::from(code))..start(usize::from(code) + 1);
            return;
        }
        let Some(location) = Self::locate(position) else {
            *words = 0..0;
            return;
        };
        // a single search is enough if no word matches, or else to get closer to both ends
        let Range { mut start, mut end } = *words;
        while start < end {
            let middle = start + (end - start) / 2;
            match self.code(middle, location).cmp(&code) {
                Ordering::Less => start = middle + 1,
                Ordering::Greater => end = middle,
                Ordering::Equal => {
                    start = partition_point(start..middle, |word| self.code(word, location) < code);
                    end =
                        partition_point(middle + 1..end, |word| self.code(word, location) == code);
                    break;
                }
            }
        }
        *words = start..end;
    }

    /// Among `words`, which all start with the same `len` characters, finds the one that has no
    /// others.
    fn get(&self, words: &Range<usize>, len: usize) -> Option<(Dictionary, u16)> {
        // it is before those that it starts
        let word = words.start;
        let is_longer = || Self::locate(len).is_some_and(|next| self.code(word, next) != 0);
        if words.is_empty() || is_longer() {
            return None;
        }
        let rank = u16::from_le_bytes([self.ranks[word * 2], self.ranks[word * 2 + 1]]);
        Some((DICTIONARIES[usize::from(self.dictionaries[word])], rank))
    }
}

/// Finds the first index that does not match the predicate, all those that do being before.
fn partition_point(range: Range<usize>, predicate: impl Fn(usize) -> bool) -> usize {
    let Range { mut start, mut end } = range;
    while start < end {
        let middle = start + (end - start) / 2;
        if predicate(middle) {
            start = middle + 1;
        } else {
            end = middle;
        }
    }
    start
}

/// The words that start with some characters, which are given one at a time.
#[derive(Clone)]
pub(crate) struct Prefix {
    len: usize,
    words_8: Range<usize>,
    words_12: Range<usize>,
    words_16: Range<usize>,
    words_24: Range<usize>,
}

impl Prefix {
    /// All the words.
    pub(crate) const EMPTY: Self = Prefix {
        len: 0,
        words_8: 0..WORDS_8.len(),
        words_12: 0..WORDS_12.len(),
        words_16: 0..WORDS_16.len(),
        words_24: 0..WORDS_24.len(),
    };

    /// Only keeps the words whose next character is `c`.
    pub(crate) fn push(&mut self, c: char) {
        // no word has the code 0 before its end
        let code = u8::try_from(c).ok().and_then(alphabet::code);
        let Some(code) = code else {
            *self = Prefix {
                len: self.len + 1,
                words_8: 0..0,
                words_12: 0..0,
                words_16: 0..0,
                words_24: 0..0,
            };
            return;
        };
        WORDS_8.narrow(&mut self.words_8, self.len, code);
        WORDS_12.narrow(&mut self.words_12, self.len, code);
        WORDS_16.narrow(&mut self.words_16, self.len, code);
        WORDS_24.narrow(&mut self.words_24, self.len, code);
        self.len += 1;
    }

    /// Whether no word starts with these characters.
    pub(crate) fn is_dead_end(&self) -> bool {
        self.words_8.is_empty()
            && self.words_12.is_empty()
            && self.words_16.is_empty()
            && self.words_24.is_empty()
    }

    /// The dictionary that contains the word made of these characters, and its rank there: 1 is
    /// the most common word.
    ///
    /// A word is in at most one dictionary.
    pub(crate) fn word(&self) -> Option<(Dictionary, u16)> {
        WORDS_8
            .get(&self.words_8, self.len)
            .or_else(|| WORDS_12.get(&self.words_12, self.len))
            .or_else(|| WORDS_16.get(&self.words_16, self.len))
            .or_else(|| WORDS_24.get(&self.words_24, self.len))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lookup(word: &str) -> Option<(Dictionary, u16)> {
        let mut prefix = Prefix::EMPTY;
        word.chars().for_each(|c| prefix.push(c));
        prefix.word()
    }

    #[test]
    fn lookup_finds_every_word() {
        for (dictionary, words) in [
            (
                Dictionary::Passwords,
                include_str!("../../data/passwords.txt"),
            ),
            (
                Dictionary::English,
                include_str!("../../data/english_wiki.txt"),
            ),
            (
                Dictionary::FemaleNames,
                include_str!("../../data/female_names.txt"),
            ),
            (
                Dictionary::MaleNames,
                include_str!("../../data/male_names.txt"),
            ),
            (
                Dictionary::Surnames,
                include_str!("../../data/surnames.txt"),
            ),
            (
                Dictionary::UsTvAndFilm,
                include_str!("../../data/us_tv_and_film.txt"),
            ),
        ] {
            for (word, rank) in words.lines().zip(1..) {
                assert_eq!(lookup(word), Some((dictionary, rank)), "{word}");
            }
        }
    }

    #[test]
    fn lookup_rejects_other_strings() {
        for word in [
            "",
            "\0",
            "password\0",
            "abc123\0",
            "Password",
            "pässword",
            "password ",
            "notaword",
            "verwaltungsgemeinschafts",
            "verwaltungsgemeinschaftsx",
        ] {
            assert_eq!(lookup(word), None, "{word:?}");
        }
    }
}
