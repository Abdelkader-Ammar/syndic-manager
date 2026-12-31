//! Forward-only schema migrations. Never edit a migration that has shipped; add a new one.

use rusqlite_migration::{M, Migrations};

/// Every migration, oldest first. The schema version is the number of entries, so adding one
/// here is all it takes for `db::open` to back the file up before upgrading it.
const STEPS: &[&str] = &[V1, V2, V3, V4, V5];

/// Schema version reached after all migrations (SQLite `user_version`).
pub const LATEST: usize = STEPS.len();

const V1: &str = r#"
CREATE TABLE settings (
    key   TEXT PRIMARY KEY,
    value TEXT NOT NULL
);

CREATE TABLE assets (
    key  TEXT PRIMARY KEY,
    mime TEXT NOT NULL,
    data BLOB NOT NULL
);

CREATE TABLE categories (
    id         INTEGER PRIMARY KEY,
    name       TEXT NOT NULL UNIQUE,
    color      TEXT NOT NULL,
    sort_order INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE owners (
    id         INTEGER PRIMARY KEY,
    full_name  TEXT NOT NULL,
    phone      TEXT,
    email      TEXT,
    notes      TEXT,
    created_at TEXT NOT NULL DEFAULT '',
    updated_at TEXT NOT NULL DEFAULT ''
);

CREATE TABLE units (
    id          INTEGER PRIMARY KEY,
    code        TEXT NOT NULL UNIQUE,
    category_id INTEGER NOT NULL REFERENCES categories(id),
    block       TEXT NOT NULL DEFAULT '',
    owner_id    INTEGER REFERENCES owners(id) ON DELETE SET NULL,
    notes       TEXT,
    active      INTEGER NOT NULL DEFAULT 1,
    sort_order  INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE fiscal_years (
    year            INTEGER PRIMARY KEY,
    opening_balance INTEGER NOT NULL DEFAULT 0,  -- millimes, manual, first year only
    opened_at       TEXT NOT NULL,
    closed_at       TEXT
);

CREATE TABLE year_fees (
    year        INTEGER NOT NULL REFERENCES fiscal_years(year),
    category_id INTEGER NOT NULL REFERENCES categories(id),
    amount      INTEGER NOT NULL CHECK (amount >= 0),     -- millimes
    PRIMARY KEY (year, category_id)
);

CREATE TABLE unit_fee_overrides (
    year    INTEGER NOT NULL REFERENCES fiscal_years(year),
    unit_id INTEGER NOT NULL REFERENCES units(id),
    amount  INTEGER NOT NULL CHECK (amount >= 0),         -- millimes, 0 = exonéré
    reason  TEXT,
    PRIMARY KEY (year, unit_id)
);

CREATE TABLE payments (
    id          INTEGER PRIMARY KEY,
    unit_id     INTEGER NOT NULL REFERENCES units(id),
    fiscal_year INTEGER NOT NULL REFERENCES fiscal_years(year),
    amount      INTEGER NOT NULL CHECK (amount > 0),      -- millimes
    paid_on     TEXT NOT NULL,                            -- YYYY-MM-DD
    method      TEXT NOT NULL,
    reference   TEXT,
    note        TEXT,
    payer_name  TEXT,
    receipt_no  TEXT NOT NULL UNIQUE,
    created_at  TEXT NOT NULL,
    updated_at  TEXT NOT NULL,
    voided_at   TEXT,
    void_reason TEXT,
    legacy_id   INTEGER
);
CREATE INDEX payments_unit_year ON payments(unit_id, fiscal_year);
CREATE INDEX payments_year ON payments(fiscal_year);

CREATE TABLE receipt_counters (
    year     INTEGER PRIMARY KEY,
    last_seq INTEGER NOT NULL DEFAULT 0
);
"#;

/// V2: a category can show its units grouped by block (apartment buildings).
const V2: &str = "ALTER TABLE categories ADD COLUMN group_by_block INTEGER NOT NULL DEFAULT 0;";

/// V3: this PC's place in a shared residence (see `sync`), and the PC a payment was recorded on.
const V3: &str = r#"
CREATE TABLE sync_state (
    id          INTEGER PRIMARY KEY CHECK (id = 1),
    residence   TEXT NOT NULL,
    host        TEXT NOT NULL,
    device_id   TEXT NOT NULL,
    device_name TEXT NOT NULL,
    version     INTEGER NOT NULL,
    synced_at   TEXT NOT NULL
);
ALTER TABLE payments ADD COLUMN recorded_by TEXT;
"#;

/// V4: expenses, and the money in the bank. `expense_types.every` is the number of months between two payments (0 = occasional)
/// and `expenses.month` the month an expense is for, whatever the day it was paid.
/// The opening balance typed for the first year becomes a bank balance dated the day before it.
const V4: &str = r#"
CREATE TABLE expense_types (
    id         INTEGER PRIMARY KEY,
    name       TEXT NOT NULL UNIQUE,
    kind       TEXT NOT NULL CHECK (kind IN ('salary', 'bill', 'other')),
    color      TEXT NOT NULL,
    every      INTEGER NOT NULL DEFAULT 0,
    amount     INTEGER CHECK (amount > 0),              -- millimes, proposed when paying
    starts_on  TEXT NOT NULL,                           -- YYYY-MM
    active     INTEGER NOT NULL DEFAULT 1,
    sort_order INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE expenses (
    id          INTEGER PRIMARY KEY,
    type_id     INTEGER NOT NULL REFERENCES expense_types(id),
    fiscal_year INTEGER NOT NULL REFERENCES fiscal_years(year),
    month       INTEGER NOT NULL CHECK (month BETWEEN 1 AND 12),
    amount      INTEGER NOT NULL CHECK (amount > 0),    -- millimes
    paid_on     TEXT NOT NULL,                          -- YYYY-MM-DD
    method      TEXT NOT NULL,
    reference   TEXT,
    note        TEXT,
    created_at  TEXT NOT NULL,
    updated_at  TEXT NOT NULL,
    recorded_by TEXT
);
CREATE INDEX expenses_type ON expenses(type_id, fiscal_year, month);
CREATE INDEX expenses_year ON expenses(fiscal_year);

CREATE TABLE bank_readings (
    date       TEXT PRIMARY KEY,                        -- YYYY-MM-DD, balance at the end of the day
    amount     INTEGER NOT NULL,                        -- millimes
    created_at TEXT NOT NULL
);
INSERT INTO bank_readings(date, amount, created_at)
SELECT (year - 1) || '-12-31', opening_balance, opened_at
FROM fiscal_years WHERE year = (SELECT min(year) FROM fiscal_years) AND opening_balance <> 0;
ALTER TABLE fiscal_years DROP COLUMN opening_balance;
"#;

/// V5: repairs expenses set up while a year that had not begun was on screen. They started in December
/// of that year (the month of the day, in the wrong year) instead of January, and so did what was paid from there.
/// Changes data only and can run again: see `sync`.
pub const V5: &str = r#"
UPDATE expense_types SET starts_on = substr(starts_on, 1, 4) || '-01'
WHERE starts_on >= '2027-12' AND substr(starts_on, 6) = '12';
UPDATE expenses SET month = 1
WHERE month = 12 AND fiscal_year >= 2027 AND paid_on < fiscal_year || '-02-01';
"#;

pub fn migrations() -> Migrations<'static> {
    Migrations::new(STEPS.iter().map(|sql| M::up(sql)).collect())
}

#[cfg(test)]
mod tests {
    #[test]
    fn migrations_are_valid() {
        assert!(super::migrations().validate().is_ok());
    }
}
