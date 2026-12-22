//! Shared by the crate and `build.rs`, which must encode words in the same way.

/// All the characters used by the dictionaries. Their 6-bit codes start from 1, 0 being padding.
const ALPHABET: &[u8] = b"!$%'(*+-./0123456789;=?@[]_`abcdefghijklmnopqrstuvwxyz|";

const _: () = assert!(ALPHABET.len() < 64, "codes must fit in 6 bits");

/// Code of each byte, or 0 if it is not in the alphabet.
static CODES: [u8; 256] = {
    let mut codes = [0; 256];
    let mut i = 0;
    while i < ALPHABET.len() {
        codes[ALPHABET[i] as usize] = i as u8 + 1;
        i += 1;
    }
    codes
};

/// The 6-bit code of a character, or `None` if no word contains it.
#[inline]
pub(crate) fn code(c: u8) -> Option<u8> {
    match CODES[usize::from(c)] {
        0 => None,
        code => Some(code),
    }
}
