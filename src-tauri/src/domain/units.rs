//! Unit codes, owner names and the "paste from Excel" format (spec §8, §9.8).

use serde::Serialize;
use std::collections::HashSet;
use unicode_normalization::UnicodeNormalization;

/// Block a unit belongs to: the text before the first `-` or `/` of its code.
/// `A-R-1` → `A`, `J1/3` → `J1`, `V12` → `V12`.
pub fn derive_block(code: &str) -> String {
    let code = code.trim();
    code.split(['-', '/'])
        .next()
        .unwrap_or(code)
        .trim()
        .to_string()
}

/// Key used to recognise the same owner written differently: trimmed, single-spaced,
/// lowercase, without accents.
pub fn normalize_name(name: &str) -> String {
    name.nfd()
        .filter(|c| !unicode_normalization::char::is_combining_mark(*c))
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PasteRow {
    pub line: usize,
    pub code: String,
    pub owner: String,
    pub category: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PasteError {
    pub line: usize,
    pub message: String,
}

#[derive(Debug, Default, Serialize)]
pub struct PasteResult {
    pub rows: Vec<PasteRow>,
    pub errors: Vec<PasteError>,
}

const HEADER_WORDS: &[&str] = &["code", "logement", "n°", "numéro", "numero"];

/// Parses rows copied from a spreadsheet: `code ⇥ propriétaire ⇥ catégorie`, tab or `;` separated.
/// Line numbers are 1-based and refer to the pasted text.
pub fn parse_paste(text: &str) -> PasteResult {
    let mut out = PasteResult::default();
    let mut seen = HashSet::new();
    for (i, raw) in text.lines().enumerate() {
        let line = i + 1;
        if raw.trim().is_empty() {
            continue;
        }
        let sep = if raw.contains('\t') { '\t' } else { ';' };
        let cells: Vec<&str> = raw.split(sep).map(str::trim).collect();
        let code = cells.first().copied().unwrap_or("");
        if line == 1 && HEADER_WORDS.contains(&code.to_lowercase().as_str()) {
            continue;
        }
        if code.is_empty() {
            out.errors.push(PasteError {
                line,
                message: crate::error::msg("paste.missing_code", &[]),
            });
            continue;
        }
        if !seen.insert(code.to_lowercase()) {
            out.errors.push(PasteError {
                line,
                message: crate::error::msg("paste.duplicate", &[("code", code)]),
            });
            continue;
        }
        out.rows.push(PasteRow {
            line,
            code: code.to_string(),
            owner: cells.get(1).copied().unwrap_or("").to_string(),
            category: cells.get(2).copied().unwrap_or("").to_string(),
        });
    }
    out
}

#[cfg(test)]
#[path = "units_tests.rs"]
mod tests;
