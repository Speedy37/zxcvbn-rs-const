//! Dates: a day and a month in any order, after or before a year of 2 or 4 digits.
//!
//! This does not check the number of days of the month: "February 31st" is a date.

use super::{Match, Pattern, parse_digits};
use alloc::vec::Vec;
use core::cmp::Reverse;
use core::ops::RangeInclusive;

const YEARS: RangeInclusive<i32> = 1000..=2050;

#[derive(Clone, Copy)]
struct Date {
    year: i32,
    month: u8,
    day: u8,
}

pub(super) fn find(password: &[char], reference_year: i32, matches: &mut Vec<Match>) {
    // from `1191` to `11111991`
    let without_separator = substrings(password, 4..=8).filter_map(|(start, end)| {
        let date = parse_without_separator(&password[start..end], reference_year)?;
        Some(to_match(start, end, None, date))
    });
    // from `1/1/91` to `11/11/1991`
    let with_separator = substrings(password, 6..=10).filter_map(|(start, end)| {
        let (separator, date) = parse_with_separator(&password[start..end])?;
        Some(to_match(start, end, Some(separator), date))
    });
    let mut dates: Vec<Match> = without_separator.chain(with_separator).collect();

    // `2015_06_04` also contains `15_06_04`, `5_06_04` and even `2015`: only keep the longest.
    // The dates that start before, or that are longer from the same start, come first: a date is
    // inside one of them if it does not go further.
    dates.sort_unstable_by_key(|date| (date.start, Reverse(date.end)));
    let mut furthest = 0;
    dates.retain(|date| {
        let goes_further = date.end > furthest;
        furthest = furthest.max(date.end);
        goes_further
    });
    matches.append(&mut dates);
}

/// Start and end of the substrings whose length is in `lengths`.
fn substrings(
    password: &[char],
    lengths: RangeInclusive<usize>,
) -> impl Iterator<Item = (usize, usize)> {
    let password_len = password.len();
    (0..password_len).flat_map(move |start| {
        lengths
            .clone()
            .map(move |len| (start, start + len))
            .take_while(move |&(_, end)| end <= password_len)
    })
}

fn to_match(start: usize, end: usize, separator: Option<char>, date: Date) -> Match {
    let Date { year, month, day } = date;
    Match {
        start,
        end,
        pattern: Pattern::Date {
            separator,
            year,
            month,
            day,
        },
    }
}

/// Parses 4 to 8 digits. If there are several ways to split them, chooses the date whose year is
/// the closest to the reference, which should take the fewest guesses.
fn parse_without_separator(text: &[char], reference_year: i32) -> Option<Date> {
    // where the second and third numbers start
    let splits: &[(usize, usize)] = match text.len() {
        // 1 1 91, 91 1 1
        4 => &[(1, 2), (2, 3)],
        // 1 11 91, 11 1 91
        5 => &[(1, 3), (2, 3)],
        // 1 1 1991, 11 11 91, 1991 1 1
        6 => &[(1, 2), (2, 4), (4, 5)],
        // 1 11 1991, 11 1 1991, 1991 1 11, 1991 11 1
        7 => &[(1, 3), (2, 3), (4, 5), (4, 6)],
        // 11 11 1991, 1991 11 11
        8 => &[(2, 4), (4, 6)],
        _ => return None,
    };
    splits
        .iter()
        .filter_map(|&(second, third)| {
            to_date([
                parse_digits(&text[..second])?,
                parse_digits(&text[second..third])?,
                parse_digits(&text[third..])?,
            ])
        })
        .min_by_key(|date| (date.year - reference_year).abs())
}

/// Parses numbers of 1 to 4, 1 to 2 and 1 to 4 digits, with the same separator between them.
fn parse_with_separator(text: &[char]) -> Option<(char, Date)> {
    let separator = *text.iter().find(|c| !c.is_ascii_digit())?;
    if !separator.is_whitespace() && !matches!(separator, '/' | '\\' | '_' | '.' | '-') {
        return None;
    }
    let mut parts = text.split(|&c| c == separator);
    let mut number = |max_len| {
        let digits = parts.next()?;
        (1..=max_len)
            .contains(&digits.len())
            .then(|| parse_digits(digits))?
    };
    let numbers = [number(4)?, number(2)?, number(4)?];
    if parts.next().is_some() {
        return None;
    }
    Some((separator, to_date(numbers)?))
}

/// Finds which numbers are the year, month and day.
fn to_date(numbers: [i32; 3]) -> Option<Date> {
    let [first, middle, last] = numbers;
    let count = |predicate: fn(i32) -> bool| numbers.into_iter().filter(|&n| predicate(n)).count();
    if !(1..=31).contains(&middle)
        || numbers.iter().any(|n| *n > 99 && !YEARS.contains(n))
        || count(|n| n > 31) >= 2
        || count(|n| n > 12) == 3
        || count(|n| n <= 0) >= 2
    {
        return None;
    }

    let candidates = [(last, [first, middle]), (first, [middle, last])];
    // a number of four digits can only be the year
    if let Some((year, rest)) = candidates
        .into_iter()
        .find(|(year, _)| YEARS.contains(year))
    {
        let (month, day) = to_month_day(rest)?;
        return Some(Date { year, month, day });
    }
    candidates.into_iter().find_map(|(year, rest)| {
        let (month, day) = to_month_day(rest)?;
        // 87 is 1987, 15 is 2015
        let year = year + if year > 50 { 1900 } else { 2000 };
        Some(Date { year, month, day })
    })
}

/// Reads a day and a month, or else a month and a day.
fn to_month_day([first, second]: [i32; 2]) -> Option<(u8, u8)> {
    [(second, first), (first, second)]
        .into_iter()
        .find(|(month, day)| (1..=12).contains(month) && (1..=31).contains(day))
        .and_then(|(month, day)| Some((u8::try_from(month).ok()?, u8::try_from(day).ok()?)))
}
