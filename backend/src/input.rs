//! Cleaning and checking of text typed by users.

use crate::error::ApiError;

pub const MAX_NAME: usize = 40;
pub const MAX_GAME_NAME: usize = 60;
pub const MAX_MISSION: usize = 280;
/// Without spaces this just fits on one line of a card, see `pdf::MAX_WORD`.
pub const MAX_CODEWORD: usize = 28;

/// Collapses whitespace and drops control characters, then checks the length.
fn clean(
    raw: &str,
    max: usize,
    empty: &'static str,
    too_long: &'static str,
) -> Result<String, ApiError> {
    let text = raw
        .split_whitespace()
        .map(|word| word.chars().filter(|c| !c.is_control()).collect::<String>())
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    match text.chars().count() {
        0 => Err(ApiError::invalid(empty)),
        n if n > max => Err(ApiError::invalid(too_long)),
        _ => Ok(text),
    }
}

pub fn player_name(raw: &str) -> Result<String, ApiError> {
    clean(raw, MAX_NAME, "name_empty", "name_too_long")
}

pub fn game_name(raw: &str) -> Result<String, ApiError> {
    clean(raw, MAX_GAME_NAME, "game_name_empty", "game_name_too_long")
}

pub fn mission_text(raw: &str) -> Result<String, ApiError> {
    clean(raw, MAX_MISSION, "mission_empty", "mission_too_long")
}

pub fn codeword(raw: &str) -> Result<String, ApiError> {
    clean(raw, MAX_CODEWORD, "codeword_empty", "codeword_too_long")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collapses_whitespace_and_counts_characters() {
        assert_eq!(player_name("  Zoë \n van\tDijk ").unwrap(), "Zoë van Dijk");
        assert!(player_name(" \u{0} \n").is_err());
        assert!(mission_text(&"é".repeat(MAX_MISSION)).is_ok());
        assert!(mission_text(&"é".repeat(MAX_MISSION + 1)).is_err());
    }
}
