// Payment receipt. Same layout as the original Syndic app: logo and residence on top,
// "bill to" and receipt details, one line item, totals, bank details, footer.
// Data comes from Rust (src/pdf/mod.rs) as JSON; amounts and dates are already formatted.

#let d = json(bytes(sys.inputs.data))
#let logo = sys.inputs.at("logo", default: none)
#let l = d.labels

#let primary = rgb("#2c3e50")
#let total-green = rgb("#27ae60")
#let ink-2 = rgb("#555555")
#let ink-3 = rgb("#999999")
#let rule = rgb("#cccccc")
#let grid-line = rgb("#e0e0e0")

#set document(title: l.title + " " + d.receipt_no, author: d.residence.name)
#set page(
  paper: "a4",
  margin: 40pt,
  background: if d.voided {
    place(center + horizon, rotate(-35deg, text(120pt, weight: "bold", fill: rgb(200, 30, 30, 38), tracking: 4pt, l.voided)))
  },
)
#set text(font: "IBM Plex Sans", size: 10pt, fill: black, lang: d.lang)
#set par(leading: 0.5em)

// 1. Header: logo left, residence details right.
#grid(
  columns: (1fr, 1fr),
  align(left + top, if logo != none {
    image(logo, width: 144pt, height: 54pt, fit: "contain")
  } else {
    text(16pt, weight: "bold", fill: primary, d.residence.name)
  }),
  align(right + top, {
    text(14pt, weight: "bold", fill: primary, d.residence.name)
    set text(10pt, fill: ink-2)
    for line in d.residence.lines {
      linebreak()
      line
    }
  }),
)

#v(21pt)
#line(length: 100%, stroke: 0.5pt + rule)
#v(21pt)

// 2. Bill to / receipt details.
#let small-label(t) = text(8pt, fill: ink-3, t)
#let meta-value(t) = text(11pt, weight: "bold", fill: primary, t)

#grid(
  columns: (1fr, 1fr),
  {
    small-label(l.bill_to)
    v(6pt)
    text(14pt, weight: "bold", d.payer)
    v(2pt)
    d.unit_line
  },
  grid(
    columns: (108pt, 1fr),
    row-gutter: 10pt,
    align: (left + horizon, right + horizon),
    small-label(l.receipt_no), meta-value("#" + d.receipt_no),
    small-label(l.date), meta-value(d.date),
    small-label(l.payment), meta-value(d.method),
  ),
)

#v(36pt)

// 3. Line item.
#table(
  columns: (1fr, 108pt),
  inset: 12pt,
  stroke: 0.5pt + grid-line,
  fill: (_, y) => if y == 0 { primary },
  align: (x, _) => if x == 1 { right } else { left },
  table.header(
    text(weight: "bold", fill: white, l.description),
    text(weight: "bold", fill: white, l.amount),
  ),
  d.description, d.amount,
)

// 4. Totals.
#v(4pt)
#grid(
  columns: (1fr, 108pt),
  inset: (x: 12pt, y: 5pt),
  align: right,
  text(fill: ink-3, l.subtotal), d.amount,
  text(12pt, weight: "bold", fill: total-green, l.total), text(12pt, weight: "bold", fill: total-green, d.amount),
)

#v(56pt)

// 5. Bank details and footer.
#if d.rib != "" {
  block(
    width: 100%,
    fill: rgb("#f9f9f9"),
    stroke: 0.5pt + rule,
    inset: 10pt,
    align(center, text(fill: ink-2, l.bank + "\n" + "RIB: " + d.rib)),
  )
  v(14pt)
}
#align(center, text(9pt, fill: ink-3, d.footer))
