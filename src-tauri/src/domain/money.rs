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

/// Whole number in French words (traditional spelling): `21` → "vingt et un", `80` → "quatre-vingts",
/// `200` → "deux cents", `1 300` → "mille trois cents".
pub fn words_fr(n: u64) -> String {
    const UNITS: [&str; 17] = [
        "zéro", "un", "deux", "trois", "quatre", "cinq", "six", "sept", "huit", "neuf", "dix",
        "onze", "douze", "treize", "quatorze", "quinze", "seize",
    ];
    const TENS: [&str; 7] = [
        "",
        "dix",
        "vingt",
        "trente",
        "quarante",
        "cinquante",
        "soixante",
    ];
    fn below_100(n: u64) -> String {
        match n {
            0..=16 => UNITS[n as usize].to_string(),
            17..=19 => format!("dix-{}", UNITS[(n - 10) as usize]),
            20..=69 => {
                let (t, u) = (n / 10, n % 10);
                match u {
                    0 => TENS[t as usize].to_string(),
                    1 => format!("{} et un", TENS[t as usize]),
                    _ => format!("{}-{}", TENS[t as usize], UNITS[u as usize]),
                }
            }
            70..=79 => {
                if n == 71 {
                    "soixante et onze".into()
                } else {
                    format!("soixante-{}", below_100(n - 60))
                }
            }
            80 => "quatre-vingts".into(),
            _ => format!("quatre-vingt-{}", below_100(n - 80)),
        }
    }
    fn below_1000(n: u64) -> String {
        let (h, rest) = (n / 100, n % 100);
        let hundreds = match (h, rest) {
            (0, _) => String::new(),
            (1, _) => "cent".into(),
            (_, 0) => format!("{} cents", UNITS[h as usize]),
            _ => format!("{} cent", UNITS[h as usize]),
        };
        match (hundreds.is_empty(), rest) {
            (true, _) => below_100(rest),
            (false, 0) => hundreds,
            (false, _) => format!("{hundreds} {}", below_100(rest)),
        }
    }
    if n == 0 {
        return "zéro".into();
    }
    let mut parts = vec![];
    let (millions, thousands, rest) = (n / 1_000_000, (n / 1000) % 1000, n % 1000);
    if millions > 0 {
        let m = below_1000(millions);
        parts.push(if millions == 1 {
            "un million".into()
        } else {
            format!("{m} millions")
        });
    }
    if thousands > 0 {
        // "mille" never takes an s, and "cents"/"quatre-vingts" lose theirs before it.
        let t = below_1000(thousands)
            .replace("cents", "cent")
            .replace("vingts", "vingt");
        parts.push(if thousands == 1 {
            "mille".into()
        } else {
            format!("{t} mille")
        });
    }
    if rest > 0 {
        parts.push(below_1000(rest));
    }
    parts.join(" ")
}

/// Whole number in English words: `1300` → "one thousand three hundred".
pub fn words_en(n: u64) -> String {
    const SMALL: [&str; 20] = [
        "zero",
        "one",
        "two",
        "three",
        "four",
        "five",
        "six",
        "seven",
        "eight",
        "nine",
        "ten",
        "eleven",
        "twelve",
        "thirteen",
        "fourteen",
        "fifteen",
        "sixteen",
        "seventeen",
        "eighteen",
        "nineteen",
    ];
    const TENS: [&str; 10] = [
        "", "", "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety",
    ];
    fn below_1000(n: u64) -> String {
        let (h, rest) = (n / 100, n % 100);
        let mut out = String::new();
        if h > 0 {
            out = format!("{} hundred", SMALL[h as usize]);
        }
        if rest > 0 {
            if !out.is_empty() {
                out.push(' ');
            }
            if rest < 20 {
                out.push_str(SMALL[rest as usize]);
            } else {
                out.push_str(TENS[(rest / 10) as usize]);
                if rest % 10 > 0 {
                    out.push('-');
                    out.push_str(SMALL[(rest % 10) as usize]);
                }
            }
        }
        out
    }
    if n == 0 {
        return "zero".into();
    }
    let mut parts = vec![];
    for (div, name) in [(1_000_000, "million"), (1000, "thousand")] {
        let chunk = (n / div) % 1000;
        if chunk > 0 {
            parts.push(format!("{} {name}", below_1000(chunk)));
        }
    }
    if !n.is_multiple_of(1000) {
        parts.push(below_1000(n % 1000));
    }
    parts.join(" ")
}

/// An amount spelled out for receipts, when the currency is dinars (DT/TND) or euros:
/// `300 500` millimes → "trois cents dinars et cinq cents millimes". `None` for other currencies.
pub fn amount_in_words(millimes: i64, label: &str, lang: Lang) -> Option<String> {
    let label = label.trim().to_uppercase();
    let (major, minor, per) = match label.as_str() {
        "DT" | "TND" => (
            (millimes / 1000) as u64,
            (millimes % 1000) as u64,
            ("dinar", "millime"),
        ),
        "€" | "EUR" => (
            (millimes / 1000) as u64,
            ((millimes % 1000) / 10) as u64,
            ("euro", "centime"),
        ),
        _ => return None,
    };
    if millimes < 0 {
        return None;
    }
    let words = |n: u64| {
        if lang == Lang::En {
            words_en(n)
        } else {
            words_fr(n)
        }
    };
    let unit = |n: u64, name: &str| {
        let plural = if n > 1 { "s" } else { "" };
        // French: "un million de dinars", "deux millions d'euros".
        let de = if lang == Lang::Fr && n >= 1_000_000 && n.is_multiple_of(1_000_000) {
            if name.starts_with('e') { "d'" } else { "de " }
        } else {
            ""
        };
        format!("{} {de}{name}{plural}", words(n))
    };
    let mut out = unit(major, per.0);
    if minor > 0 {
        let and = if lang == Lang::En { "and" } else { "et" };
        out = format!("{out} {and} {}", unit(minor, per.1));
    }
    Some(out)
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
    fn french_words() {
        let cases = [
            (1, "un"),
            (16, "seize"),
            (17, "dix-sept"),
            (21, "vingt et un"),
            (22, "vingt-deux"),
            (70, "soixante-dix"),
            (71, "soixante et onze"),
            (77, "soixante-dix-sept"),
            (80, "quatre-vingts"),
            (81, "quatre-vingt-un"),
            (91, "quatre-vingt-onze"),
            (100, "cent"),
            (101, "cent un"),
            (200, "deux cents"),
            (250, "deux cent cinquante"),
            (1000, "mille"),
            (1300, "mille trois cents"),
            (2080, "deux mille quatre-vingts"),
            (200_000, "deux cent mille"),
            (80_000, "quatre-vingt mille"),
            (1_000_000, "un million"),
            (2_500_000, "deux millions cinq cent mille"),
        ];
        for (n, w) in cases {
            assert_eq!(words_fr(n), w, "{n}");
        }
    }

    #[test]
    fn english_words() {
        assert_eq!(words_en(300), "three hundred");
        assert_eq!(words_en(1_342), "one thousand three hundred forty-two");
    }

    #[test]
    fn amounts_in_words() {
        assert_eq!(
            amount_in_words(300_000, "DT", Lang::Fr).unwrap(),
            "trois cents dinars"
        );
        assert_eq!(amount_in_words(1_000, "DT", Lang::Fr).unwrap(), "un dinar");
        assert_eq!(
            amount_in_words(120_500, "TND", Lang::Fr).unwrap(),
            "cent vingt dinars et cinq cents millimes"
        );
        assert_eq!(
            amount_in_words(60_000, "DT", Lang::En).unwrap(),
            "sixty dinars"
        );
        assert!(amount_in_words(60_000, "$", Lang::En).is_none());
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
