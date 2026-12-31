//! The three yearly documents: dues, expenses, and the one-page summary of both.

use super::{Ctx, logo, method_label, render};
use crate::db::AppResult;
use crate::db::expenses::{self, TypeTotal};
use crate::db::ledger::{self, CategoryProgress, YearSummary};
use crate::domain::dues::Status;
use crate::domain::money::{self, Lang};
use rusqlite::Connection;
use serde_json::{Value, json};
use std::f64::consts::PI;

const DUES: &str = concat!(include_str!("base.typ"), include_str!("report.typ"));
const EXPENSES: &str = concat!(include_str!("base.typ"), include_str!("expenses.typ"));
const SUMMARY: &str = concat!(include_str!("base.typ"), include_str!("summary.typ"));

/// Same hues as the app's status colours (light theme).
const STATUS_COLORS: [(Status, &str); 4] = [
    (Status::Paid, "#15803d"),
    (Status::Partial, "#d97706"),
    (Status::Unpaid, "#c81e1e"),
    (Status::Exempt, "#a3a3a3"),
];

const MONTHS_FR: [&str; 12] = [
    "janv.", "févr.", "mars", "avr.", "mai", "juin", "juil.", "août", "sept.", "oct.", "nov.",
    "déc.",
];
const MONTHS_EN: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// What every report needs (see base.typ), completed with the fields of `body`.
fn page(ctx: &Ctx, title: &str, year: i32, today: &str, body: Value) -> Value {
    let accent = ctx.get("accent_color");
    let valid = accent.starts_with('#') && accent.len() == 7;
    let mut data = json!({
        "lang": ctx.lang.code(),
        "title": title,
        "subtitle": format!("{} {year}  ·  {} {}", ctx.pick("Exercice", "Fiscal year"), ctx.pick("Généré le", "Generated on"), money::date(today)),
        "year": year,
        "page": "Page",
        "residence": ctx.residence(),
        "accent": if valid { accent.as_str() } else { "#2F55D4" },
    });
    if let (Value::Object(data), Value::Object(body)) = (&mut data, body) {
        data.extend(body);
    }
    data
}

fn month(ctx: &Ctx, i: usize) -> &'static str {
    ctx.pick(MONTHS_FR[i], MONTHS_EN[i])
}

/// Columns of a chart by month: one bar per series, all on the same scale.
fn months(ctx: &Ctx, year: i32, today: &str, series: &[&[i64]]) -> Vec<Value> {
    let max = series
        .iter()
        .flat_map(|s| s.iter())
        .copied()
        .max()
        .unwrap_or(0)
        .max(1);
    (0..12)
        .map(|i| {
            json!({
                "label": month(ctx, i),
                "current": today.get(0..7) == Some(&*format!("{year}-{:02}", i + 1)),
                "values": series.iter().map(|s| ctx.short(s[i], false)).collect::<Vec<_>>(),
                "ratios": series.iter().map(|s| s[i] as f64 / max as f64).collect::<Vec<_>>(),
            })
        })
        .collect()
}

fn figure(label: &str, value: String) -> Value {
    json!({ "label": label, "value": value })
}

/// An amount that may be unknown.
fn known(ctx: &Ctx, amount: Option<i64>) -> String {
    amount.map_or("—".into(), |v| ctx.short(v, true))
}

/// Label of the money in the bank: what is there today, or what was there when a past year ended.
fn bank_label(ctx: &Ctx, year: i32, today: &str, now: String) -> String {
    let past = today.get(0..4).is_some_and(|y| *year.to_string() < *y);
    if past {
        ctx.pick("En banque au 31 décembre", "In the bank on 31 December")
            .into()
    } else {
        now
    }
}

fn status_label(s: Status, ctx: &Ctx) -> &'static str {
    match s {
        Status::Paid => ctx.pick("Payé", "Paid"),
        Status::Partial => ctx.pick("Partiel", "Partial"),
        Status::Unpaid => ctx.pick("Impayé", "Unpaid"),
        Status::Exempt => ctx.pick("Exonéré", "Exempt"),
    }
}

fn status_color(s: Status) -> &'static str {
    STATUS_COLORS
        .iter()
        .find(|(status, _)| *status == s)
        .map_or("#999", |(_, color)| color)
}

fn status_counts(s: &YearSummary) -> [(Status, usize); 4] {
    [
        (Status::Paid, s.units_paid),
        (Status::Partial, s.units_partial),
        (Status::Unpaid, s.units_unpaid),
        (Status::Exempt, s.units_exempt),
    ]
}

/// Legend and centre of the ring. Statuses nobody is in are left out (an "Exonéré" line at 0 only
/// raises questions).
fn status(ctx: &Ctx, s: &YearSummary) -> Value {
    let counts = status_counts(s);
    let units: usize = counts.iter().map(|(_, n)| n).sum();
    json!({
        "title": ctx.pick("État des logements", "Units by status"),
        "value": format!("{} / {units}", s.units_paid),
        "label": ctx.pick("à jour", "up to date"),
        "rows": counts
            .iter()
            .filter(|(_, n)| *n > 0)
            .map(|(st, n)| json!({ "label": status_label(*st, ctx), "count": n.to_string(), "color": status_color(*st) }))
            .collect::<Vec<_>>(),
    })
}

/// Ring of status segments, shapes only (labels are set by Typst next to it).
fn donut_svg(counts: &[(Status, usize)]) -> Vec<u8> {
    let total: usize = counts.iter().map(|(_, n)| n).sum();
    let (c, r, w) = (60.0, 50.0, 16.0);
    let mut out = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="120" height="120" viewBox="0 0 120 120"><circle cx="{c}" cy="{c}" r="{r}" fill="none" stroke="#f0f0f0" stroke-width="{w}"/>"##
    );
    let visible: Vec<_> = counts.iter().filter(|(_, n)| *n > 0).collect();
    if total > 0 {
        let gap = if visible.len() > 1 { 0.03 } else { 0.0 };
        let mut start = -PI / 2.0;
        for (status, n) in visible {
            let sweep = *n as f64 / total as f64 * 2.0 * PI;
            let color = status_color(*status);
            if sweep >= 2.0 * PI - 1e-9 {
                out += &format!(
                    r#"<circle cx="{c}" cy="{c}" r="{r}" fill="none" stroke="{color}" stroke-width="{w}"/>"#
                );
            } else {
                let (a0, a1) = (start + gap / 2.0, start + sweep - gap / 2.0);
                let (x0, y0) = (c + r * a0.cos(), c + r * a0.sin());
                let (x1, y1) = (c + r * a1.cos(), c + r * a1.sin());
                let large = if a1 - a0 > PI { 1 } else { 0 };
                out += &format!(
                    r#"<path d="M{x0:.3},{y0:.3} A{r},{r} 0 {large} 1 {x1:.3},{y1:.3}" fill="none" stroke="{color}" stroke-width="{w}"/>"#
                );
            }
            start += sweep;
        }
    }
    out += "</svg>";
    out.into_bytes()
}

/// Length of a bar, 0 to 1.
fn share(part: i64, whole: i64) -> f64 {
    if whole > 0 {
        (part as f64 / whole as f64).min(1.0)
    } else {
        0.0
    }
}

/// Collection rate of each category, for a list of bars.
fn category_bars(ctx: &Ctx, categories: &[CategoryProgress]) -> Vec<Value> {
    categories
        .iter()
        .map(|c| {
            json!({
                "name": c.name,
                "ratio": share(c.collected, c.due),
                "detail": format!("{} / {}", ctx.short(c.collected, false), ctx.short(c.due, true)),
                "value": ctx.pct(c.collected, c.due),
            })
        })
        .collect()
}

/// Dues of a year: figures and charts, then one table per category.
pub fn report(conn: &Connection, year: i32, today: &str) -> AppResult<Vec<u8>> {
    let ctx = Ctx::load(conn)?;
    let o = ledger::overview(conn, year, today)?;
    let s = &o.summary;
    let balances = ledger::unit_balances(conn, year)?;

    let mut tables: Vec<Value> = vec![];
    for c in &o.categories {
        let rows: Vec<Value> = balances
            .iter()
            .filter(|b| b.category_id == c.id)
            .map(|b| {
                json!({
                    "code": b.code,
                    "owner": b.owner_name.clone().unwrap_or_else(|| "—".into()),
                    "paid": ctx.money(b.paid),
                    "remaining": ctx.money(b.remaining),
                    "owing": matches!(b.status, Status::Unpaid | Status::Partial),
                })
            })
            .collect();
        // The dues of the category: the amount most of its units owe (a few may have their own).
        let mut dues: Vec<i64> = balances
            .iter()
            .filter(|b| b.category_id == c.id && b.due > 0)
            .map(|b| b.due)
            .collect();
        dues.sort_unstable();
        let fee = dues
            .chunk_by(|a, b| a == b)
            .max_by_key(|g| g.len())
            .map(|g| g[0])
            .unwrap_or(0);
        tables.push(json!({
            "name": c.name,
            "color": c.color,
            "fee": if fee > 0 { format!("{} {}", ctx.money(fee), ctx.pick("par logement", "per unit")) } else { String::new() },
            "rows": rows,
            "total": { "paid": ctx.money(c.collected), "remaining": ctx.money(c.remaining) },
        }));
    }

    let body = json!({
        "labels": {
            "rate_title": ctx.pick("Recouvrement par catégorie", "Collection rate by category"),
            "months_title": ctx.pick("Encaissements par mois", "Collections by month"),
            "detail_title": ctx.pick("Détail par catégorie", "Detail by category"),
            "col_unit": ctx.pick("Logement", "Unit"),
            "col_owner": ctx.pick("Propriétaire", "Owner"),
            "fee": ctx.pick("Cotisation", "Dues"),
            "col_paid": ctx.pick("Payé", "Paid"),
            "col_remaining": ctx.pick("Reste", "Remaining"),
            "total": "Total",
        },
        "figures": [
            figure(ctx.pick("Total dû", "Total due"), ctx.short(s.due, true)),
            figure(ctx.pick("Encaissé", "Collected"), ctx.short(s.collected, true)),
            figure(ctx.pick("Reste à encaisser", "Outstanding"), ctx.short(s.outstanding, true)),
            figure(
                &bank_label(&ctx, year, today, ctx.pick("Solde réel en banque", "Actual bank balance").into()),
                known(&ctx, s.balance),
            ),
        ],
        "status": status(&ctx, s),
        // Names and bars only: the amounts are in the tables that follow.
        "categories": o.categories.iter().map(|c| json!({ "name": c.name, "ratio": share(c.collected, c.due) })).collect::<Vec<_>>(),
        "months": months(&ctx, year, today, &[&o.monthly]),
        "tables": tables,
    });
    let title = ctx.pick("Rapport des cotisations", "Dues report");
    let mut extra = logo(conn)?;
    extra.push(("donut", donut_svg(&status_counts(s))));
    render(DUES, page(&ctx, title, year, today, body), extra)
}

/// Expenses listed at the end of the expenses report.
const LATEST: usize = 8;

/// Expenses of a year: graph by month, amounts by type and month, latest expenses.
pub fn expense_report(conn: &Connection, year: i32, today: &str) -> AppResult<Vec<u8>> {
    let ctx = Ctx::load(conn)?;
    let y = expenses::year(conn, year, today)?;
    let cell = |v: i64| match v {
        0 => String::new(),
        v => ctx.short(v, false),
    };
    let row = |name: &str, color: &str, monthly: &[i64], total: i64| {
        json!({
            "name": name,
            "color": color,
            "cells": monthly.iter().map(|v| cell(*v)).collect::<Vec<_>>(),
            "total": ctx.short(total, false),
        })
    };
    let highest = (0..12).rev().max_by_key(|i| y.monthly[*i]).unwrap_or(0);
    let highest_label = match y.monthly[highest] {
        0 => ctx.pick("Mois le plus élevé", "Highest month").to_string(),
        _ => format!(
            "{} ({})",
            ctx.pick("Mois le plus élevé", "Highest month"),
            month(&ctx, highest)
        ),
    };
    let body = json!({
        "labels": {
            "months_title": ctx.pick("Dépenses par mois", "Expenses by month"),
            "types_title": ctx.pick("Dépenses par type", "Expenses by type"),
            "latest_title": ctx.pick("Dernières dépenses", "Latest expenses"),
            "empty": ctx.pick("Aucune dépense enregistrée", "No expense recorded"),
            "col_type": ctx.pick("Type", "Type"),
            "col_date": ctx.pick("Date", "Date"),
            "col_note": ctx.pick("Description", "Description"),
            "col_method": ctx.pick("Mode", "Method"),
            "col_amount": ctx.pick("Montant", "Amount"),
            "total": "Total",
        },
        "figures": [
            figure(ctx.pick("Dépensé", "Spent"), ctx.short(y.total, true)),
            figure(ctx.pick("Moyenne par mois", "Monthly average"), ctx.short(y.average, true)),
            figure(&highest_label, ctx.short(y.monthly[highest], true)),
            figure(
                ctx.pick("Dépenses à payer", "Expenses to pay"),
                y.to_pay.iter().filter(|p| p.due).count().to_string(),
            ),
        ],
        "months": months(&ctx, year, today, &[&y.monthly]),
        "month_names": (0..12).map(|i| month(&ctx, i)).collect::<Vec<_>>(),
        "types": y.by_type.iter().map(|t| row(&t.name, &t.color, &t.monthly, t.total)).collect::<Vec<_>>(),
        "total": row("Total", "", &y.monthly, y.total),
        "latest": y.expenses.iter().take(LATEST).map(|e| json!({
            "date": money::date(&e.paid_on),
            "type": e.type_name,
            "color": e.color,
            "note": e.note.clone().unwrap_or_default(),
            "method": method_label(&e.method, ctx.lang),
            "amount": ctx.money(e.amount),
        })).collect::<Vec<_>>(),
    });
    let title = ctx.pick("Rapport des dépenses", "Expenses report");
    render(EXPENSES, page(&ctx, title, year, today, body), logo(conn)?)
}

/// Lines of each list in the summary, so that it always holds on one page.
const LISTED: usize = 6;

/// Income, expenses and balance of a year on one page.
pub fn summary(conn: &Connection, year: i32, today: &str) -> AppResult<Vec<u8>> {
    let ctx = Ctx::load(conn)?;
    let o = ledger::overview(conn, year, today)?;
    let s = &o.summary;

    let mut categories = category_bars(&ctx, &o.categories);
    if categories.len() > LISTED {
        let (due, collected) = o.categories[LISTED - 1..]
            .iter()
            .fold((0, 0), |(d, c), x| (d + x.due, c + x.collected));
        categories.truncate(LISTED - 1);
        categories.push(json!({
            "name": ctx.pick("Autres", "Other"),
            "ratio": share(collected, due),
            "detail": format!("{} / {}", ctx.short(collected, false), ctx.short(due, true)),
            "value": ctx.pct(collected, due),
        }));
    }
    let type_bar = |name: &str, total: i64| {
        json!({
            "name": name,
            "ratio": total as f64 / s.spent.max(1) as f64,
            "detail": ctx.short(total, true),
            "value": ctx.pct(total, s.spent),
        })
    };
    // Too many for the page: the smallest are added up, the others keep their order.
    let mut rest: Vec<&TypeTotal> = vec![];
    if o.expense_types.len() > LISTED {
        rest.extend(&o.expense_types);
        rest.sort_by_key(|t| t.total);
        rest.truncate(o.expense_types.len() - (LISTED - 1));
    }
    let mut types: Vec<Value> = o
        .expense_types
        .iter()
        .filter(|t| !rest.iter().any(|r| r.name == t.name))
        .map(|t| type_bar(&t.name, t.total))
        .collect();
    if !rest.is_empty() {
        let total = rest.iter().map(|t| t.total).sum();
        types.push(type_bar(ctx.pick("Autres", "Other"), total));
    }

    let owing = s.units_unpaid + s.units_partial;
    let units = match (ctx.lang, owing) {
        (Lang::Fr, 0 | 1) => format!("{owing} logement"),
        (Lang::Fr, _) => format!("{owing} logements"),
        (Lang::En, 1) => format!("{owing} unit"),
        (Lang::En, _) => format!("{owing} units"),
    };
    let mut to_pay: Vec<&str> = o.to_pay.iter().map(|p| p.name.as_str()).collect();
    to_pay.dedup();
    let names = match to_pay.len() {
        0..=3 => to_pay.join(", "),
        _ => format!("{}…", to_pay[..3].join(", ")),
    };

    let mut follow = vec![
        json!({ "label": format!("{} {year}", ctx.pick("Cotisations à encaisser", "Dues to collect")), "detail": units, "value": ctx.short(s.outstanding, true) }),
        json!({ "label": ctx.pick("Arriérés des années précédentes", "Arrears from previous years"), "detail": "", "value": ctx.short(s.arrears, true) }),
        json!({ "label": ctx.pick("Dépenses à payer", "Expenses to pay"), "detail": names, "value": o.to_pay.len().to_string() }),
    ];
    // The year's figures follow the dues; the bank follows the days. Show what separates them.
    if let (Some(opening), Some(balance)) = (s.opening, s.balance) {
        let other = balance - (opening + s.collected - s.spent);
        if other != 0 {
            follow.push(json!({
                "label": ctx.pick("Autres mouvements en banque", "Other bank movements"),
                "detail": ctx.pick("Paiements d'autres exercices, corrections", "Payments for other years, corrections"),
                "value": ctx.short(other, true),
            }));
        }
    }
    let now = format!(
        "{} {}",
        ctx.pick("En banque au", "In the bank on"),
        money::date(today)
    );

    let body = json!({
        "labels": {
            "months_title": ctx.pick("Recettes et dépenses par mois", "Income and expenses by month"),
            "income": ctx.pick("Recettes", "Income"),
            "expenses": ctx.pick("Dépenses", "Expenses"),
            "categories_title": ctx.pick("Recettes par catégorie", "Income by category"),
            "types_title": ctx.pick("Dépenses par type", "Expenses by type"),
            "no_expense": ctx.pick("Aucune dépense enregistrée", "No expense recorded"),
            "follow_title": ctx.pick("À suivre", "To follow up"),
        },
        "figures": [
            figure(ctx.pick("En banque au 1er janvier", "In the bank on 1 January"), known(&ctx, s.opening)),
            figure(ctx.pick("Encaissé", "Collected"), ctx.short(s.collected, true)),
            figure(ctx.pick("Dépensé", "Spent"), ctx.short(s.spent, true)),
            figure(&bank_label(&ctx, year, today, now), known(&ctx, s.balance)),
        ],
        "months": months(&ctx, year, today, &[&o.monthly, &o.spent_monthly]),
        "categories": categories,
        "types": types,
        "status": status(&ctx, s),
        "follow": follow,
    });
    let title = ctx.pick("Bilan de la résidence", "Residence summary");
    let mut extra = logo(conn)?;
    extra.push(("donut", donut_svg(&status_counts(s))));
    render(SUMMARY, page(&ctx, title, year, today, body), extra)
}
