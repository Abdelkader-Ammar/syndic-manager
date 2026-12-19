//! Amounts and dates as printed on documents. The UI has its own formatter (src/lib/format.ts)
//! with the same rules.

const UNIT: i64 = 1000;
/// No-break space: thousands never wrap away from their number.
const GROUP_FR: char = '\u{00A0}';

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    Fr,
    En,
}

impl Lang {
    pub fn from_setting(value: &str) -> Self {
        if value.starts_with("en") {
            Lang::En
        } else {
            Lang::Fr
        }
    }
    pub fn code(self) -> &'static str {
        match self {
            Lang::Fr => "fr",
            Lang::En => "en",
        }
    }
}

/// `1300500` millimes with 3 decimals → `1 300,500 DT` (fr) or `1,300.500 DT` (en).
/// `whole_short` drops the decimals of amounts without millimes (figures, charts).
pub fn format(millimes: i64, decimals: u32, label: &str, lang: Lang, whole_short: bool) -> String {
    let (group, point) = match lang {
        Lang::Fr => (GROUP_FR, ','),
        Lang::En => (',', '.'),
    };
    let abs = millimes.unsigned_abs() as i64;
    let digits = (abs / UNIT).to_string();
    let mut whole = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            whole.push(group);
        }
        whole.push(c);
    }
    let mut out = if millimes < 0 {
        format!("-{whole}")
    } else {
        whole
    };
    let decimals = if whole_short && abs % UNIT == 0 {
        0
    } else {
        decimals.min(3)
    };
    if decimals > 0 {
        let frac = format!("{:03}", abs % UNIT);
        out.push(point);
        out.push_str(&frac[..decimals as usize]);
    }
    if !label.is_empty() {
        out.push('\u{00A0}');
        out.push_str(label);
    }
    out
}

/// `2026-03-01` → `1 mars 2026` (fr) or `1 March 2026` (en). Anything else is returned unchanged.
pub fn date_long(iso: &str, lang: Lang) -> String {
    const FR: [&str; 12] = [
        "janvier",
        "février",
        "mars",
        "avril",
        "mai",
        "juin",
        "juillet",
        "août",
        "septembre",
        "octobre",
        "novembre",
        "décembre",
    ];
    const EN: [&str; 12] = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    let parts: Vec<&str> = iso.split('-').collect();
    let [y, m, d] = parts.as_slice() else {
        return iso.to_string();
    };
    let (Ok(m), Ok(d)) = (m.parse::<usize>(), d.parse::<u32>()) else {
        return iso.to_string();
    };
    if !(1..=12).contains(&m) || y.len() != 4 {
        return iso.to_string();
    }
    let month = if lang == Lang::En {
        EN[m - 1]
    } else {
        FR[m - 1]
    };
    let day = if lang == Lang::Fr && d == 1 {
        "1er".to_string()
    } else {
        d.to_string()
    };
    format!("{day} {month} {y}")
}

/// `2026-03-01` → `01/03/2026`. Anything else is returned unchanged.
pub fn date(iso: &str) -> String {
    let parts: Vec<&str> = iso.split('-').collect();
    match parts.as_slice() {
        [y, m, d] if y.len() == 4 && m.len() == 2 && d.len() == 2 => format!("{d}/{m}/{y}"),
        _ => iso.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn french_and_english_amounts() {
        assert_eq!(
            format(1_300_500, 3, "DT", Lang::Fr, false),
            "1\u{a0}300,500\u{a0}DT"
        );
        assert_eq!(
            format(1_300_500, 3, "DT", Lang::En, false),
            "1,300.500\u{a0}DT"
        );
        assert_eq!(format(100_000, 3, "DT", Lang::Fr, false), "100,000\u{a0}DT");
        assert_eq!(format(100_000, 3, "DT", Lang::Fr, true), "100\u{a0}DT");
        assert_eq!(format(100_500, 3, "", Lang::Fr, true), "100,500");
        assert_eq!(format(-2_000, 2, "DT", Lang::En, false), "-2.00\u{a0}DT");
        assert_eq!(
            format(1_234_567_000, 0, "", Lang::Fr, false),
            "1\u{a0}234\u{a0}567"
        );
    }

    #[test]
    fn long_dates() {
        assert_eq!(date_long("2026-12-17", Lang::Fr), "17 décembre 2026");
        assert_eq!(date_long("2026-03-01", Lang::Fr), "1er mars 2026");
        assert_eq!(date_long("2026-03-01", Lang::En), "1 March 2026");
        assert_eq!(date_long("bad", Lang::Fr), "bad");
    }

    #[test]
    fn day_first_dates() {
        assert_eq!(date("2026-03-01"), "01/03/2026");
        assert_eq!(date("bad"), "bad");
    }
}
