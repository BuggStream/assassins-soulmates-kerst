//! Writes PDFs with awkward sample cards for both games, to check the layout by
//! eye: `cargo run --example sample_cards -- cards.pdf soulmates.pdf`

use kerst_backend::{
    input::{MAX_CODEWORD, MAX_MISSION, MAX_NAME},
    pdf::{Card, SoulmateCard, render, render_soulmates},
};

fn main() -> anyhow::Result<()> {
    let path = std::env::args().nth(1).unwrap_or("cards.pdf".into());
    let long = "Laat je doelwit een lang verhaal vertellen over vroeger ".repeat(9);
    let long: String = long.chars().take(MAX_MISSION).collect();
    let missions = [
        "Laat je doelwit 'Mariah Carey' zeggen.".to_owned(),
        long,
        "W".repeat(MAX_MISSION),
        "Regel #1: *niet* _doen_ $x^2$ [haakjes] @anna <label> `code` \\ // /* */ ~ = kop".into(),
        "Één crème brûlée voor Zoë, Müller & Łukasz: ‘proost’ – €5…".into(),
        "Laat je doelwit een foto maken 📸🎄 bij de boom 👨‍👩‍👧 ❤️".into(),
        "🎅🎄🎁".into(),
        "Zorg dat je doelwit een pantoffel in de oven legt.".into(),
    ];
    let names = [
        "Anna".to_owned(),
        "M".repeat(MAX_NAME),
        "Willemijn-Charlotte van den Bergh-Smits".into(),
        "Zoë #1 *Jan* $5".into(),
        "🎅 Kees".into(),
    ];
    // 34 cards, so the last sheet is only partly filled.
    let cards: Vec<Card> = (0..34)
        .map(|i| Card {
            code: format!(
                "{}{}K{}",
                2 + i / 8,
                char::from(b'A' + (i % 8) as u8),
                2 + i % 7
            ),
            mission: missions[i % missions.len()].clone(),
            target: (i % 5 != 4).then(|| match names.get(i / 2) {
                Some(name) => name.clone(),
                None => format!("Speler {i}"),
            }),
        })
        .collect();
    std::fs::write(&path, render(&cards)?)?;

    let path = std::env::args().nth(2).unwrap_or("soulmates.pdf".into());
    let codewords = [
        "Pantoffel".to_owned(),
        "M".repeat(MAX_CODEWORD),
        "Kerstboomverlichtingssnoeren".into(),
        "Eén crème brûlée van tante Zoë".into(),
        "#1 *niet* _doen_ $x^2$".into(),
        "🎅 Kerstman 🎄".into(),
        "IJs".into(),
    ];
    let cards: Vec<SoulmateCard> = (0..codewords.len() * 2)
        .map(|i| SoulmateCard {
            code: format!("S-{}W{}M", 2 + i % 8, char::from(b'A' + (i % 8) as u8)),
            codeword: codewords[i % codewords.len()].clone(),
        })
        .collect();
    std::fs::write(&path, render_soulmates(&cards)?)?;
    Ok(())
}
