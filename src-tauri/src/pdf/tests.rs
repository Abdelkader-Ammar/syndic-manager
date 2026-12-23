//! Rendering smoke tests. Set `SYNDIC_PDF_OUT` to a folder to keep the PDFs for a visual check.
use super::*;
use crate::db::expenses::{self, ExpenseInput, Kind, TypeInput};
use crate::db::{bank, categories, open, owners, units, years};
use tempfile::TempDir;

fn residence() -> (TempDir, Connection, i64, i64) {
    let t = tempfile::tempdir().unwrap();
    let c = open(&t.path().join("s.db")).unwrap();
    years::ensure(&c, 2025).unwrap();
    years::ensure(&c, 2026).unwrap();
    let values: BTreeMap<String, String> = [
        ("community_name", "Résidence Les Oliviers"),
        ("address", "12 rue des Jasmins"),
        ("city", "Sfax"),
        ("phone", "74 000 000"),
        ("rib", "08 000 0000000000000 00"),
        ("receipt_prefix", "RO"),
        ("accent_color", "#E8772E"),
    ]
    .iter()
    .map(|(k, v)| (k.to_string(), v.to_string()))
    .collect();
    settings::set_many(&c, &values).unwrap();
    let villas = categories::create(&c, "Villas", "#006E2E").unwrap();
    let flats = categories::create(&c, "Appartements", "#D35400").unwrap();
    for y in [2025, 2026] {
        categories::set_fee(&c, y, villas, 300_000).unwrap();
        categories::set_fee(&c, y, flats, 120_000).unwrap();
    }
    let mut first = 0;
    for i in 1..=14 {
        let owner = owners::find_or_create(&c, &format!("Propriétaire Numéro {i}")).unwrap();
        let (code, cat) = if i <= 5 {
            (format!("V-{i}"), villas)
        } else {
            (format!("A-{i}"), flats)
        };
        let id = units::create(
            &c,
            &units::UnitInput {
                code,
                block: String::new(),
                category_id: cat,
                owner_id: Some(owner),
                active: true,
            },
        )
        .unwrap();
        if i == 1 {
            first = id;
        }
        if i % 3 != 0 {
            let amount = if cat == villas {
                300_000
            } else {
                60_000 + (i as i64 % 2) * 60_000
            };
            payments::create(
                &c,
                &payments::PaymentInput {
                    unit_id: id,
                    fiscal_year: 2026,
                    amount,
                    paid_on: format!("2026-{:02}-1{}", 1 + i % 11, i % 9),
                    method: "Virement".into(),
                    reference: None,
                    note: None,
                    payer_name: None,
                },
            )
            .unwrap();
        }
    }
    let p = payments::list_unit(&c, first).unwrap()[0].id;
    (t, c, first, p)
}

/// Two salaries, two bills and occasional expenses, from January to `last` 2026.
fn add_expenses(c: &Connection, last: u32) {
    // Name, kind, colour, months between two payments, first month, amounts (one per payment).
    type Line<'a> = (&'a str, Kind, &'a str, i64, u32, &'a [i64]);
    let lines: [Line; 6] = [
        ("Gardien", Kind::Salary, "#C2621A", 1, 1, &[600]),
        ("Femme de ménage", Kind::Salary, "#7B4FA0", 1, 1, &[350]),
        (
            "STEG",
            Kind::Bill,
            "#B7791F",
            2,
            2,
            &[210, 185, 160, 240, 175],
        ),
        ("SONEDE", Kind::Bill, "#0F6E7A", 3, 3, &[95, 120, 140]),
        ("Jardinage", Kind::Other, "#2F7D4F", 0, 3, &[180, 120, 150]),
        ("Divers", Kind::Other, "#475569", 0, 1, &[45, 85, 30, 60]),
    ];
    for (name, kind, color, every, start, amounts) in lines {
        expenses::create_types(
            c,
            &[TypeInput {
                name: name.into(),
                kind,
                color: color.into(),
                every,
                amount: (kind == Kind::Salary).then_some(amounts[0] * 1000),
                starts_on: format!("2026-{start:02}"),
                active: true,
            }],
        )
        .unwrap();
        let type_id = expenses::list_types(c).unwrap().last().unwrap().id;
        let step = if every > 0 { every as usize } else { 3 };
        for (i, month) in (start..=last).step_by(step).enumerate() {
            if kind != Kind::Salary && i >= amounts.len() {
                break;
            }
            expenses::create(
                c,
                &ExpenseInput {
                    type_id,
                    fiscal_year: 2026,
                    month,
                    amount: amounts[i % amounts.len()] * 1000,
                    paid_on: format!("2026-{month:02}-{:02}", 5 + type_id * 3),
                    method: ["Virement", "Espèces"][type_id as usize % 2].into(),
                    reference: None,
                    note: (name == "Divers").then(|| "Quincaillerie".into()),
                },
            )
            .unwrap();
        }
    }
}

/// Number of pages, from the page tree of the PDF.
fn pages(pdf: &[u8]) -> usize {
    String::from_utf8_lossy(pdf)
        .split("/Count ")
        .skip(1)
        .filter_map(|s| s.split(|c: char| !c.is_ascii_digit()).next()?.parse().ok())
        .max()
        .unwrap()
}

fn keep(name: &str, bytes: &[u8]) {
    if let Some(dir) = std::env::var_os("SYNDIC_PDF_OUT") {
        std::fs::write(std::path::Path::new(&dir).join(name), bytes).unwrap();
    }
}

#[test]
fn receipt_renders_and_voided_receipt_too() {
    let (_t, c, _, p) = residence();
    let pdf = receipt(&c, p).unwrap();
    assert!(pdf.starts_with(b"%PDF"));
    keep("receipt.pdf", &pdf);
    payments::void(&c, p, "Erreur").unwrap();
    let voided = receipt(&c, p).unwrap();
    assert!(voided.starts_with(b"%PDF"));
    keep("receipt-voided.pdf", &voided);
}

#[test]
fn receipt_with_logo_in_english() {
    let (_t, c, _, p) = residence();
    // 1×1 transparent PNG
    let png = base64::Engine::decode(
        &base64::engine::general_purpose::STANDARD,
        "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg==",
    )
    .unwrap();
    assets::set_logo(&c, "image/png", &png).unwrap();
    settings::set_many(&c, &[("language".to_string(), "en".to_string())].into()).unwrap();
    let pdf = receipt(&c, p).unwrap();
    assert!(pdf.starts_with(b"%PDF"));
}

#[test]
fn report_renders_with_and_without_payments() {
    let (_t, c, _, _) = residence();
    let pdf = report(&c, 2026, "2026-12-17").unwrap();
    assert!(pdf.starts_with(b"%PDF"));
    keep("report.pdf", &pdf);
    let empty = report(&c, 2025, "2026-12-17").unwrap();
    assert!(empty.starts_with(b"%PDF"));
}

#[test]
fn expense_report_and_summary_render_with_and_without_expenses() {
    let (_t, c, _, _) = residence();
    for (year, name) in [(2025, "empty"), (2026, "full")] {
        if year == 2026 {
            add_expenses(&c, 11);
        }
        let expenses = expense_report(&c, year, "2026-12-17").unwrap();
        keep(&format!("expenses-{name}.pdf"), &expenses);
        let summary = summary(&c, year, "2026-12-17").unwrap();
        keep(&format!("summary-{name}.pdf"), &summary);
        assert_eq!((pages(&expenses), pages(&summary)), (1, 1));
    }
}

#[test]
fn the_summary_holds_on_one_page_whatever_the_number_of_lines() {
    let (_t, c, _, _) = residence();
    add_expenses(&c, 12);
    let flat = units::list(&c).unwrap()[0].owner_id;
    for i in 0..12 {
        let category = categories::create(&c, &format!("Catégorie {i}"), "#475569").unwrap();
        let input = units::UnitInput {
            code: format!("X-{i}"),
            block: String::new(),
            category_id: category,
            owner_id: flat,
            active: true,
        };
        units::create(&c, &input).unwrap();
        let name = format!("Dépense {i}");
        let input = TypeInput {
            name,
            kind: Kind::Other,
            color: "#475569".into(),
            every: 0,
            amount: None,
            starts_on: "2026-01".into(),
            active: true,
        };
        expenses::create_types(&c, &[input]).unwrap();
        let type_id = expenses::list_types(&c).unwrap().last().unwrap().id;
        let input = ExpenseInput {
            type_id,
            fiscal_year: 2026,
            month: 1,
            amount: 1_234_500,
            paid_on: "2026-01-02".into(),
            method: "Virement".into(),
            reference: None,
            note: None,
        };
        expenses::create(&c, &input).unwrap();
    }
    let pdf = summary(&c, 2026, "2026-12-17").unwrap();
    keep("summary-long.pdf", &pdf);
    assert_eq!(pages(&pdf), 1);
}

#[test]
fn unknown_payment_is_an_error() {
    let (_t, c, _, _) = residence();
    assert!(receipt(&c, 9999).is_err());
}

/// Builds a demo residence with invented names (README screenshots):
/// `cargo test demo_residence -- --ignored`. Writes `syndic.db` and sample PDFs in `local/test`, the
/// folder every test version opens, or in SYNDIC_DEMO_DIR. Run again to start over.
#[test]
#[ignore]
fn demo_residence() {
    let dir = std::env::var_os("SYNDIC_DEMO_DIR")
        .map_or_else(|| crate::TEST_DATA.into(), std::path::PathBuf::from);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("syndic.db");
    for file in ["syndic.db", "syndic.db-wal", "syndic.db-shm"] {
        let _ = std::fs::remove_file(dir.join(file));
    }
    let documents = dir.join("documents");
    std::fs::create_dir_all(&documents).unwrap();
    let c = open(&path).unwrap();
    let values: BTreeMap<String, String> = [
        ("community_name", "Résidence Les Oliviers"),
        ("address", "12 rue des Jasmins"),
        ("city", "Sfax"),
        ("phone", "74 000 000"),
        ("rib", "00 000 0000000000000 00"),
        ("receipt_prefix", "RO"),
        ("accent_color", "#E8772E"),
        ("language", "fr"),
        ("setup_done", "1"),
        ("documents_dir", documents.to_str().unwrap()),
    ]
    .iter()
    .map(|(k, v)| (k.to_string(), v.to_string()))
    .collect();
    settings::set_many(&c, &values).unwrap();
    for y in [2025, 2026] {
        years::ensure(&c, y).unwrap();
    }
    bank::set(&c, "2025-12-31", 14_500_000, "2026-12-17").unwrap();
    add_expenses(&c, 11);
    let villas = categories::create(&c, "Villas", "#2F7D4F").unwrap();
    let flats = categories::create(&c, "Appartements", "#C2621A").unwrap();
    categories::set_group_by_block(&c, flats, true).unwrap();
    for y in [2025, 2026] {
        categories::set_fee(&c, y, villas, 300_000).unwrap();
        categories::set_fee(&c, y, flats, 120_000).unwrap();
    }
    let first = [
        "Amira", "Youssef", "Salma", "Karim", "Ines", "Mehdi", "Nour", "Sami", "Leila", "Hatem",
        "Rim", "Walid",
    ];
    let last = [
        "Ben Salah",
        "Trabelsi",
        "Gharbi",
        "Jaziri",
        "Mansour",
        "Chaabane",
        "Ferchichi",
        "Hamdi",
        "Kallel",
        "Ayari",
    ];
    let mut codes: Vec<(String, i64)> = (1..=6).map(|i| (format!("V-{i}"), villas)).collect();
    for b in ["A", "B", "C"] {
        for f in ["R", "1", "2"] {
            for n in 1..=2 {
                codes.push((format!("{b}-{f}-{n}"), flats));
            }
        }
    }
    for (i, (code, cat)) in codes.iter().enumerate() {
        let name = format!("{} {}", first[i % first.len()], last[(i * 7) % last.len()]);
        let owner = owners::find_or_create(&c, &name).unwrap();
        let id = units::create(
            &c,
            &units::UnitInput {
                code: code.clone(),
                block: String::new(),
                category_id: *cat,
                owner_id: Some(owner),
                active: true,
            },
        )
        .unwrap();
        let fee = if *cat == villas { 300_000 } else { 120_000 };
        let pay = |year: i32, amount: i64, month: usize| {
            payments::create(
                &c,
                &payments::PaymentInput {
                    unit_id: id,
                    fiscal_year: year,
                    amount,
                    paid_on: format!("{year}-{month:02}-{:02}", 3 + (i * 5) % 24),
                    method: ["Virement", "Espèces", "Chèque"][i % 3].into(),
                    reference: None,
                    note: None,
                    payer_name: None,
                },
            )
            .unwrap();
        };
        if i % 7 != 3 {
            pay(2025, fee, 1 + i % 11);
        }
        match i % 5 {
            0 | 1 => pay(2026, fee, 1 + (i * 3) % 11),
            2 => pay(2026, fee / 2, 2 + i % 9),
            3 => {
                pay(2026, fee / 2, 1 + i % 6);
                pay(2026, fee / 2, 7 + i % 5);
            }
            _ => {}
        }
    }
    let first_payment = payments::list_year(&c, 2026).unwrap().last().unwrap().id;
    std::fs::write(dir.join("recu.pdf"), receipt(&c, first_payment).unwrap()).unwrap();
    for (name, pdf) in [
        ("rapport", report(&c, 2026, "2026-12-17")),
        ("depenses", expense_report(&c, 2026, "2026-12-17")),
        ("bilan", summary(&c, 2026, "2026-12-17")),
    ] {
        std::fs::write(dir.join(format!("{name}.pdf")), pdf.unwrap()).unwrap();
    }
}
