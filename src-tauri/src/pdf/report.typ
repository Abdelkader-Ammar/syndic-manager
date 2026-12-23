// "Rapport des cotisations": one fiscal year on paper for the syndic members.
// Page 1: figures and charts. Following pages: one table per category.

#let owing-fill = rgb("#fdf0ef")

#grid(
  columns: (1fr, 1.25fr),
  column-gutter: 24pt,
  section(d.status.title) + status-ring(),
  section(l.rate_title) + bar-list(d.categories, accent),
)

// Taller chart when there are few categories above it, so page 1 is filled.
#section(l.months_title)
#month-chart(
  d.months,
  calc.max(130pt, 220pt - calc.max(0, d.categories.len() - 5) * 22pt),
  (m, i) => if m.current { accent } else { accent.lighten(45%) },
)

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
  // One header repeated at the page break, plus the rows and the heading that can move to the next
  // page together.
  let fixed = title-h + cats * (gap + heading-h + after-heading) + heading-h + gap
  let slots = rows + 2 * cats + 4
  let row-h = (avail - fixed) / slots
  let row-y = calc.min(9pt, calc.max(3pt, (row-h - line-h) / 2))

  title
  v(8pt)
  for c in d.tables {
    v(gap)
    block(breakable: false, sticky: true, grid(
      columns: (auto, 1fr, auto),
      column-gutter: 6pt,
      align: horizon,
      circle(radius: 3.5pt, fill: rgb(c.color), stroke: none),
      text(10.5pt, weight: "semibold", c.name),
      if c.fee != "" { text(9pt, fill: ink-2, l.fee + "  ") + text(9pt, weight: "semibold", c.fee) },
    ))
    block(height: after-heading, sticky: true)

    let header = (l.col_unit, l.col_owner, l.col_paid, l.col_remaining).map(h => text(8pt, weight: "semibold", fill: ink-2, h))
    let total = (l.total, "", c.total.paid, c.total.remaining).map(v => text(weight: "semibold", v))
    let body = c.rows.map(r => (
      text(8.5pt, r.code),
      r.owner,
      r.paid,
      if r.owing { text(weight: "semibold", r.remaining) } else { r.remaining },
    ))
    // Two tables with the same column widths: the last rows stay with the total, which is therefore
    // never alone on a page.
    let width(i) = calc.max(..(header, total, ..body).map(row => measure(row.at(i)).width)) + 12pt
    let part(rows, cells) = table(
      columns: (width(0), 1fr, width(2), width(3)),
      inset: (x: 6pt, y: row-y),
      stroke: (_, y) => (bottom: 0.5pt + hairline),
      fill: (_, y) => if rows.at(y, default: (:)).at("header", default: false) { surface } else if rows.at(y, default: (:)).at("owing", default: false) { owing-fill },
      align: (x, _) => if x >= 2 { right + horizon } else { left + horizon },
      ..cells,
    )
    let split = c.rows.len() - 2
    if split < 2 {
      block(breakable: false, part(((header: true), ..c.rows), (..header, ..body.flatten(), ..total)))
    } else {
      part(((header: true), ..c.rows.slice(0, split)), (table.header(..header), ..body.slice(0, split).flatten()))
      block(breakable: false, part(c.rows.slice(split), (..body.slice(split).flatten(), ..total)))
    }
  }
}
