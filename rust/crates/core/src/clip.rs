use std::time::SystemTime;

use crate::Direction;

/// Something copied on one device, ready to paste on the other.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Clip {
    pub id: u64,
    pub text: String,
    pub direction: Direction,
    pub copied_at: SystemTime,
}

impl Clip {
    /// The first line with something on it.
    pub fn title(&self) -> &str {
        let mut lines = self.text.lines().map(str::trim);
        lines.find(|line| !line.is_empty()).unwrap_or("Blank text")
    }

    pub fn is_link(&self) -> bool {
        let text = self.text.trim();
        let after_scheme = text
            .strip_prefix("https://")
            .or_else(|| text.strip_prefix("http://"));
        after_scheme.is_some_and(|rest| !rest.is_empty() && !rest.contains(char::is_whitespace))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clip(text: &str) -> Clip {
        Clip {
            id: 0,
            text: text.into(),
            direction: Direction::ToPhone,
            copied_at: SystemTime::now(),
        }
    }

    #[test]
    fn title_is_the_first_line_with_text() {
        assert_eq!(clip("\n  Milk \nEggs").title(), "Milk");
        assert_eq!(clip(" \n").title(), "Blank text");
    }

    #[test]
    fn recognises_links() {
        assert!(clip(" https://example.com/a?b=c \n").is_link());
        for text in [
            "https://",
            "see https://example.com",
            "https://a.com b",
            "example.com",
        ] {
            assert!(!clip(text).is_link(), "{text}");
        }
    }
}
