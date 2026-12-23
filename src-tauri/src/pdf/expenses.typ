// "Rapport des dépenses": graph by month, amounts by type and month, latest expenses.

#set block(spacing: 8pt)
#set par(spacing: 8pt)

#section(l.months_title)
#month-chart(d.months, 130pt, (m, i) => accent)

#let head(value) = text(7.5pt, weight: "semibold", fill: ink-2, value)
#let row-line = (_, y) => (bottom: 0.5pt + hairline)
#let row-fill = (_, y) => if y == 0 { surface }

#section(l.types_title)
#if d.types.len() == 0 {
  text(fill: ink-2, l.empty)
} else {
  let cells(row, weight) = (
    ..row.cells.map(v => text(7pt, weight: weight, v)),
    text(8pt, weight: "semibold", row.total),
  )
  table(
    columns: (8pt, 2.4fr, ..(1fr,) * 12, 1.4fr),
    inset: (x: 2.5pt, y: 5pt),
    stroke: row-line,
    fill: row-fill,
    align: (x, _) => (if x < 2 { left } else { right }) + horizon,
    [], head(l.col_type), ..d.month_names.map(m => text(6.5pt, weight: "semibold", fill: ink-2, m)), head(l.total),
    ..d.types.map(t => (dot(t.color), text(8pt, t.name), ..cells(t, "regular"))).flatten(),
    [], text(8pt, weight: "semibold", l.total), ..cells(d.total, "semibold"),
  )

  section(l.latest_title)
  table(
    columns: (auto, 8pt, auto, 1fr, auto, auto),
    inset: (x: 5pt, y: 5pt),
    stroke: row-line,
    fill: row-fill,
    align: (x, _) => (if x == 5 { right } else { left }) + horizon,
    table.header(head(l.col_date), [], head(l.col_type), head(l.col_note), head(l.col_method), head(l.col_amount)),
    ..d.latest.map(e => (e.date, dot(e.color), e.type, text(fill: ink-2, e.note), e.method, text(weight: "medium", e.amount))).flatten(),
  )
}
