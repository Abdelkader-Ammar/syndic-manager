//! Dues status and receipt numbering (spec §7).

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    /// Nothing due and nothing paid.
    Exempt,
    Unpaid,
    Partial,
    /// Paid in full (a surplus counts as paid). A payment with no fee due also counts as paid.
    Paid,
}

pub fn status(due: i64, paid: i64) -> Status {
    match (due, paid) {
        (0, 0) => Status::Exempt,
        (_, p) if p <= 0 => Status::Unpaid,
        (d, p) if p < d => Status::Partial,
        _ => Status::Paid,
    }
}

/// `PREFIX-YEAR-SEQ` with SEQ on at least 4 digits. An empty prefix becomes `REC`.
pub fn receipt_number(prefix: &str, year: i32, seq: i64) -> String {
    let prefix = match prefix.trim() {
        "" => "REC",
        p => p,
    };
    format!("{prefix}-{year}-{seq:04}")
}

#[cfg(test)]
#[path = "dues_tests.rs"]
mod tests;
