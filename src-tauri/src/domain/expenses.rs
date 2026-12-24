//! Rules for expenses that come back: when one is expected, and when a bill is unusually high.

/// A month as one number, so periods can cross a year end.
pub fn month_index(year: i32, month: u32) -> i64 {
    i64::from(year) * 12 + i64::from(month) - 1
}

/// Months covered by the payment expected in `month`, last one excluded. `None` when nothing is
/// expected that month: before the start, between two payments, or for an occasional expense.
pub fn expected(start: i64, every: i64, month: i64) -> Option<std::ops::Range<i64>> {
    (every > 0 && month >= start && (month - start) % every == 0).then(|| month..month + every)
}

/// Bills taken into account to know what is usual.
const COMPARED: usize = 5;
/// From this percentage of the usual amount on, a bill is worth checking (leak, reading mistake).
const HIGH_PERCENT: i64 = 120;

/// Whether a bill is unusually high next to the latest `earlier` ones (oldest first). Two are
/// needed to tell.
pub fn is_high(amount: i64, earlier: &[i64]) -> bool {
    let recent = &earlier[earlier.len().saturating_sub(COMPARED)..];
    let total: i64 = recent.iter().sum();
    recent.len() >= 2 && amount * recent.len() as i64 * 100 >= total * HIGH_PERCENT
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_monthly_expense_is_expected_every_month_from_its_start() {
        let start = month_index(2026, 3);
        assert_eq!(expected(start, 1, month_index(2026, 2)), None);
        for m in 3..=12 {
            let i = month_index(2026, m);
            assert_eq!(expected(start, 1, i), Some(i..i + 1));
        }
    }

    #[test]
    fn a_quarterly_expense_crosses_the_year_end() {
        let start = month_index(2026, 11);
        let next = month_index(2027, 2);
        assert_eq!(expected(start, 3, month_index(2026, 12)), None);
        assert_eq!(expected(start, 3, month_index(2027, 1)), None);
        assert_eq!(expected(start, 3, next), Some(next..next + 3));
    }

    #[test]
    fn a_bill_every_four_months_comes_three_times_a_year() {
        let start = month_index(2026, 1);
        let due: Vec<u32> = (1..=12)
            .filter(|&m| expected(start, 4, month_index(2026, m)).is_some())
            .collect();
        assert_eq!(due, [1, 5, 9]);
    }

    #[test]
    fn an_occasional_expense_is_never_expected() {
        assert_eq!(
            expected(month_index(2026, 1), 0, month_index(2026, 1)),
            None
        );
    }

    #[test]
    fn a_bill_is_high_from_twenty_percent_over_the_usual() {
        assert!(!is_high(140_000, &[95_000]));
        assert!(is_high(140_000, &[95_000, 120_000]));
        assert!(!is_high(175_000, &[210_000, 185_000, 160_000, 240_000]));
        assert!(!is_high(119_000, &[100_000, 100_000]));
        assert!(is_high(120_000, &[100_000, 100_000]));
    }

    #[test]
    fn only_the_latest_bills_count() {
        let old = [900_000, 100_000, 100_000, 100_000, 100_000, 100_000];
        assert!(is_high(130_000, &old));
    }
}
