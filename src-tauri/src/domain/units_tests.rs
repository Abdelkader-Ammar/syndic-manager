use super::*;

#[test]
fn block_examples() {
    assert_eq!(derive_block("A-R-1"), "A");
    assert_eq!(derive_block("J1/3"), "J1");
    assert_eq!(derive_block("I-2"), "I");
    assert_eq!(derive_block("C-1"), "C");
    assert_eq!(derive_block("V12"), "V12");
    assert_eq!(derive_block("  B-2-2 "), "B");
}

#[test]
fn normalize_merges_variants() {
    assert_eq!(
        normalize_name("KARIM  Trabelsi "),
        normalize_name("karim trabelsi")
    );
    assert_eq!(normalize_name("Hélène Béji"), "helene beji");
    assert_eq!(normalize_name("  "), "");
}

#[test]
fn paste_tabs_with_header_crlf_blank_lines() {
    let text = "Logement\tPropriétaire\tCatégorie\r\nA-R-1\tMariem B.\tCollectif\r\nJ1/3\tImed H.\tVillas\r\n\r\n\r\n";
    let r = parse_paste(text);
    assert!(r.errors.is_empty(), "{:?}", r.errors);
    assert_eq!(r.rows.len(), 2);
    assert_eq!(
        r.rows[0],
        PasteRow {
            line: 2,
            code: "A-R-1".into(),
            owner: "Mariem B.".into(),
            category: "Collectif".into()
        }
    );
    assert_eq!(r.rows[1].line, 3);
}

#[test]
fn paste_semicolons() {
    let r = parse_paste("V-1 ; Karim Haddad ; Villas\nV-2;;Villas");
    assert_eq!(r.rows.len(), 2);
    assert_eq!(r.rows[0].owner, "Karim Haddad");
    assert_eq!(r.rows[1].owner, "");
    assert_eq!(r.rows[1].category, "Villas");
}

#[test]
fn paste_reports_missing_code_with_line() {
    let r = parse_paste("V-1\tA\tVillas\n\tB\tVillas\nV-3\tC\tVillas");
    assert_eq!(r.rows.len(), 2);
    assert_eq!(r.errors.len(), 1);
    assert_eq!(r.errors[0].line, 2);
}

#[test]
fn paste_code_only_row() {
    let r = parse_paste("V-9");
    assert_eq!(
        r.rows,
        vec![PasteRow {
            line: 1,
            code: "V-9".into(),
            owner: String::new(),
            category: String::new()
        }]
    );
}

#[test]
fn paste_reports_duplicate_code_in_same_paste() {
    let r = parse_paste("V-1\tA\nV-1\tB");
    assert_eq!(r.rows.len(), 1);
    assert_eq!(r.errors.len(), 1);
    assert_eq!(r.errors[0].line, 2);
}
