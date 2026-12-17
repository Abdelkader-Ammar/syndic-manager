//! Rendering smoke tests. Set `SYNDIC_PDF_OUT` to a folder to keep the PDFs for a visual check.
use super::*;
use crate::db::{categories, open, owners, units, years};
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
fn unknown_payment_is_an_error() {
    let (_t, c, _, _) = residence();
    assert!(receipt(&c, 9999).is_err());
}

/// Renders the report from a copy of a real database: `SYNDIC_REAL_DB=… SYNDIC_PDF_OUT=… cargo test real_report -- --ignored`.
#[test]
#[ignore]
fn real_report() {
    let src = std::env::var_os("SYNDIC_REAL_DB").expect("SYNDIC_REAL_DB");
    let t = tempfile::tempdir().unwrap();
    let copy = t.path().join("copy.db");
    // Read-only snapshot (includes what is still in the WAL); the original is never written.
    let live =
        Connection::open_with_flags(&src, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
    live.execute("VACUUM INTO ?1", [copy.to_str().unwrap()])
        .unwrap();
    let c = Connection::open(&copy).unwrap();
    let pdf = report(&c, 2026, "2026-12-17").unwrap();
    keep("real-report.pdf", &pdf);
}

/// Builds a demo residence with invented names (README screenshots):
/// `SYNDIC_DEMO_DIR=… cargo test demo_residence -- --ignored`. Writes `syndic.db` and sample PDFs.
#[test]
#[ignore]
fn demo_residence() {
    let dir =
        std::path::PathBuf::from(std::env::var_os("SYNDIC_DEMO_DIR").expect("SYNDIC_DEMO_DIR"));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("syndic.db");
    let _ = std::fs::remove_file(&path);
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
    ]
    .iter()
    .map(|(k, v)| (k.to_string(), v.to_string()))
    .collect();
    settings::set_many(&c, &values).unwrap();
    for y in [2025, 2026] {
        years::ensure(&c, y).unwrap();
    }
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
    std::fs::write(
        dir.join("rapport.pdf"),
        report(&c, 2026, "2026-12-17").unwrap(),
    )
    .unwrap();
}
