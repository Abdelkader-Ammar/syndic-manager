// Payment receipt. A4, set like a professional document: residence and receipt number at the top,
// who paid and for what, the amount large and in words, where the unit stands for the year,
// a signature block, and bank details at the foot of the page.
// Data comes from Rust (src/pdf/mod.rs) as JSON; amounts and dates are already formatted.

#let d = json(bytes(sys.inputs.data))
#let logo = sys.inputs.at("logo", default: none)
#let l = d.labels

#let ink = rgb("#18181b")
#let ink-2 = rgb("#52525b")
#let ink-3 = rgb("#8a8a93")
#let hairline = rgb("#e4e4e7")
#let surface = rgb("#f6f6f7")
#let accent = rgb(d.accent)

#set document(title: l.title + " " + d.receipt_no, author: d.residence.name)
#set page(
  paper: "a4",
  margin: (x: 56pt, top: 52pt, bottom: 56pt),
  background: if d.voided {
    place(center + horizon, rotate(-30deg, text(110pt, weight: "bold", fill: rgb(200, 30, 30, 34), tracking: 6pt, l.voided)))
  },
  footer: {
    set text(8.5pt, fill: ink-3)
    line(length: 100%, stroke: 0.5pt + hairline)
    v(6pt)
    grid(
      columns: (1fr, auto),
      if d.rib != "" { l.bank + "  " + d.rib } else { d.residence.name },
      d.footer,
    )
  },
)
#set text(font: "DM Sans", size: 10pt, fill: ink, lang: d.lang)
#set par(leading: 0.6em)

#let label(t) = text(8.5pt, fill: ink-3, t)

// Header: residence on the left, receipt identity on the right.
#grid(
  columns: (1fr, auto),
  align: (left + top, right + top),
  grid(
    columns: if logo != none { (auto, 1fr) } else { (1fr,) },
    column-gutter: 14pt,
    align: horizon,
    ..if logo != none { (image(logo, height: 46pt, fit: "contain"),) },
    {
      text(13pt, weight: "semibold", d.residence.name)
      set text(9pt, fill: ink-2)
      for line in d.residence.lines {
        linebreak()
        line
      }
    },
  ),
  {
    text(22pt, weight: "semibold", tracking: 0.5pt, l.title)
    v(2pt)
    text(11pt, weight: "medium", d.receipt_no)
    linebreak()
    text(9pt, fill: ink-2, d.date)
  },
)

#v(18pt)
#line(length: 100%, stroke: 1.5pt + accent)
#v(22pt)

// Who paid, and what for.
#grid(
  columns: (1fr, 1fr),
  column-gutter: 32pt,
  {
    label(l.received_from)
    v(4pt)
    text(15pt, weight: "semibold", d.payer)
    v(2pt)
    text(fill: ink-2, d.unit_line)
  },
  grid(
    columns: (auto, 1fr),
    column-gutter: 16pt,
    row-gutter: 8pt,
    label(l.fiscal_year), align(right, d.fiscal_year),
    label(l.method), align(right, d.method),
    ..if d.reference != "" { (label(l.reference), align(right, d.reference)) },
    label(l.paid_on), align(right, d.date),
  ),
)

#v(28pt)

// The line paid, and the total.
#table(
  columns: (1fr, auto),
  inset: (x: 14pt, y: 11pt),
  stroke: (x, y) => (bottom: 0.5pt + hairline),
  fill: (_, y) => if y == 0 { surface },
  align: (x, _) => if x == 1 { right + horizon } else { left + horizon },
  table.header(text(8.5pt, weight: "medium", fill: ink-2, l.description), text(8.5pt, weight: "medium", fill: ink-2, l.amount)),
  d.description, d.amount,
)
#v(4pt)
#align(right, block(width: 240pt, inset: (x: 14pt, y: 10pt), {
  grid(
    columns: (1fr, auto),
    align: (left + horizon, right + horizon),
    text(fill: ink-2, l.total),
    text(17pt, weight: "semibold", d.amount),
  )
}))

#if d.words != "" {
  v(10pt)
  block(width: 100%, inset: (x: 14pt, y: 10pt), radius: 4pt, fill: surface, text(9.5pt, fill: ink-2, l.words_prefix + " " + text(fill: ink, weight: "medium", d.words) + "."))
}

#v(24pt)

// Where the unit stands for the fiscal year, as of this receipt.
#block(width: 100%, {
  label(l.situation)
  v(8pt)
  grid(
    columns: (1fr, 1fr, 1fr),
    column-gutter: 12pt,
    ..d.situation.map(s => block(width: 100%, inset: (x: 12pt, y: 10pt), stroke: 0.5pt + hairline, radius: 4pt, {
      text(8.5pt, fill: ink-3, s.label)
      v(3pt)
      text(11pt, weight: "semibold", s.value)
    })),
  )
  if d.settled != "" {
    v(8pt)
    text(9pt, weight: "medium", fill: rgb("#15803d"), d.settled)
  }
})

#v(1fr)

// Signature.
#align(right, block(width: 200pt, {
  set align(center)
  text(9pt, fill: ink-2, l.signature)
  v(44pt)
  line(length: 100%, stroke: 0.5pt + ink-3)
  v(4pt)
  text(8.5pt, fill: ink-3, l.stamp)
}))
#v(12pt)
