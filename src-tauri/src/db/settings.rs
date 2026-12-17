//! Key/value community settings. Only known keys are accepted; missing keys read as defaults.

use super::AppResult;
use crate::error::AppError;
use rusqlite::{Connection, params};
use std::collections::BTreeMap;

/// Every accepted setting key with its default value. Nothing community-specific lives here.
pub const SETTING_KEYS: &[(&str, &str)] = &[
    ("community_name", ""),
    ("address", ""),
    ("city", ""),
    ("phone", ""),
    ("email", ""),
    ("rib", ""),
    ("receipt_prefix", "REC"),
    ("receipt_footer", ""),
    ("accent_color", "#2F55D4"),
    ("theme", "system"),
    ("currency_label", "DT"),
    ("currency_decimals", "3"),
    ("documents_dir", ""),
    ("setup_done", "0"),
    // Interface preferences
    ("language", ""),
    ("ui_zoom", "1"),
    ("sidebar_width", "248"),
    ("sidebar_collapsed", "0"),
];

pub fn get_all(conn: &Connection) -> AppResult<BTreeMap<String, String>> {
    let mut out: BTreeMap<String, String> = SETTING_KEYS
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
    let mut stmt = conn.prepare("SELECT key, value FROM settings")?;
    let rows = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?;
    for row in rows {
        let (k, v) = row?;
        if out.contains_key(&k) {
            out.insert(k, v);
        }
    }
    Ok(out)
}

/// Checks the values that end up on receipts and amounts.
fn validate(key: &str, value: &str) -> AppResult<()> {
    let v = value.trim();
    match key {
        "receipt_prefix"
            if v.is_empty() || v.len() > 8 || !v.chars().all(|c| c.is_ascii_alphanumeric()) =>
        {
            Err(AppError::validation("setting.prefix", &[]))
        }
        "currency_label" if v.is_empty() || v.chars().count() > 6 => {
            Err(AppError::validation("setting.currency_label", &[]))
        }
        "currency_decimals" if !matches!(v, "0" | "2" | "3") => {
            Err(AppError::validation("setting.decimals", &[]))
        }
        _ => Ok(()),
    }
}

/// Writes all values in one transaction. Fails without writing anything if any key is unknown
/// or a value is invalid.
pub fn set_many(conn: &Connection, values: &BTreeMap<String, String>) -> AppResult<()> {
    if let Some(bad) = values
        .keys()
        .find(|k| !SETTING_KEYS.iter().any(|(known, _)| known == k))
    {
        return Err(AppError::InvalidSetting(bad.clone()));
    }
    for (k, v) in values {
        validate(k, v)?;
    }
    super::savepoint(conn, || {
        let mut stmt = conn.prepare(
            "INSERT INTO settings(key, value) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        )?;
        for (k, v) in values {
            stmt.execute(params![k, v])?;
        }
        Ok(())
    })
}
