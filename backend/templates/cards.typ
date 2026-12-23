// Mission cards: 2 x 3 per A4 page, fronts and backs on alternating pages.
// Backs are mirrored left to right, for double-sided printing that flips on
// the long edge.

#let cards = json(bytes(sys.inputs.cards))

#let columns-per-page = 2
#let rows-per-page = 3
#let per-page = columns-per-page * rows-per-page
#let card-width = 95mm
#let card-height = 92mm

#let ink = rgb("#1d2b24")
#let red = rgb("#a3222c")
#let muted = rgb("#6b756f")
#let cut-line = (paint: rgb("#a8b0ab"), thickness: 0.5pt, dash: "dashed")

#let mono = "DejaVu Sans Mono"
#set page(paper: "a4", margin: (x: 10mm, y: 10.5mm))
#set text(font: ("Libertinus Serif", "Noto Emoji"), lang: "nl", fill: ink, hyphenate: false)
#set par(leading: 0.55em, spacing: 0pt)

// Shows a string at the largest size at which every word fits the width and all
// lines fit the height. The backend adds zero-width spaces to very long words.
#let fit(string, largest, smallest, weight: "regular") = layout(space => {
  let styled(size, body) = text(size: size, weight: weight, body)
  // One word per line: as wide as the widest word. Grows along with the size.
  let words = string.split(regex("[ \u{200b}]")).join(linebreak())
  let widest = measure(styled(largest, words)).width
  let fits(size) = (
    widest * (size / largest) <= space.width
      and measure(styled(size, string), width: space.width).height <= space.height
  )
  // Halves the range each time: Typst remembers every attempt until the PDF is
  // done, so trying all sizes in turn takes a lot of memory.
  let step = 0.5pt
  let low = 0
  let high = calc.round((largest - smallest) / step)
  if fits(largest) { low = high }
  while low < high {
    let middle = calc.ceil((low + high) / 2)
    if fits(smallest + middle * step) { low = middle } else { high = middle - 1 }
  }
  styled(smallest + low * step, string)
})

#let label(body) = text(font: mono, size: 7.5pt, weight: "bold", tracking: 1.5pt, fill: red, upper(body))
#let code-tag(code) = box(
  stroke: 1pt + ink,
  radius: 2pt,
  inset: (x: 6pt, y: 4.5pt),
  text(font: mono, size: 14pt, weight: "bold", tracking: 2pt, code),
)

#let face(title, code, footer, body) = block(
  width: card-width,
  height: card-height,
  inset: 7mm,
  grid(
    columns: 1fr,
    rows: (auto, 1fr, auto),
    grid(
      columns: (1fr, auto),
      align: (left + horizon, right + horizon),
      label(title), code-tag(code),
    ),
    pad(y: 5mm, block(width: 100%, height: 100%, align(center + horizon, body))),
    align(center, text(size: 8.5pt, style: "italic", fill: muted, footer)),
  ),
)

#let front(card) = face(
  "Topgeheime missie",
  card.code,
  [Uitgeschakeld? Geef je kaart aan degene die je te pakken nam.],
  fit(card.mission, 19pt, 8pt),
)

#let back(card) = face(
  "Doelwit",
  card.code,
  if card.target == none [Neem de naam over van je vorige kaart.] else [Laat niemand deze kaart zien.],
  if card.target == none {
    align(bottom, pad(bottom: 14mm, line(length: 80%, stroke: 0.8pt + ink)))
  } else {
    fit(card.target, 30pt, 8pt, weight: "bold")
  },
)

#let sheet(faces, stroke) = grid(
  columns: (card-width,) * columns-per-page,
  rows: (card-height,) * rows-per-page,
  stroke: stroke,
  ..faces,
)

#for (index, group) in cards.chunks(per-page).enumerate() {
  if index > 0 { pagebreak() }
  let blanks = (none,) * (per-page - group.len())
  sheet(group.map(front) + blanks, cut-line)
  pagebreak()
  let backs = group.map(back) + blanks
  sheet(backs.chunks(columns-per-page).map(row => row.rev()).flatten(), none)
}
