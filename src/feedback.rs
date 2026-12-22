use crate::{Dictionary, Match, Pattern, Score};
use alloc::vec;
use alloc::vec::Vec;
use core::fmt;

/// Advice to choose a better password.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[non_exhaustive]
pub struct Feedback {
    /// What is wrong with the password.
    pub warning: Option<Warning>,
    /// How to improve it.
    pub suggestions: Vec<Suggestion>,
}

macro_rules! messages {
    ($(#[$attribute:meta])* $name:ident { $($variant:ident => $message:literal,)* }) => {
        $(#[$attribute])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        #[cfg_attr(feature = "serde", derive(serde::Serialize))]
        #[non_exhaustive]
        pub enum $name {
            $(#[doc = $message] $variant,)*
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str(match self {
                    $($name::$variant => $message,)*
                })
            }
        }
    };
}

messages! {
    /// What is wrong with a password. Displayed as a message in English.
    Warning {
        StraightRowsOfKeys => "Straight rows of keys are easy to guess",
        ShortKeyboardPatterns => "Short keyboard patterns are easy to guess",
        RepeatedCharacters => "Repeats like \"aaa\" are easy to guess",
        RepeatedGroups => "Repeats like \"abcabcabc\" are only slightly harder to guess than \"abc\"",
        Sequences => "Sequences like abc or 6543 are easy to guess",
        RecentYears => "Recent years are easy to guess",
        Dates => "Dates are often easy to guess",
        Top10Password => "This is a top-10 common password",
        Top100Password => "This is a top-100 common password",
        CommonPassword => "This is a very common password",
        SimilarToCommonPassword => "This is similar to a commonly used password",
        SingleWord => "A word by itself is easy to guess",
        SingleName => "Names and surnames by themselves are easy to guess",
        CommonNames => "Common names and surnames are easy to guess",
    }
}

messages! {
    /// How to improve a password. Displayed as a message in English.
    Suggestion {
        UseAFewWords => "Use a few words, avoid common phrases",
        NoNeedForSymbols => "No need for symbols, digits, or uppercase letters",
        AddAnotherWord => "Add another word or two. Uncommon words are better.",
        UseALongerKeyboardPattern => "Use a longer keyboard pattern with more turns",
        AvoidRepeats => "Avoid repeated words and characters",
        AvoidSequences => "Avoid sequences",
        AvoidRecentYears => "Avoid recent years",
        AvoidYearsAssociatedWithYou => "Avoid years that are associated with you",
        AvoidDatesAssociatedWithYou => "Avoid dates and years that are associated with you",
        CapitalizationDoesNotHelp => "Capitalization doesn't help very much",
        AllUppercaseDoesNotHelp => "All-uppercase is almost as easy to guess as all-lowercase",
        ReversedWordsDoNotHelp => "Reversed words aren't much harder to guess",
        SubstitutionsDoNotHelp => "Predictable substitutions like '@' instead of 'a' don't help very much",
    }
}

impl Feedback {
    pub(crate) fn new(score: Score, matches: &[Match]) -> Option<Self> {
        if score > Score::Two {
            return None;
        }
        // the first of the longest ones
        let longest = matches.iter().rev().max_by_key(|m| m.token.chars().count());
        let Some(longest) = longest else {
            return Some(Feedback {
                warning: None,
                suggestions: vec![Suggestion::UseAFewWords, Suggestion::NoNeedForSymbols],
            });
        };
        let mut suggestions = vec![Suggestion::AddAnotherWord];
        let warning = match &longest.pattern {
            Pattern::BruteForce => None,
            Pattern::Dictionary { .. } => {
                suggestions.extend(word_suggestions(longest));
                word_warning(longest, matches.len() == 1)
            }
            Pattern::Spatial { turns, .. } => {
                suggestions.push(Suggestion::UseALongerKeyboardPattern);
                Some(if *turns == 1 {
                    Warning::StraightRowsOfKeys
                } else {
                    Warning::ShortKeyboardPatterns
                })
            }
            Pattern::Repeat { base_len, .. } => {
                suggestions.push(Suggestion::AvoidRepeats);
                Some(if *base_len == 1 {
                    Warning::RepeatedCharacters
                } else {
                    Warning::RepeatedGroups
                })
            }
            Pattern::Sequence { .. } => {
                suggestions.push(Suggestion::AvoidSequences);
                Some(Warning::Sequences)
            }
            Pattern::RecentYear { .. } => {
                suggestions.push(Suggestion::AvoidRecentYears);
                suggestions.push(Suggestion::AvoidYearsAssociatedWithYou);
                Some(Warning::RecentYears)
            }
            Pattern::Date { .. } => {
                suggestions.push(Suggestion::AvoidDatesAssociatedWithYou);
                Some(Warning::Dates)
            }
        };
        Some(Feedback {
            warning,
            suggestions,
        })
    }
}

fn word_warning(word: &Match, is_whole_password: bool) -> Option<Warning> {
    let Pattern::Dictionary {
        dictionary,
        rank,
        reversed,
        substitutions,
    } = &word.pattern
    else {
        return None;
    };
    match dictionary {
        Dictionary::Passwords if is_whole_password && !reversed && substitutions.is_empty() => {
            Some(match rank {
                ..=10 => Warning::Top10Password,
                ..=100 => Warning::Top100Password,
                _ => Warning::CommonPassword,
            })
        }
        Dictionary::Passwords => {
            (word.guesses <= 10_000.0).then_some(Warning::SimilarToCommonPassword)
        }
        Dictionary::English => is_whole_password.then_some(Warning::SingleWord),
        Dictionary::FemaleNames | Dictionary::MaleNames | Dictionary::Surnames => {
            Some(if is_whole_password {
                Warning::SingleName
            } else {
                Warning::CommonNames
            })
        }
        Dictionary::UsTvAndFilm | Dictionary::UserInputs => None,
    }
}

fn word_suggestions(word: &Match) -> Vec<Suggestion> {
    let Pattern::Dictionary {
        reversed,
        substitutions,
        ..
    } = &word.pattern
    else {
        return Vec::new();
    };
    let mut suggestions = Vec::new();
    let is_uppercase = |c: char| c.is_ascii_uppercase();
    let len = word.token.chars().count();
    if len > 1 && word.token.starts_with(is_uppercase) && !word.token[1..].contains(is_uppercase) {
        suggestions.push(Suggestion::CapitalizationDoesNotHelp);
    } else if word.token.contains(char::is_uppercase)
        && !word.token.contains(|c: char| c.is_ascii_lowercase())
    {
        suggestions.push(Suggestion::AllUppercaseDoesNotHelp);
    }
    if *reversed && len >= 4 {
        suggestions.push(Suggestion::ReversedWordsDoNotHelp);
    }
    if !substitutions.is_empty() {
        suggestions.push(Suggestion::SubstitutionsDoNotHelp);
    }
    suggestions
}
