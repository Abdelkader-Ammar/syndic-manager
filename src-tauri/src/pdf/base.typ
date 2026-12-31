// Shared by the three yearly reports: page setup, header, figures and charts.
// Placed in front of each template by src/pdf/reports.rs, which also gives the data as JSON;
// amounts and dates are already formatted.

#let d = json(bytes(sys.inputs.data))
#let logo = sys.inputs.at("logo", default: none)
#let donut = sys.inputs.at("donut", default: none)
#let l = d.labels

#let ink = rgb("#171717")
#let ink-2 = rgb("#525252")
#let ink-3 = rgb("#737373")
#let hairline = rgb("#e5e5e5")
#let surface = rgb("#f5f5f5")
#let accent = rgb(d.accent)
// Money going out. Same rule as `deriveOut` in src/lib/theme/accent.ts: a neutral ink, or ochre
// when the accent is itself a grey.
#let out = if oklch(accent).components().at(1) > 0.04 { rgb("#3f3f46") } else { rgb("#b7791f") }

#set document(title: d.title + " " + str(d.year), author: d.residence.name)
#set page(
  paper: "a4",
  margin: (x: 40pt, top: 40pt, bottom: 52pt),
  footer: context {
    set text(8pt, fill: ink-3)
    grid(
      columns: (1fr, auto),
      d.residence.name + " · " + d.title + " " + str(d.year),
      counter(page).display((n, total) => d.page + " " + str(n) + " / " + str(total), both: true),
    )
  },
)
#set text(font: "DM Sans", size: 9.5pt, fill: ink, lang: d.lang)
#set par(leading: 0.55em)

#let section(title) = {
  v(18pt)
  text(11pt, weight: "semibold", title)
  v(8pt)
}

#let dot(color) = circle(radius: 3pt, fill: rgb(color), stroke: none)

// Name above a bar, with a detail and a value when there are some.
#let bar-list(items, fill) = for item in items {
  grid(
    columns: (1fr, auto),
    text(8.5pt, item.name),
    if "value" in item { text(8.5pt, fill: ink-2, item.detail + "   ") + text(8.5pt, weight: "semibold", item.value) },
  )
  v(-3pt)
  block(width: 100%, height: 5pt, radius: 2.5pt, fill: surface, clip: true,
    if item.ratio > 0 { block(width: item.ratio * 100%, height: 5pt, radius: 2.5pt, fill: fill) })
  v(6pt)
}

// Bars by month. `fill` gives the colour of series `i` in a month. With `series` (label and colour
// of each), the amounts are set in rows under the months instead of above the bars.
#let month-chart(months, height, fill, series: ()) = grid(
  columns: (..if series.len() > 0 { (52pt,) }, ..(1fr,) * 12),
  column-gutter: 6pt,
  row-gutter: 6pt,
  ..if series.len() > 0 { ([],) },
  ..months.map(m => align(center + bottom, box(height: height + 14pt, {
    set align(center + bottom)
    if series.len() == 0 and m.ratios.first() > 0 {
      text(6.5pt, fill: ink-2, m.values.first())
      v(2pt, weak: true)
    }
    block(width: if series.len() > 0 { 90% } else { 70% }, grid(
      columns: (1fr,) * m.ratios.len(),
      column-gutter: 1.5pt,
      align: bottom,
      ..m.ratios.enumerate().map(((i, ratio)) => if ratio > 0 {
        rect(width: 100%, height: calc.max(ratio * height, 1.5pt), radius: (top: 2pt), fill: fill(m, i), stroke: none)
      } else {
        rect(width: 100%, height: 1pt, fill: hairline, stroke: none)
      }),
    ))
  }))),
  ..if series.len() > 0 { ([],) },
  ..months.map(m => align(center, text(7.5pt, fill: ink-3, m.label))),
  ..series
    .enumerate()
    .map(((i, (label, color))) => (
      grid(columns: 2, column-gutter: 4pt, align: horizon, dot(color), text(7.5pt, label)),
      ..months.map(m => align(center + horizon, text(6.5pt, m.values.at(i)))),
    ))
    .flatten(),
)

#let status-ring() = grid(
  columns: (104pt, 1fr),
  column-gutter: 14pt,
  align: horizon,
  box(width: 104pt, height: 104pt, {
    if donut != none { image(donut, width: 104pt, height: 104pt) }
    place(center + horizon, align(center, {
      text(15pt, weight: "semibold", d.status.value)
      linebreak()
      text(8pt, d.status.label)
    }))
  }),
  table(
    columns: (8pt, 1fr, auto),
    stroke: none,
    inset: (x: 3pt, y: 4pt),
    align: (center + horizon, left + horizon, right + horizon),
    ..d.status.rows.map(s => (dot(s.color), s.label, text(weight: "medium", s.count))).flatten(),
  ),
)

// Header: logo and residence together on the left, the report and its year on the right.
#grid(
  columns: (1fr, auto),
  align: (left + horizon, right + horizon),
  grid(
    columns: if logo != none { (auto, 1fr) } else { (1fr,) },
    column-gutter: 12pt,
    align: horizon,
    ..if logo != none { (image(logo, height: 44pt, fit: "contain"),) },
    {
      text(12pt, weight: "semibold", d.residence.name)
      set text(8.5pt, fill: ink-2)
      for line in d.residence.lines {
        linebreak()
        line
      }
    },
  ),
  {
    set align(right)
    stack(
      spacing: 8pt,
      text(18pt, weight: "semibold", d.title),
      text(9pt, fill: ink-2, d.subtitle),
    )
  },
)
#v(14pt)
#line(length: 100%, stroke: 0.5pt + hairline)
#v(14pt)

#grid(
  columns: (1fr,) * 4,
  column-gutter: 8pt,
  ..d.figures.map(f => block(
    width: 100%,
    inset: 10pt,
    radius: 6pt,
    stroke: 0.5pt + hairline,
    {
      text(8.5pt, fill: ink-2, f.label)
      v(2pt)
      text(15pt, weight: "semibold", f.value)
    },
  )),
)

