//! Which keys are next to each other on common keyboards.

/// The unshifted then shifted ASCII characters of a key, the latter being 0 if there is none.
type Key = [u8; 2];

/// Marks a direction in which there is no neighbor.
const NO_KEY: Key = [0; 2];

/// A key and its `N` neighbors, in clockwise order.
type Row<const N: usize> = (Key, [Key; N]);

/// For each ASCII character, the index of the row of the key that types it, or `NO_ROW`.
type RowIndices = [u8; 128];

const NO_ROW: u8 = u8::MAX;

/// The layout of a keyboard.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub enum Keyboard {
    /// The most common layout.
    Qwerty,
    /// The Dvorak layout.
    Dvorak,
    /// The numeric keypad of PC keyboards.
    Keypad,
    /// The numeric keypad of Mac keyboards.
    MacKeypad,
}

/// How to go from a key to one of its neighbors.
pub(crate) struct Step {
    /// Index of the neighbor, in clockwise order.
    pub(crate) direction: usize,
    /// Whether shift is needed to type the character of the neighbor.
    pub(crate) shifted: bool,
}

impl Keyboard {
    pub(crate) const ALL: [Self; 4] = [Self::Qwerty, Self::Dvorak, Self::Keypad, Self::MacKeypad];

    /// Finds the key that types `c`, and its neighbors.
    fn key(self, c: char) -> Option<(Key, &'static [Key])> {
        fn find<const N: usize>(
            rows: &'static [Row<N>],
            indices: &RowIndices,
            c: char,
        ) -> Option<(Key, &'static [Key])> {
            let index = *indices.get(usize::try_from(u32::from(c)).ok()?)?;
            let (key, neighbors) = rows.get(usize::from(index))?;
            Some((*key, neighbors))
        }
        static QWERTY_INDICES: RowIndices = row_indices(&QWERTY);
        static DVORAK_INDICES: RowIndices = row_indices(&DVORAK);
        static KEYPAD_INDICES: RowIndices = row_indices(&KEYPAD);
        static MAC_KEYPAD_INDICES: RowIndices = row_indices(&MAC_KEYPAD);
        match self {
            Self::Qwerty => find(&QWERTY, &QWERTY_INDICES, c),
            Self::Dvorak => find(&DVORAK, &DVORAK_INDICES, c),
            Self::Keypad => find(&KEYPAD, &KEYPAD_INDICES, c),
            Self::MacKeypad => find(&MAC_KEYPAD, &MAC_KEYPAD_INDICES, c),
        }
    }

    /// Number of characters, and average number of neighbors of each.
    pub(crate) fn stats(self) -> (f64, f64) {
        const KEYBOARD: (f64, f64) = stats(&QWERTY);
        // slightly different for Macs, but close enough
        const NUMERIC_KEYPAD: (f64, f64) = stats(&KEYPAD);
        match self {
            Self::Qwerty | Self::Dvorak => KEYBOARD,
            Self::Keypad | Self::MacKeypad => NUMERIC_KEYPAD,
        }
    }

    /// Whether shift is needed to type `c`.
    pub(crate) fn is_shifted(self, c: char) -> bool {
        self.key(c).is_some_and(|(key, _)| is_shifted(key, c))
    }

    /// Goes from the key that types `from` to the one that types `to`, if it is next to it.
    pub(crate) fn step(self, from: char, to: char) -> Option<Step> {
        let (_, neighbors) = self.key(from)?;
        let (key, _) = self.key(to)?;
        Some(Step {
            direction: neighbors.iter().position(|neighbor| *neighbor == key)?,
            shifted: is_shifted(key, to),
        })
    }
}

/// Number of characters, and average number of neighbors of each.
const fn stats<const N: usize>(rows: &[Row<N>]) -> (f64, f64) {
    let (mut characters, mut neighbors) = (0, 0);
    let mut i = 0;
    while i < rows.len() {
        let (key, directions) = &rows[i];
        let key_characters = if key[1] == 0 { 1 } else { 2 };
        characters += key_characters;
        let mut direction = 0;
        while direction < N {
            if directions[direction][0] != 0 {
                neighbors += key_characters;
            }
            direction += 1;
        }
        i += 1;
    }
    (characters as f64, neighbors as f64 / characters as f64)
}

/// Finds the row of each character.
const fn row_indices<const N: usize>(rows: &[Row<N>]) -> RowIndices {
    let mut indices = [NO_ROW; 128];
    let mut i = 0;
    while i < rows.len() {
        let [unshifted, shifted] = rows[i].0;
        indices[unshifted as usize] = i as u8;
        if shifted != 0 {
            indices[shifted as usize] = i as u8;
        }
        i += 1;
    }
    indices
}

/// Whether shift is needed to type `c` with its key.
fn is_shifted(key: Key, c: char) -> bool {
    char::from(key[1]) == c
}

static QWERTY: [Row<6>; 47] = [
    (*b"`~", [NO_KEY, NO_KEY, NO_KEY, *b"1!", NO_KEY, NO_KEY]),
    (*b"1!", [*b"`~", NO_KEY, NO_KEY, *b"2@", *b"qQ", NO_KEY]),
    (*b"2@", [*b"1!", NO_KEY, NO_KEY, *b"3#", *b"wW", *b"qQ"]),
    (*b"3#", [*b"2@", NO_KEY, NO_KEY, *b"4$", *b"eE", *b"wW"]),
    (*b"4$", [*b"3#", NO_KEY, NO_KEY, *b"5%", *b"rR", *b"eE"]),
    (*b"5%", [*b"4$", NO_KEY, NO_KEY, *b"6^", *b"tT", *b"rR"]),
    (*b"6^", [*b"5%", NO_KEY, NO_KEY, *b"7&", *b"yY", *b"tT"]),
    (*b"7&", [*b"6^", NO_KEY, NO_KEY, *b"8*", *b"uU", *b"yY"]),
    (*b"8*", [*b"7&", NO_KEY, NO_KEY, *b"9(", *b"iI", *b"uU"]),
    (*b"9(", [*b"8*", NO_KEY, NO_KEY, *b"0)", *b"oO", *b"iI"]),
    (*b"0)", [*b"9(", NO_KEY, NO_KEY, *b"-_", *b"pP", *b"oO"]),
    (*b"-_", [*b"0)", NO_KEY, NO_KEY, *b"=+", *b"[{", *b"pP"]),
    (*b"=+", [*b"-_", NO_KEY, NO_KEY, NO_KEY, *b"]}", *b"[{"]),
    (*b"qQ", [NO_KEY, *b"1!", *b"2@", *b"wW", *b"aA", NO_KEY]),
    (*b"wW", [*b"qQ", *b"2@", *b"3#", *b"eE", *b"sS", *b"aA"]),
    (*b"eE", [*b"wW", *b"3#", *b"4$", *b"rR", *b"dD", *b"sS"]),
    (*b"rR", [*b"eE", *b"4$", *b"5%", *b"tT", *b"fF", *b"dD"]),
    (*b"tT", [*b"rR", *b"5%", *b"6^", *b"yY", *b"gG", *b"fF"]),
    (*b"yY", [*b"tT", *b"6^", *b"7&", *b"uU", *b"hH", *b"gG"]),
    (*b"uU", [*b"yY", *b"7&", *b"8*", *b"iI", *b"jJ", *b"hH"]),
    (*b"iI", [*b"uU", *b"8*", *b"9(", *b"oO", *b"kK", *b"jJ"]),
    (*b"oO", [*b"iI", *b"9(", *b"0)", *b"pP", *b"lL", *b"kK"]),
    (*b"pP", [*b"oO", *b"0)", *b"-_", *b"[{", *b";:", *b"lL"]),
    (*b"[{", [*b"pP", *b"-_", *b"=+", *b"]}", *b"'\"", *b";:"]),
    (*b"]}", [*b"[{", *b"=+", NO_KEY, *b"\\|", NO_KEY, *b"'\""]),
    (*b"\\|", [*b"]}", NO_KEY, NO_KEY, NO_KEY, NO_KEY, NO_KEY]),
    (*b"aA", [NO_KEY, *b"qQ", *b"wW", *b"sS", *b"zZ", NO_KEY]),
    (*b"sS", [*b"aA", *b"wW", *b"eE", *b"dD", *b"xX", *b"zZ"]),
    (*b"dD", [*b"sS", *b"eE", *b"rR", *b"fF", *b"cC", *b"xX"]),
    (*b"fF", [*b"dD", *b"rR", *b"tT", *b"gG", *b"vV", *b"cC"]),
    (*b"gG", [*b"fF", *b"tT", *b"yY", *b"hH", *b"bB", *b"vV"]),
    (*b"hH", [*b"gG", *b"yY", *b"uU", *b"jJ", *b"nN", *b"bB"]),
    (*b"jJ", [*b"hH", *b"uU", *b"iI", *b"kK", *b"mM", *b"nN"]),
    (*b"kK", [*b"jJ", *b"iI", *b"oO", *b"lL", *b",<", *b"mM"]),
    (*b"lL", [*b"kK", *b"oO", *b"pP", *b";:", *b".>", *b",<"]),
    (*b";:", [*b"lL", *b"pP", *b"[{", *b"'\"", *b"/?", *b".>"]),
    (*b"'\"", [*b";:", *b"[{", *b"]}", NO_KEY, NO_KEY, *b"/?"]),
    (*b"zZ", [NO_KEY, *b"aA", *b"sS", *b"xX", NO_KEY, NO_KEY]),
    (*b"xX", [*b"zZ", *b"sS", *b"dD", *b"cC", NO_KEY, NO_KEY]),
    (*b"cC", [*b"xX", *b"dD", *b"fF", *b"vV", NO_KEY, NO_KEY]),
    (*b"vV", [*b"cC", *b"fF", *b"gG", *b"bB", NO_KEY, NO_KEY]),
    (*b"bB", [*b"vV", *b"gG", *b"hH", *b"nN", NO_KEY, NO_KEY]),
    (*b"nN", [*b"bB", *b"hH", *b"jJ", *b"mM", NO_KEY, NO_KEY]),
    (*b"mM", [*b"nN", *b"jJ", *b"kK", *b",<", NO_KEY, NO_KEY]),
    (*b",<", [*b"mM", *b"kK", *b"lL", *b".>", NO_KEY, NO_KEY]),
    (*b".>", [*b",<", *b"lL", *b";:", *b"/?", NO_KEY, NO_KEY]),
    (*b"/?", [*b".>", *b";:", *b"'\"", NO_KEY, NO_KEY, NO_KEY]),
];

static DVORAK: [Row<6>; 47] = [
    (*b"`~", [NO_KEY, NO_KEY, NO_KEY, *b"1!", NO_KEY, NO_KEY]),
    (*b"1!", [*b"`~", NO_KEY, NO_KEY, *b"2@", *b"'\"", NO_KEY]),
    (*b"2@", [*b"1!", NO_KEY, NO_KEY, *b"3#", *b",<", *b"'\""]),
    (*b"3#", [*b"2@", NO_KEY, NO_KEY, *b"4$", *b".>", *b",<"]),
    (*b"4$", [*b"3#", NO_KEY, NO_KEY, *b"5%", *b"pP", *b".>"]),
    (*b"5%", [*b"4$", NO_KEY, NO_KEY, *b"6^", *b"yY", *b"pP"]),
    (*b"6^", [*b"5%", NO_KEY, NO_KEY, *b"7&", *b"fF", *b"yY"]),
    (*b"7&", [*b"6^", NO_KEY, NO_KEY, *b"8*", *b"gG", *b"fF"]),
    (*b"8*", [*b"7&", NO_KEY, NO_KEY, *b"9(", *b"cC", *b"gG"]),
    (*b"9(", [*b"8*", NO_KEY, NO_KEY, *b"0)", *b"rR", *b"cC"]),
    (*b"0)", [*b"9(", NO_KEY, NO_KEY, *b"[{", *b"lL", *b"rR"]),
    (*b"[{", [*b"0)", NO_KEY, NO_KEY, *b"]}", *b"/?", *b"lL"]),
    (*b"]}", [*b"[{", NO_KEY, NO_KEY, NO_KEY, *b"=+", *b"/?"]),
    (*b"'\"", [NO_KEY, *b"1!", *b"2@", *b",<", *b"aA", NO_KEY]),
    (*b",<", [*b"'\"", *b"2@", *b"3#", *b".>", *b"oO", *b"aA"]),
    (*b".>", [*b",<", *b"3#", *b"4$", *b"pP", *b"eE", *b"oO"]),
    (*b"pP", [*b".>", *b"4$", *b"5%", *b"yY", *b"uU", *b"eE"]),
    (*b"yY", [*b"pP", *b"5%", *b"6^", *b"fF", *b"iI", *b"uU"]),
    (*b"fF", [*b"yY", *b"6^", *b"7&", *b"gG", *b"dD", *b"iI"]),
    (*b"gG", [*b"fF", *b"7&", *b"8*", *b"cC", *b"hH", *b"dD"]),
    (*b"cC", [*b"gG", *b"8*", *b"9(", *b"rR", *b"tT", *b"hH"]),
    (*b"rR", [*b"cC", *b"9(", *b"0)", *b"lL", *b"nN", *b"tT"]),
    (*b"lL", [*b"rR", *b"0)", *b"[{", *b"/?", *b"sS", *b"nN"]),
    (*b"/?", [*b"lL", *b"[{", *b"]}", *b"=+", *b"-_", *b"sS"]),
    (*b"=+", [*b"/?", *b"]}", NO_KEY, *b"\\|", NO_KEY, *b"-_"]),
    (*b"\\|", [*b"=+", NO_KEY, NO_KEY, NO_KEY, NO_KEY, NO_KEY]),
    (*b"aA", [NO_KEY, *b"'\"", *b",<", *b"oO", *b";:", NO_KEY]),
    (*b"oO", [*b"aA", *b",<", *b".>", *b"eE", *b"qQ", *b";:"]),
    (*b"eE", [*b"oO", *b".>", *b"pP", *b"uU", *b"jJ", *b"qQ"]),
    (*b"uU", [*b"eE", *b"pP", *b"yY", *b"iI", *b"kK", *b"jJ"]),
    (*b"iI", [*b"uU", *b"yY", *b"fF", *b"dD", *b"xX", *b"kK"]),
    (*b"dD", [*b"iI", *b"fF", *b"gG", *b"hH", *b"bB", *b"xX"]),
    (*b"hH", [*b"dD", *b"gG", *b"cC", *b"tT", *b"mM", *b"bB"]),
    (*b"tT", [*b"hH", *b"cC", *b"rR", *b"nN", *b"wW", *b"mM"]),
    (*b"nN", [*b"tT", *b"rR", *b"lL", *b"sS", *b"vV", *b"wW"]),
    (*b"sS", [*b"nN", *b"lL", *b"/?", *b"-_", *b"zZ", *b"vV"]),
    (*b"-_", [*b"sS", *b"/?", *b"=+", NO_KEY, NO_KEY, *b"zZ"]),
    (*b";:", [NO_KEY, *b"aA", *b"oO", *b"qQ", NO_KEY, NO_KEY]),
    (*b"qQ", [*b";:", *b"oO", *b"eE", *b"jJ", NO_KEY, NO_KEY]),
    (*b"jJ", [*b"qQ", *b"eE", *b"uU", *b"kK", NO_KEY, NO_KEY]),
    (*b"kK", [*b"jJ", *b"uU", *b"iI", *b"xX", NO_KEY, NO_KEY]),
    (*b"xX", [*b"kK", *b"iI", *b"dD", *b"bB", NO_KEY, NO_KEY]),
    (*b"bB", [*b"xX", *b"dD", *b"hH", *b"mM", NO_KEY, NO_KEY]),
    (*b"mM", [*b"bB", *b"hH", *b"tT", *b"wW", NO_KEY, NO_KEY]),
    (*b"wW", [*b"mM", *b"tT", *b"nN", *b"vV", NO_KEY, NO_KEY]),
    (*b"vV", [*b"wW", *b"nN", *b"sS", *b"zZ", NO_KEY, NO_KEY]),
    (*b"zZ", [*b"vV", *b"sS", *b"-_", NO_KEY, NO_KEY, NO_KEY]),
];

static KEYPAD: [Row<8>; 15] = [
    (
        *b"/\0",
        [
            NO_KEY, NO_KEY, NO_KEY, NO_KEY, *b"*\0", *b"9\0", *b"8\0", *b"7\0",
        ],
    ),
    (
        *b"*\0",
        [
            *b"/\0", NO_KEY, NO_KEY, NO_KEY, *b"-\0", *b"+\0", *b"9\0", *b"8\0",
        ],
    ),
    (
        *b"-\0",
        [
            *b"*\0", NO_KEY, NO_KEY, NO_KEY, NO_KEY, NO_KEY, *b"+\0", *b"9\0",
        ],
    ),
    (
        *b"7\0",
        [
            NO_KEY, NO_KEY, NO_KEY, *b"/\0", *b"8\0", *b"5\0", *b"4\0", NO_KEY,
        ],
    ),
    (
        *b"8\0",
        [
            *b"7\0", NO_KEY, *b"/\0", *b"*\0", *b"9\0", *b"6\0", *b"5\0", *b"4\0",
        ],
    ),
    (
        *b"9\0",
        [
            *b"8\0", *b"/\0", *b"*\0", *b"-\0", *b"+\0", NO_KEY, *b"6\0", *b"5\0",
        ],
    ),
    (
        *b"+\0",
        [
            *b"9\0", *b"*\0", *b"-\0", NO_KEY, NO_KEY, NO_KEY, NO_KEY, *b"6\0",
        ],
    ),
    (
        *b"4\0",
        [
            NO_KEY, NO_KEY, *b"7\0", *b"8\0", *b"5\0", *b"2\0", *b"1\0", NO_KEY,
        ],
    ),
    (
        *b"5\0",
        [
            *b"4\0", *b"7\0", *b"8\0", *b"9\0", *b"6\0", *b"3\0", *b"2\0", *b"1\0",
        ],
    ),
    (
        *b"6\0",
        [
            *b"5\0", *b"8\0", *b"9\0", *b"+\0", NO_KEY, NO_KEY, *b"3\0", *b"2\0",
        ],
    ),
    (
        *b"1\0",
        [
            NO_KEY, NO_KEY, *b"4\0", *b"5\0", *b"2\0", *b"0\0", NO_KEY, NO_KEY,
        ],
    ),
    (
        *b"2\0",
        [
            *b"1\0", *b"4\0", *b"5\0", *b"6\0", *b"3\0", *b".\0", *b"0\0", NO_KEY,
        ],
    ),
    (
        *b"3\0",
        [
            *b"2\0", *b"5\0", *b"6\0", NO_KEY, NO_KEY, NO_KEY, *b".\0", *b"0\0",
        ],
    ),
    (
        *b".\0",
        [
            *b"0\0", *b"2\0", *b"3\0", NO_KEY, NO_KEY, NO_KEY, NO_KEY, NO_KEY,
        ],
    ),
    (
        *b"0\0",
        [
            NO_KEY, *b"1\0", *b"2\0", *b"3\0", *b".\0", NO_KEY, NO_KEY, NO_KEY,
        ],
    ),
];

static MAC_KEYPAD: [Row<8>; 16] = [
    (
        *b"=\0",
        [
            NO_KEY, NO_KEY, NO_KEY, NO_KEY, *b"/\0", *b"9\0", *b"8\0", *b"7\0",
        ],
    ),
    (
        *b"/\0",
        [
            *b"=\0", NO_KEY, NO_KEY, NO_KEY, *b"*\0", *b"-\0", *b"9\0", *b"8\0",
        ],
    ),
    (
        *b"*\0",
        [
            *b"/\0", NO_KEY, NO_KEY, NO_KEY, NO_KEY, NO_KEY, *b"-\0", *b"9\0",
        ],
    ),
    (
        *b"7\0",
        [
            NO_KEY, NO_KEY, NO_KEY, *b"=\0", *b"8\0", *b"5\0", *b"4\0", NO_KEY,
        ],
    ),
    (
        *b"8\0",
        [
            *b"7\0", NO_KEY, *b"=\0", *b"/\0", *b"9\0", *b"6\0", *b"5\0", *b"4\0",
        ],
    ),
    (
        *b"9\0",
        [
            *b"8\0", *b"=\0", *b"/\0", *b"*\0", *b"-\0", *b"+\0", *b"6\0", *b"5\0",
        ],
    ),
    (
        *b"-\0",
        [
            *b"9\0", *b"/\0", *b"*\0", NO_KEY, NO_KEY, NO_KEY, *b"+\0", *b"6\0",
        ],
    ),
    (
        *b"4\0",
        [
            NO_KEY, NO_KEY, *b"7\0", *b"8\0", *b"5\0", *b"2\0", *b"1\0", NO_KEY,
        ],
    ),
    (
        *b"5\0",
        [
            *b"4\0", *b"7\0", *b"8\0", *b"9\0", *b"6\0", *b"3\0", *b"2\0", *b"1\0",
        ],
    ),
    (
        *b"6\0",
        [
            *b"5\0", *b"8\0", *b"9\0", *b"-\0", *b"+\0", NO_KEY, *b"3\0", *b"2\0",
        ],
    ),
    (
        *b"+\0",
        [
            *b"6\0", *b"9\0", *b"-\0", NO_KEY, NO_KEY, NO_KEY, NO_KEY, *b"3\0",
        ],
    ),
    (
        *b"1\0",
        [
            NO_KEY, NO_KEY, *b"4\0", *b"5\0", *b"2\0", *b"0\0", NO_KEY, NO_KEY,
        ],
    ),
    (
        *b"2\0",
        [
            *b"1\0", *b"4\0", *b"5\0", *b"6\0", *b"3\0", *b".\0", *b"0\0", NO_KEY,
        ],
    ),
    (
        *b"3\0",
        [
            *b"2\0", *b"5\0", *b"6\0", *b"+\0", NO_KEY, NO_KEY, *b".\0", *b"0\0",
        ],
    ),
    (
        *b".\0",
        [
            *b"0\0", *b"2\0", *b"3\0", NO_KEY, NO_KEY, NO_KEY, NO_KEY, NO_KEY,
        ],
    ),
    (
        *b"0\0",
        [
            NO_KEY, *b"1\0", *b"2\0", *b"3\0", *b".\0", NO_KEY, NO_KEY, NO_KEY,
        ],
    ),
];

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    use std::string::String;
    use std::vec::Vec;

    /// For each character, the characters typed by each of the neighbors of its key.
    type Reference = BTreeMap<char, Vec<Option<String>>>;

    fn assert_same(name: &str, keyboard: Keyboard) {
        let keyboards: BTreeMap<String, Reference> =
            serde_json::from_str(include_str!("../tests/fixtures/keyboards.json")).unwrap();
        let reference = &keyboards[name];
        for c in '\0'..='\u{ff}' {
            let neighbors = keyboard.key(c).map_or(&[][..], |(_, neighbors)| neighbors);
            let actual: Vec<Option<String>> = neighbors
                .iter()
                .map(|key| {
                    let typed = key.iter().filter(|&&c| c != 0).map(|&c| char::from(c));
                    (*key != NO_KEY).then(|| typed.collect())
                })
                .collect();
            let expected = reference.get(&c).cloned().unwrap_or_default();
            assert_eq!(actual, expected, "{name}: {c:?}");
        }
    }

    #[test]
    fn neighbors_are_the_same_as_the_reference() {
        assert_same("qwerty", Keyboard::Qwerty);
        assert_same("dvorak", Keyboard::Dvorak);
        assert_same("keypad", Keyboard::Keypad);
        assert_same("mac_keypad", Keyboard::MacKeypad);
    }
}
