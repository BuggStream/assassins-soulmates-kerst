//! Renders the printable cards with Typst.

use std::sync::LazyLock;

use anyhow::anyhow;
use serde::Serialize;
use typst::{
    Library, LibraryExt, World,
    diag::{FileError, FileResult},
    foundations::{Bytes, Datetime, Dict, Duration, IntoValue},
    syntax::{FileId, Source},
    text::{Font, FontBook},
    utils::LazyHash,
};
use typst_pdf::PdfOptions;

static TEMPLATE: LazyLock<Source> =
    LazyLock::new(|| Source::detached(include_str!("../templates/cards.typ")));

static FONTS: LazyLock<Vec<Font>> = LazyLock::new(|| {
    // Typst's own fonts have no emoji, and people type those on phones.
    let emoji = include_bytes!("../fonts/NotoEmoji.ttf").as_slice();
    std::iter::once(emoji)
        .chain(typst_assets::fonts())
        .flat_map(|data| Font::iter(Bytes::new(data)))
        .collect()
});

static FONT_BOOK: LazyLock<LazyHash<FontBook>> =
    LazyLock::new(|| LazyHash::new(FontBook::from_fonts(FONTS.iter())));

/// All that Typst can reach: the template, its input and the fonts, everything
/// built into the program. No other files, packages or date.
struct CardWorld {
    /// The standard library, which also holds the input.
    library: LazyHash<Library>,
}

impl World for CardWorld {
    fn library(&self) -> &LazyHash<Library> {
        &self.library
    }

    fn book(&self) -> &LazyHash<FontBook> {
        &FONT_BOOK
    }

    fn main(&self) -> FileId {
        TEMPLATE.id()
    }

    fn source(&self, id: FileId) -> FileResult<Source> {
        if id == TEMPLATE.id() {
            Ok(TEMPLATE.clone())
        } else {
            Err(FileError::AccessDenied)
        }
    }

    fn file(&self, _: FileId) -> FileResult<Bytes> {
        Err(FileError::AccessDenied)
    }

    fn font(&self, index: usize) -> Option<Font> {
        FONTS.get(index).cloned()
    }

    fn today(&self, _: Option<Duration>) -> Option<Datetime> {
        None
    }
}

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

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct SoulmateCard {
    pub code: String,
    pub codeword: String,
}

/// The mission cards of Assassins.
pub fn render(cards: &[Card]) -> anyhow::Result<Vec<u8>> {
    let cards: Vec<Card> = cards
        .iter()
        .map(|card| Card {
            code: card.code.clone(),
            mission: breakable(&card.mission),
            target: card.target.as_deref().map(breakable),
        })
        .collect();
    render_kind("missions", &cards)
}

pub fn render_soulmates(cards: &[SoulmateCard]) -> anyhow::Result<Vec<u8>> {
    let cards: Vec<SoulmateCard> = cards
        .iter()
        .map(|card| SoulmateCard {
            code: card.code.clone(),
            codeword: breakable(&card.codeword),
        })
        .collect();
    render_kind("soulmates", &cards)
}

fn render_kind<T: Serialize>(kind: &str, cards: &[T]) -> anyhow::Result<Vec<u8>> {
    // Passed as data, so nothing a user types is ever read as Typst markup.
    let mut inputs = Dict::new();
    inputs.insert("kind".into(), kind.into_value());
    inputs.insert("cards".into(), serde_json::to_string(cards)?.into_value());
    let world = CardWorld {
        library: LazyHash::new(Library::builder().with_inputs(inputs).build()),
    };
    let pdf = write_pdf(&world);
    // Typst remembers its work for the next time, which costs a lot of memory.
    comemo::evict(0);
    pdf
}

fn write_pdf(world: &CardWorld) -> anyhow::Result<Vec<u8>> {
    let document = typst::compile(world)
        .output
        .map_err(|errors| anyhow!("could not lay out the cards: {errors:?}"))?;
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
