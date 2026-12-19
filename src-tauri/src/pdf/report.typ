// "Rapport du syndic": one fiscal year on paper for the syndic members.
// Page 1: figures and charts. Following pages: one table per category.
// Data comes from Rust (src/pdf/mod.rs) as JSON; amounts and dates are already formatted.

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
#let owing-fill = rgb("#fdf0ef")

#set document(title: l.title + " " + str(d.year), author: d.residence.name)
#set page(
  paper: "a4",
  margin: (x: 40pt, top: 40pt, bottom: 52pt),
  footer: context {
    set text(8pt, fill: ink-3)
    grid(
      columns: (1fr, auto),
      d.residence.name + " · " + l.title + " " + str(d.year),
      counter(page).display((n, total) => l.page + " " + str(n) + " / " + str(total), both: true),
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
    text(18pt, weight: "semibold", l.title)
    linebreak()
    text(9pt, fill: ink-2, l.fiscal_year + " " + str(d.year) + "  ·  " + l.generated + " " + d.generated)
  },
)
#v(14pt)
#line(length: 100%, stroke: 0.5pt + hairline)
#v(14pt)

// Figures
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

// Status donut + collection rate per category
#grid(
  columns: (1fr, 1.25fr),
  column-gutter: 24pt,
  {
    section(l.status_title)
    grid(
      columns: (104pt, 1fr),
      column-gutter: 14pt,
      align: horizon,
      box(width: 104pt, height: 104pt, {
        if donut != none { image(donut, width: 104pt, height: 104pt) }
        place(center + horizon, align(center, {
          text(15pt, weight: "semibold", d.status_center.value)
          linebreak()
          text(8pt, d.status_center.label)
        }))
      }),
      table(
        columns: (8pt, 1fr, auto),
        stroke: none,
        inset: (x: 3pt, y: 4pt),
        align: (center + horizon, left + horizon, right + horizon),
        ..d.status.map(s => (
          circle(radius: 3pt, fill: rgb(s.color), stroke: none),
          s.label,
          text(weight: "medium", s.count),
        )).flatten(),
      ),
    )
  },
  {
    section(l.rate_title)
    for c in d.categories_rate {
      grid(
        columns: (1fr, auto),
        text(8.5pt, c.name),
        text(8.5pt, fill: ink-2, c.collected + " / " + c.due + "   ")
          + text(8.5pt, weight: "semibold", c.rate_text),
      )
      v(-3pt)
      block(width: 100%, height: 5pt, radius: 2.5pt, fill: surface, clip: true,
        if c.rate > 0 { block(width: c.rate * 100%, height: 5pt, radius: 2.5pt, fill: accent) })
      v(6pt)
    }
  },
)

// Collections per month
#section(l.months_title)
// Taller chart when there are few categories above it, so page 1 is filled.
#let bar-h = calc.max(130pt, 220pt - calc.max(0, d.categories_rate.len() - 5) * 22pt)
#grid(
  columns: (1fr,) * 12,
  column-gutter: 6pt,
  row-gutter: 6pt,
  ..d.months.map(m => align(center + bottom, box(height: bar-h + 14pt, {
    set align(center + bottom)
    if m.ratio > 0 {
      text(6.5pt, fill: ink-2, m.value)
      v(2pt, weak: true)
      rect(width: 70%, height: calc.max(m.ratio * bar-h, 1.5pt), radius: (top: 2pt), fill: if m.current { accent } else { accent.lighten(45%) }, stroke: none)
    } else {
      rect(width: 70%, height: 1pt, fill: hairline, stroke: none)
    }
  }))),
  ..d.months.map(m => align(center, text(7.5pt, fill: ink-3, m.label))),
)

// One table per category
#pagebreak()

// Detail by category. Row height is computed so the tables fill the two following pages
// (between 3pt and 9pt of padding per row); small residences simply use the larger rows.
#let gap = 16pt
#let after-heading = 6pt
#context {
  set block(spacing: 0pt)
  set par(spacing: 0pt)
  let title = text(14pt, weight: "semibold", l.detail_title)
  let title-h = measure(title).height + 8pt
  let line-h = measure(text("Dg")).height
  let heading-h = measure(text(10.5pt, weight: "semibold", "Dg")).height
  let rows = d.tables.map(c => c.rows.len()).sum(default: 0)
  let cats = d.tables.len()
  let avail = 2 * (page.height - 40pt - 52pt)
  // One header repeated at the page break, plus room for one row and one heading lost to it.
  let fixed = title-h + cats * (gap + heading-h + after-heading) + heading-h + gap
  let slots = rows + 2 * cats + 2
  let row-h = (avail - fixed) / slots
  let row-y = calc.min(9pt, calc.max(3pt, (row-h - line-h) / 2))

  title
  v(8pt)
  for c in d.tables {
    v(gap)
    block(breakable: false, grid(
      columns: (auto, 1fr),
      column-gutter: 6pt,
      align: horizon,
      circle(radius: 3.5pt, fill: rgb(c.color), stroke: none),
      text(10.5pt, weight: "semibold", c.name),
    ))
    v(after-heading)
    table(
      columns: (auto, 1fr, auto, auto, auto, auto),
      inset: (x: 6pt, y: row-y),
      stroke: (_, y) => (bottom: 0.5pt + hairline),
      fill: (_, y) => if y == 0 { surface } else if c.rows.at(y - 1, default: (owing: false)).owing { owing-fill },
      align: (x, _) => if x >= 2 and x <= 4 { right + horizon } else { left + horizon },
      table.header(
        ..(l.col_unit, l.col_owner, l.col_due, l.col_paid, l.col_remaining, l.col_status).map(h => text(8pt, weight: "semibold", fill: ink-2, h)),
      ),
      ..c.rows.map(r => (
        text(8.5pt, r.code),
        r.owner,
        r.due,
        r.paid,
        if r.owing { text(weight: "semibold", r.remaining) } else { r.remaining },
        if r.owing { text(weight: "semibold", r.status) } else { text(fill: ink-2, r.status) },
      )).flatten(),
      table.footer(
        repeat: false,
        text(weight: "semibold", l.total), [], text(weight: "semibold", c.total.due), text(weight: "semibold", c.total.paid), text(weight: "semibold", c.total.remaining), [],
      ),
    )
  }
}
