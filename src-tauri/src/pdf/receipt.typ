// Payment receipt. The original Syndic layout, kept simple: residence on top, who paid and the
// receipt details, one line item with its total, bank details and a footer.
// Data comes from Rust (src/pdf/mod.rs) as JSON; amounts and dates are already formatted.

#let d = json(bytes(sys.inputs.data))
#let logo = sys.inputs.at("logo", default: none)
#let l = d.labels

#let ink = rgb("#18181b")
#let ink-2 = rgb("#52525b")
#let ink-3 = rgb("#8a8a93")
#let hairline = rgb("#e4e4e7")
#let head = rgb("#27272a")

#set document(title: l.title + " " + d.receipt_no, author: d.residence.name)
#set page(
  paper: "a4",
  margin: 48pt,
  background: if d.voided {
    place(center + horizon, rotate(-30deg, text(110pt, weight: "bold", fill: rgb(200, 30, 30, 34), tracking: 6pt, l.voided)))
  },
)
#set text(font: "DM Sans", size: 10pt, fill: ink, lang: d.lang)
#set par(leading: 0.6em)

#let label(t) = text(8.5pt, fill: ink-3, t)

// Header: logo and residence together on the left, "Reçu" on the right.
#grid(
  columns: (1fr, auto),
  align: (left + horizon, right + horizon),
  grid(
    columns: if logo != none { (auto, 1fr) } else { (1fr,) },
    column-gutter: 14pt,
    align: horizon,
    ..if logo != none { (image(logo, height: 52pt, fit: "contain"),) },
    {
      text(13pt, weight: "semibold", d.residence.name)
      set text(9pt, fill: ink-2)
      for line in d.residence.lines {
        linebreak()
        line
      }
    },
  ),
  text(24pt, weight: "semibold", l.title),
)

#v(20pt)
#line(length: 100%, stroke: 0.5pt + hairline)
#v(20pt)

// Who paid, and the receipt details.
#grid(
  columns: (1fr, auto),
  column-gutter: 32pt,
  stack(
    spacing: 6pt,
    label(l.received_from),
    text(14pt, weight: "semibold", d.payer),
    text(fill: ink-2, d.unit_line),
  ),
  grid(
    columns: (auto, auto),
    column-gutter: 24pt,
    row-gutter: 9pt,
    align: (left + horizon, right + horizon),
    label(l.receipt_no), text(weight: "medium", d.receipt_no),
    label(l.date), text(weight: "medium", d.date),
    label(l.method), text(weight: "medium", d.method),
    ..if d.reference != "" { (label(l.reference), text(weight: "medium", d.reference)) },
  ),
)

#v(32pt)

// The line paid.
#block(width: 100%, fill: head, inset: (x: 12pt, y: 10pt), grid(
  columns: (1fr, auto),
  text(weight: "medium", fill: white, l.description), text(weight: "medium", fill: white, l.amount),
))
#v(0pt, weak: true)
#block(width: 100%, inset: (x: 12pt, y: 10pt), stroke: (bottom: 0.5pt + hairline), grid(
  columns: (1fr, auto),
  d.description, d.amount,
))

// Total, and what is left for the year.
#v(6pt)
#align(right, grid(
  columns: (auto, 120pt),
  inset: (x: 12pt, y: 5pt),
  align: right,
  text(12pt, weight: "semibold", l.total), text(12pt, weight: "semibold", d.amount),
  text(fill: ink-2, l.remaining), text(fill: ink-2, d.remaining),
))

#v(1fr)

// Bank details and footer.
#line(length: 100%, stroke: 0.5pt + hairline)
#v(10pt)
#set text(9pt, fill: ink-3)
#grid(
  columns: (1fr, auto),
  if d.rib != "" { l.bank + "  " + d.rib },
  d.footer,
)
