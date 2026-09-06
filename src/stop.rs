//! Kannada stop word filter.

use alloc::borrow::Cow;
use alloc::string::String;
use alloc::vec::Vec;
use hashbrown::HashSet;
use once_cell::sync::Lazy;
use pizza_engine::analysis::Token;
use pizza_engine::analysis::TokenFilter;

/// Standard Kannada stop words — pronouns, postpositions, conjunctions, auxiliaries.
static DEFAULT_STOP_WORDS: &[&str] = &[
    // Pronouns
    "ನಾನು",
    "ನೀನು",
    "ಅವನು",
    "ಅವಳು",
    "ಅದು",
    "ನಾವು",
    "ನೀವು",
    "ಅವರು",
    "ಇದು",
    "ಅವು",
    "ಇವು",
    "ತಾನು",
    "ಅವರು",
    // Demonstratives & question words
    "ಏನು",
    "ಯಾರು",
    "ಎಲ್ಲಿ",
    "ಯಾವಾಗ",
    "ಹೇಗೆ",
    "ಏಕೆ",
    // Postpositions / case markers
    "ಅಲ್ಲಿ",
    "ಗೆ",
    "ಜೊತೆ",
    "ಇಂದ",
    "ಮೇಲೆ",
    "ಕೆಳಗೆ",
    "ಬಗ್ಗೆ",
    "ಮೂಲಕ",
    "ವರೆಗೆ",
    "ಕಡೆ",
    "ಹತ್ತಿರ",
    // Conjunctions & connectors
    "ಮತ್ತು",
    "ಅಥವಾ",
    "ಆದರೆ",
    "ಆದ್ದರಿಂದ",
    "ಹಾಗಾಗಿ",
    "ಏಕೆಂದರೆ",
    "ಆದರೂ",
    "ಆದಾಗ್ಯೂ",
    // Auxiliaries & copulas
    "ಇದೆ",
    "ಇವೆ",
    "ಇದ್ದರು",
    "ಇರುತ್ತದೆ",
    "ಆಗುತ್ತದೆ",
    "ಇಲ್ಲ",
    "ಅಲ್ಲ",
    "ಹೌದು",
    "ಬೇಕು",
    "ಸಾಧ್ಯ",
    // Common verb forms
    "ಮಾಡಿ",
    "ಮಾಡಿದ",
    "ಮಾಡುವ",
    "ಬಂದು",
    "ಬರುವ",
    "ಹೋಗಿ",
    "ಎಂದು",
    "ಎಂಬ",
    "ಆದ",
    "ಆಗಿ",
    // Particles & determiners
    "ಒಂದು",
    "ಆ",
    "ಈ",
    "ಯಾವ",
    "ಎಲ್ಲಾ",
    "ಕೆಲವು",
    "ಬಹಳ",
    "ಇಲ್ಲಿ",
    "ಅಲ್ಲಿ",
    "ಈಗ",
    "ಆಗ",
    "ಮಾತ್ರ",
    "ಕೂಡ",
    "ಹಾಗೆ",
    "ರೀತಿ",
    // Numbers & quantifiers
    "ಎಲ್ಲರೂ",
    "ಪ್ರತಿ",
    "ಸ್ವಲ್ಪ",
    "ಎಷ್ಟು",
    "ಅಷ್ಟು",
    "ಇಷ್ಟು",
    // Common adverbs
    "ಮತ್ತೆ",
    "ಇನ್ನೂ",
    "ಹಾಗೆ",
    "ಹೀಗೆ",
    // Relative
    "ಅವರ",
    "ಅದರ",
    "ಇದರ",
];

static STOP_SET: Lazy<HashSet<&'static str>> =
    Lazy::new(|| DEFAULT_STOP_WORDS.iter().copied().collect());

/// Filters out common Kannada stop words.
#[derive(Clone, Debug)]
pub struct KannadaStopFilter {
    custom: Option<HashSet<String>>,
}

impl Default for KannadaStopFilter {
    fn default() -> Self {
        Self::new()
    }
}

impl KannadaStopFilter {
    pub fn new() -> Self {
        Self { custom: None }
    }

    /// Create with a custom stop word list.
    pub fn with_words(words: &[&str]) -> Self {
        let set: HashSet<String> = words.iter().map(|w| w.to_string()).collect();
        Self { custom: Some(set) }
    }

    fn is_stop(&self, word: &str) -> bool {
        if let Some(ref custom) = self.custom {
            custom.contains(word)
        } else {
            STOP_SET.contains(word)
        }
    }
}

impl TokenFilter for KannadaStopFilter {
    fn filter<'a>(&self, token: &mut Token<'a>) -> (bool, Option<Vec<Token<'a>>>) {
        (self.is_stop(token.term.as_ref()), None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_stop_word_detected() {
        let filter = KannadaStopFilter::new();
        let mut token = Token {
            term: Cow::Borrowed("ಮತ್ತು"),
            start_offset: 0,
            end_offset: 0,
            position: 0,
        };
        let (removed, _) = filter.filter(&mut token);
        assert!(removed);
    }

    #[test]
    fn test_non_stop_word() {
        let filter = KannadaStopFilter::new();
        let mut token = Token {
            term: Cow::Borrowed("ವಿಶ್ವವಿದ್ಯಾಲಯ"),
            start_offset: 0,
            end_offset: 0,
            position: 0,
        };
        let (removed, _) = filter.filter(&mut token);
        assert!(!removed);
    }
}
