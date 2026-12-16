use super::*;

#[test]
fn statuses() {
    assert_eq!(status(0, 0), Status::Exempt);
    assert_eq!(status(100_000, 0), Status::Unpaid);
    assert_eq!(status(100_000, 40_000), Status::Partial);
    assert_eq!(status(100_000, 100_000), Status::Paid);
    assert_eq!(status(100_000, 120_000), Status::Paid);
}

#[test]
fn payment_without_fee_counts_as_paid() {
    assert_eq!(status(0, 50_000), Status::Paid);
}

#[test]
fn receipt_numbers() {
    assert_eq!(receipt_number("VJ", 2026, 7), "VJ-2026-0007");
    assert_eq!(receipt_number("VJ", 2025, 12345), "VJ-2025-12345");
    assert_eq!(receipt_number("  ", 2026, 1), "REC-2026-0001");
}
