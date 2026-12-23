//! Printable documents (receipt, yearly reports) rendered with Typst into PDF bytes.
//! Everything is generated on demand from the database; fonts are embedded in the binary.

mod reports;

pub use reports::{expense_report, report, summary};

use crate::db::{AppResult, assets, ledger, payments, settings};
use crate::domain::money::{self, Lang};
use crate::error::AppError;
use rusqlite::Connection;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use typst::foundations::{Bytes, Dict, IntoValue};
use typst_as_lib::TypstEngine;
use typst_layout::PagedDocument;

const RECEIPT: &str = include_str!("receipt.typ");
const FONTS: [&[u8]; 4] = [
    include_bytes!("../../fonts/DMSans-Regular.ttf"),
    include_bytes!("../../fonts/DMSans-Medium.ttf"),
    include_bytes!("../../fonts/DMSans-SemiBold.ttf"),
    include_bytes!("../../fonts/DMSans-Bold.ttf"),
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
    // Where the unit stands for the year as of this receipt (later payments are not counted).
    let due = ledger::unit_balances(conn, p.fiscal_year)?
        .into_iter()
        .find(|b| b.unit_id == p.unit_id)
        .map_or(0, |b| b.due);
    let paid_to_date: i64 = conn.query_row(
        "SELECT coalesce(sum(amount), 0) FROM payments
         WHERE unit_id = ?1 AND fiscal_year = ?2 AND voided_at IS NULL
           AND (paid_on < ?3 OR (paid_on = ?3 AND id <= ?4))",
        rusqlite::params![p.unit_id, p.fiscal_year, p.paid_on, p.id],
        |r| r.get(0),
    )?;
    let remaining = (due - paid_to_date).max(0);
    let footer = ctx.get("receipt_footer");
    let data = json!({
        "lang": ctx.lang.code(),
        "labels": {
            "title": ctx.pick("Reçu", "Receipt"),
            "received_from": ctx.pick("Reçu de", "Received from"),
            "receipt_no": ctx.pick("N° de reçu", "Receipt no."),
            "date": ctx.pick("Date", "Date"),
            "method": ctx.pick("Paiement", "Payment"),
            "reference": ctx.pick("Référence", "Reference"),
            "description": ctx.pick("Désignation", "Description"),
            "amount": ctx.pick("Montant", "Amount"),
            "total": ctx.pick("Total reçu", "Total received"),
            "remaining": format!("{} {}", ctx.pick("Reste à payer", "Remaining"), p.fiscal_year),
            "bank": "RIB",
            "voided": ctx.pick("ANNULÉ", "VOID"),
        },
        "residence": ctx.residence(),
        "receipt_no": p.receipt_no,
        "date": money::date_long(&p.paid_on, ctx.lang),
        "method": method_label(&p.method, ctx.lang),
        "reference": p.reference.clone().unwrap_or_default(),
        "payer": p.payer_name.clone().filter(|s| !s.trim().is_empty()).unwrap_or_else(|| "—".into()),
        "unit_line": format!("{} · {category}", p.unit_code),
        "description": format!("{} {}", ctx.pick("Cotisation annuelle", "Annual contribution"), p.fiscal_year),
        "amount": ctx.money(p.amount),
        "remaining": ctx.money(remaining),
        "rib": ctx.get("rib"),
        "footer": if footer.is_empty() { ctx.pick("Merci pour votre confiance.", "Thank you for your trust.").to_string() } else { footer },
        "voided": p.voided,
    });
    render(RECEIPT, data, logo(conn)?)
}

#[cfg(test)]
mod tests;
