//! Renders the printable cards with Typst.

use std::sync::LazyLock;

use anyhow::anyhow;
use serde::Serialize;
use typst::foundations::{Dict, IntoValue};
use typst_as_lib::{TypstEngine, TypstTemplateMainFile, typst_kit_options::TypstKitFontOptions};
use typst_pdf::PdfOptions;

static ENGINE: LazyLock<TypstEngine<TypstTemplateMainFile>> = LazyLock::new(|| {
    TypstEngine::builder()
        .main_file(include_str!("../templates/cards.typ"))
        // The embedded fonts have no emoji, and people type those on phones.
        .fonts([include_bytes!("../fonts/NotoEmoji.ttf").as_slice()])
        .search_fonts_with(
            TypstKitFontOptions::default()
                .include_system_fonts(false)
                .include_embedded_fonts(true),
        )
        .build()
});

/// Longest word that fits the width of a card at the smallest font size, even
/// when it consists of the widest letters.
const MAX_WORD: usize = 28;

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct Card {
    pub code: String,
    pub mission: String,
    /// `None` for general spares: the player copies the name from the old card.
    pub target: Option<String>,
}

pub fn render(cards: &[Card]) -> anyhow::Result<Vec<u8>> {
    let cards: Vec<Card> = cards
        .iter()
        .map(|card| Card {
            code: card.code.clone(),
            mission: breakable(&card.mission),
            target: card.target.as_deref().map(breakable),
        })
        .collect();
    // Passed as data, so nothing a user types is ever read as Typst markup.
    let mut inputs = Dict::new();
    inputs.insert("cards".into(), serde_json::to_string(&cards)?.into_value());
    let document = ENGINE
        .compile_with_input(inputs)
        .output
        .map_err(|error| anyhow!("could not lay out the cards: {error}"))?;
    let options = PdfOptions {
        // Structure for screen readers has no use on paper, and some PDF
        // readers warn about it.
        tagged: false,
        ..Default::default()
    };
    typst_pdf::pdf(&document, &options)
        .map_err(|errors| anyhow!("could not write the PDF: {errors:?}"))
}

/// Adds invisible break points to words too long for one line.
fn breakable(text: &str) -> String {
    text.split(' ')
        .map(|word| {
            let chars: Vec<char> = word.chars().collect();
            chars
                .chunks(MAX_WORD)
                .map(|chunk| chunk.iter().collect::<String>())
                .collect::<Vec<_>>()
                .join("\u{200b}")
        })
        .collect::<Vec<_>>()
        .join(" ")
}
