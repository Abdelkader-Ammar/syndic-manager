//! Printable documents (receipt, syndic report) rendered with Typst into PDF bytes.
//! Everything is generated on demand from the database; fonts are embedded in the binary.

use crate::db::{AppResult, assets, ledger, payments, settings};
use crate::domain::dues::Status;
use crate::domain::money::{self, Lang};
use crate::error::AppError;
use rusqlite::Connection;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::f64::consts::PI;
use typst::foundations::{Bytes, Dict, IntoValue};
use typst_as_lib::TypstEngine;
use typst_layout::PagedDocument;

const RECEIPT: &str = include_str!("receipt.typ");
const REPORT: &str = include_str!("report.typ");
const FONTS: [&[u8]; 6] = [
    include_bytes!("../../fonts/IBMPlexSans-Regular.ttf"),
    include_bytes!("../../fonts/IBMPlexSans-Medium.ttf"),
    include_bytes!("../../fonts/IBMPlexSans-SemiBold.ttf"),
    include_bytes!("../../fonts/IBMPlexSans-Bold.ttf"),
    include_bytes!("../../fonts/IBMPlexMono-Regular.ttf"),
    include_bytes!("../../fonts/IBMPlexMono-Medium.ttf"),
];

/// Same hues as the app's status colours (light theme).
const STATUS_COLORS: [(Status, &str); 4] = [
    (Status::Paid, "#15803d"),
    (Status::Partial, "#d97706"),
    (Status::Unpaid, "#c81e1e"),
    (Status::Exempt, "#a3a3a3"),
];

fn render(template: &str, data: Value, extra: Vec<(&str, Vec<u8>)>) -> AppResult<Vec<u8>> {
    let engine = TypstEngine::builder()
        .main_file(template)
        .fonts(FONTS)
        .build();
    let mut inputs = Dict::new();
    inputs.insert("data".into(), data.to_string().into_value());
    for (key, bytes) in extra {
        inputs.insert(key.into(), Bytes::new(bytes).into_value());
    }
    let doc: PagedDocument = engine
        .compile_with_input(inputs)
        .output
        .map_err(|e| AppError::Pdf(format!("{e:?}")))?;
    typst_pdf::pdf(&doc, &Default::default()).map_err(|e| AppError::Pdf(format!("{e:?}")))
}

struct Ctx {
    settings: BTreeMap<String, String>,
    lang: Lang,
    decimals: u32,
    label: String,
}

impl Ctx {
    fn load(conn: &Connection) -> AppResult<Self> {
        let settings = settings::get_all(conn)?;
        let lang = Lang::from_setting(settings.get("language").map(String::as_str).unwrap_or(""));
        let decimals = settings
            .get("currency_decimals")
            .and_then(|v| v.parse().ok())
            .unwrap_or(3);
        let label = settings
            .get("currency_label")
            .cloned()
            .unwrap_or_else(|| "DT".into());
        Ok(Ctx {
            settings,
            lang,
            decimals,
            label,
        })
    }
    fn get(&self, key: &str) -> String {
        self.settings
            .get(key)
            .map(|v| v.trim().to_string())
            .unwrap_or_default()
    }
    fn money(&self, millimes: i64) -> String {
        money::format(millimes, self.decimals, &self.label, self.lang, false)
    }
    fn short(&self, millimes: i64, with_label: bool) -> String {
        let label = if with_label { self.label.as_str() } else { "" };
        money::format(millimes, self.decimals, label, self.lang, true)
    }
    fn pick<'a>(&self, fr: &'a str, en: &'a str) -> &'a str {
        if self.lang == Lang::En { en } else { fr }
    }
    fn residence(&self) -> Value {
        let mut lines = vec![];
        for key in ["address", "city"] {
            let v = self.get(key);
            if !v.is_empty() {
                lines.push(v);
            }
        }
        let phone = self.get("phone");
        if !phone.is_empty() {
            lines.push(format!("{} {phone}", self.pick("Tél :", "Tel:")));
        }
        let email = self.get("email");
        if !email.is_empty() {
            lines.push(email);
        }
        let name = self.get("community_name");
        json!({ "name": if name.is_empty() { "Syndic".to_string() } else { name }, "lines": lines })
    }
    fn pct(&self, part: i64, whole: i64) -> String {
        let p = if whole > 0 {
            (part as f64 / whole as f64 * 100.0).round() as i64
        } else {
            0
        };
        match self.lang {
            Lang::Fr => format!("{p}\u{00A0}%"),
            Lang::En => format!("{p}%"),
        }
    }
}

/// Typst can embed PNG, JPEG and SVG logos as they are stored.
fn logo(conn: &Connection) -> AppResult<Vec<(&'static str, Vec<u8>)>> {
    Ok(assets::get_logo(conn)?
        .map(|(_, bytes)| vec![("logo", bytes)])
        .unwrap_or_default())
}

fn method_label(method: &str, lang: Lang) -> String {
    if lang == Lang::Fr {
        return method.to_string();
    }
    match method {
        "Espèces" => "Cash",
        "Virement" => "Bank transfer",
        "Versement" => "Bank deposit",
        "Chèque" => "Cheque",
        other => other,
    }
    .to_string()
}

pub fn receipt(conn: &Connection, payment_id: i64) -> AppResult<Vec<u8>> {
    let ctx = Ctx::load(conn)?;
    let p = payments::get(conn, payment_id)?;
    let category: String = conn.query_row(
        "SELECT c.name FROM units u JOIN categories c ON c.id = u.category_id WHERE u.id = ?1",
        [p.unit_id],
        |r| r.get(0),
    )?;
    let footer = ctx.get("receipt_footer");
    let data = json!({
        "lang": ctx.lang.code(),
        "labels": {
            "title": ctx.pick("Reçu", "Receipt"),
            "bill_to": ctx.pick("FACTURER À:", "BILL TO:"),
            "receipt_no": ctx.pick("NUMÉRO DE REÇU:", "RECEIPT NUMBER:"),
            "date": "DATE:",
            "payment": ctx.pick("PAIEMENT:", "PAYMENT:"),
            "description": "DESCRIPTION",
            "amount": ctx.pick("MONTANT", "AMOUNT"),
            "subtotal": ctx.pick("Sous-total:", "Subtotal:"),
            "total": "TOTAL:",
            "bank": ctx.pick("COORDONNÉES BANCAIRES", "BANK DETAILS"),
            "voided": ctx.pick("ANNULÉ", "VOID"),
        },
        "residence": ctx.residence(),
        "receipt_no": p.receipt_no,
        "date": money::date(&p.paid_on),
        "method": method_label(&p.method, ctx.lang),
        "payer": p.payer_name.clone().unwrap_or_default(),
        "unit_line": format!("{category} N° {}", p.unit_code),
        "description": format!("{} {}", ctx.pick("Frais de syndic / Cotisation", "Syndic fees / Contribution"), p.fiscal_year),
        "amount": ctx.money(p.amount),
        "rib": ctx.get("rib"),
        "footer": if footer.is_empty() { ctx.pick("Merci pour votre confiance.", "Thank you for your trust.").to_string() } else { footer },
        "voided": p.voided,
    });
    render(RECEIPT, data, logo(conn)?)
}

fn status_label(s: Status, ctx: &Ctx) -> &'static str {
    match s {
        Status::Paid => ctx.pick("Payé", "Paid"),
        Status::Partial => ctx.pick("Partiel", "Partial"),
        Status::Unpaid => ctx.pick("Impayé", "Unpaid"),
        Status::Exempt => ctx.pick("Exonéré", "Exempt"),
    }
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
            let color = STATUS_COLORS
                .iter()
                .find(|(s, _)| s == status)
                .map(|(_, c)| *c)
                .unwrap_or("#999");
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

pub fn report(conn: &Connection, year: i32, today: &str) -> AppResult<Vec<u8>> {
    let ctx = Ctx::load(conn)?;
    let o = ledger::overview(conn, year)?;
    let s = &o.summary;
    let balances = ledger::unit_balances(conn, year)?;
    let units = balances.len();
    let owing = s.units_unpaid + s.units_partial;

    let figures = json!([
        { "label": ctx.pick("Encaissé", "Collected"), "value": ctx.short(s.collected, true),
          "meta": format!("{} {}", ctx.pct(s.collected, s.due), ctx.pick("du dû", "of dues")) },
        { "label": ctx.pick("Reste à encaisser", "Outstanding"), "value": ctx.short(s.outstanding, true),
          "meta": format!("{owing} {}", ctx.pick("logement(s) à régler", "unit(s) owing")) },
        { "label": ctx.pick("Solde", "Balance"), "value": ctx.short(s.balance, true),
          "meta": ctx.pick("Report inclus", "Carry-over included") },
        { "label": ctx.pick("Arriérés", "Arrears"), "value": ctx.short(s.arrears, true),
          "meta": ctx.pick("Exercices précédents", "Earlier years") },
    ]);

    let counts = [
        (Status::Paid, s.units_paid),
        (Status::Partial, s.units_partial),
        (Status::Unpaid, s.units_unpaid),
        (Status::Exempt, s.units_exempt),
    ];
    let status: Vec<Value> = counts
        .iter()
        .map(|(st, n)| {
            json!({
                "label": status_label(*st, &ctx),
                "count": n.to_string(),
                "pct": ctx.pct(*n as i64, units as i64),
                "color": STATUS_COLORS.iter().find(|(s, _)| s == st).map(|(_, c)| *c).unwrap_or("#999"),
            })
        })
        .collect();

    let categories_rate: Vec<Value> = o
        .categories
        .iter()
        .map(|c| {
            json!({
                "name": c.name,
                "rate": if c.due > 0 { (c.collected as f64 / c.due as f64).min(1.0) } else { 0.0 },
                "rate_text": ctx.pct(c.collected, c.due),
                "collected": ctx.short(c.collected, false),
                "due": ctx.short(c.due, true),
            })
        })
        .collect();

    let month_names_fr = [
        "janv.", "févr.", "mars", "avr.", "mai", "juin", "juil.", "août", "sept.", "oct.", "nov.",
        "déc.",
    ];
    let month_names_en = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let max = o.monthly.iter().copied().max().unwrap_or(0).max(1);
    let current_month = today.get(0..7).and_then(|ym| {
        let (y, m) = ym.split_once('-')?;
        (y.parse::<i32>().ok()? == year).then(|| m.parse::<usize>().ok())?
    });
    let months: Vec<Value> = o
        .monthly
        .iter()
        .enumerate()
        .map(|(i, v)| {
            json!({
                "label": if ctx.lang == Lang::En { month_names_en[i] } else { month_names_fr[i] },
                "value": ctx.short(*v, false),
                "ratio": *v as f64 / max as f64,
                "current": current_month == Some(i + 1),
            })
        })
        .collect();

    let mut tables: Vec<Value> = vec![];
    let (mut gd, mut gp, mut gr) = (0, 0, 0);
    for c in &o.categories {
        let rows: Vec<Value> = balances
            .iter()
            .filter(|b| b.category_id == c.id)
            .map(|b| {
                json!({
                    "code": b.code,
                    "owner": b.owner_name.clone().unwrap_or_else(|| "—".into()),
                    "due": ctx.money(b.due),
                    "paid": ctx.money(b.paid),
                    "remaining": ctx.money(b.remaining),
                    "status": status_label(b.status, &ctx),
                    "owing": matches!(b.status, Status::Unpaid | Status::Partial),
                })
            })
            .collect();
        gd += c.due;
        gp += c.collected;
        gr += c.remaining;
        tables.push(json!({
            "name": c.name,
            "color": c.color,
            "count": format!("{} {}", c.units, ctx.pick(if c.units > 1 { "logements" } else { "logement" }, if c.units > 1 { "units" } else { "unit" })),
            "rows": rows,
            "total": { "due": ctx.money(c.due), "paid": ctx.money(c.collected), "remaining": ctx.money(c.remaining) },
        }));
    }

    let accent = ctx.get("accent_color");
    let data = json!({
        "lang": ctx.lang.code(),
        "labels": {
            "title": ctx.pick("Rapport du syndic", "Syndic report"),
            "fiscal_year": ctx.pick("Exercice", "Fiscal year"),
            "generated": ctx.pick("Généré le", "Generated on"),
            "page": "Page",
            "status_title": ctx.pick("État des logements", "Units by status"),
            "rate_title": ctx.pick("Recouvrement par catégorie", "Collection rate by category"),
            "months_title": ctx.pick("Encaissements par mois", "Collections by month"),
            "months_note": format!("{} ({})", ctx.pick("Montants encaissés au titre de l'exercice, par mois de paiement", "Amounts collected for the fiscal year, by month of payment"), ctx.label),
            "detail_title": ctx.pick("Détail par catégorie", "Detail by category"),
            "col_unit": ctx.pick("Logement", "Unit"),
            "col_owner": ctx.pick("Propriétaire", "Owner"),
            "col_due": ctx.pick("Dû", "Due"),
            "col_paid": ctx.pick("Payé", "Paid"),
            "col_remaining": ctx.pick("Reste", "Remaining"),
            "col_status": ctx.pick("Statut", "Status"),
            "total": "Total",
            "overall": ctx.pick("Ensemble de la résidence", "Whole residence"),
            "all_units": format!("{units} {}", ctx.pick("logements", "units")),
        },
        "residence": ctx.residence(),
        "year": year,
        "generated": money::date(today),
        "accent": if accent.starts_with('#') && accent.len() == 7 { accent } else { "#2F55D4".into() },
        "figures": figures,
        "status": status,
        "status_center": { "value": format!("{} / {units}", s.units_paid), "label": ctx.pick("à jour", "up to date") },
        "categories_rate": categories_rate,
        "months": months,
        "tables": tables,
        "grand_total": { "due": ctx.money(gd), "paid": ctx.money(gp), "remaining": ctx.money(gr) },
    });
    let mut extra = logo(conn)?;
    extra.push(("donut", donut_svg(&counts)));
    render(REPORT, data, extra)
}

#[cfg(test)]
mod tests;
