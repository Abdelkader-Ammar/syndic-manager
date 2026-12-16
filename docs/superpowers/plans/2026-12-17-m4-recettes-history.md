# M4 — Recettes, payments, past years and history import

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Record, correct and void payments for any fiscal year (including added past years), see
every unit's status, arrears and full history, and attach old `.db` files year by year.

**Architecture:** Pure rules in `domain/dues.rs` (status, receipt number). Repositories
`db/payments.rs` (writes, numbering in the same transaction) and `db/ledger.rs` (read models:
unit balances, owner summaries, history grid). `import/legacy.rs` gains `inspect_history` /
`apply_history`. The UI never computes money: every figure comes from the ledger.

**Spec:** `docs/superpowers/specs/2026-12-16-syndic-manager-design.md` §7, §8.1, §9.6

## Global Constraints

- Due = unit override, else category fee for the year; inactive unit or no fee → 0 (exonéré).
- Status: due 0 → exempt; paid 0 → unpaid; paid < due → partial; else paid (surplus = avance).
- Arrears for year Y = Σ over years < Y of max(0, due − paid), voided payments excluded.
- Receipt number `{receipt_prefix}-{YEAR}-{SEQ:04}`, SEQ from `receipt_counters`, assigned inside
  the insert transaction; never reused. Editing keeps the number; void keeps the row.
- `payer_name` = current owner's name at creation (snapshot), editable in the payment dialog.
- History import: user-chosen fiscal year; units by code, owners by normalized name; existing
  receipt numbers skipped; settings untouched; backup `syndic.db.avant-import-<ts>` first;
  per-year totals cross-checked before commit.
- New UI text in both `fr.ts` and `en.ts`; plain, short copy.

## Review Focus

1. Two payments saved back to back → consecutive receipt numbers, no collision, even after a void.
2. Payment of 0, negative, or a date outside any plausible range → rejected inline.
3. History file whose units are all already present, imported twice → second run imports 0.
4. Unit inactive in 2026 but with 2025 payments → 2025 history still shows them.
5. Category fee changed after payments exist → statuses recompute; payments untouched.

---

### Task 1: Audit fixes (interface guidelines + animation performance)
Apply the findings reported in the session: "…" on loading/placeholders; Field `name`,
`autocomplete="off"`, spellcheck off for mono/email; img width/height; YearSelect `role=option` on
buttons; EmptyState `<h2>`; confirm category delete and logo removal; unsaved-changes guard on
Résidence; Dialog `overscroll-behavior: contain`; headings `text-wrap: balance`; buttons
`touch-action: manipulation`; sidebar drag via rAF with store write on pointerup; no box-shadow /
filter / page-background transitions. Commit `fix(ui): interface guidelines and animation audit`.

### Task 2: Domain rules (Rust, TDD)
`domain/dues.rs`: `status(due: i64, paid: i64) -> Status { Exempt, Unpaid, Partial, Paid }`,
`receipt_number(prefix: &str, year: i32, seq: i64) -> String`.
Tests: four statuses + surplus; `receipt_number("VJ", 2026, 7) == "VJ-2026-0007"`; empty prefix → `REC`.

### Task 3: Payments, ledger, previous year (Rust, TDD) + commands
- `payments::create(conn, &PaymentInput) -> Payment`, `update(conn, id, &PaymentInput)`,
  `void(conn, id, reason)`, `list_year(conn, year) -> Vec<PaymentRow>`, `list_unit(conn, unit_id)`.
- `ledger::unit_balances(conn, year) -> Vec<UnitBalance>`, `ledger::owner_summaries(conn, year)`,
  `ledger::history(conn) -> History { years, rows: Vec<HistoryRow { unit…, cells: Vec<Cell> }> }`.
- `years::open_previous(conn) -> i32` (min − 1, copies min's fees).
- Tests: numbering sequence + void + edit keeps number; amount > 0; payer snapshot; due from
  override/category/inactive; statuses; arrears across years; owner summary sums units;
  history grid; open_previous idempotent per call and copies fees.
- Commands for all of the above. Commit `feat(payments): payments, ledger and previous years`.

### Task 4: History import (Rust, TDD) + commands
`legacy::inspect_history(src, target, year: Option<i32>) -> HistoryReport` and
`legacy::apply_history(src, target, year, fees) -> ImportResult`; command wrappers take a temp copy
and back up the target first. Tests: proposes the most frequent payment year; matches units by
code; creates missing units/categories; owner-changed list; skips duplicate receipt numbers;
second run imports 0; settings untouched; totals cross-check. Commit `feat(import): history files`.

### Task 5: Recettes UI
Views Plan · Propriétaires · Journal · Historique with search and category/status filters; unit and
owner side panels (due, paid, remaining, arrears, payments across years, edit/void); payment
dialog (unit picker when opened from the top bar, amount pre-filled with the remaining due, date,
method, reference, note, payer); void dialog with reason; top bar "Nouveau paiement" enabled when
units exist; Aperçu stat cards fed by the ledger. Commit `feat(ui): recettes and payments`.

### Task 6: Exercices UI + wrap-up
"Ajouter l'exercice {min−1}" and "Importer un fichier d'un exercice antérieur" (LegacyImport in
history mode with year select and owner-changed list). CHANGELOG, merge to main, push.
