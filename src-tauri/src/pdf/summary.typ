// "Bilan": income, expenses and balance of the year on a single page.

// Tighter than the other reports: everything has to hold on the page.
#set block(spacing: 7pt)
#set par(spacing: 7pt)

#section(l.months_title)
#month-chart(
  d.months,
  110pt,
  (m, i) => if i == 0 { accent } else { out },
  series: ((l.income, accent), (l.expenses, out)),
)

#grid(
  columns: (1fr, 1fr),
  column-gutter: 28pt,
  section(l.categories_title) + bar-list(d.categories, accent),
  section(l.types_title) + if d.types.len() > 0 { bar-list(d.types, out) } else { text(fill: ink-2, l.no_expense) },
)

#grid(
  columns: (1fr, 1fr),
  column-gutter: 28pt,
  section(d.status.title) + status-ring(),
  {
    section(l.follow_title)
    for item in d.follow {
      grid(
        columns: (1fr, auto),
        column-gutter: 8pt,
        align: (left + horizon, right + horizon),
        {
          item.label
          if item.detail != "" {
            linebreak()
            text(8pt, fill: ink-2, item.detail)
          }
        },
        text(weight: "semibold", item.value),
      )
      v(-2pt)
      line(length: 100%, stroke: 0.5pt + hairline)
    }
  },
)
