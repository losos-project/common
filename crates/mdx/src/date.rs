//! `<Date>` written out as words, so a page shows it with no script: in the
//! document's language (its front matter's `lang`), else the reader's,
//! else English. The `datetime` attribute keeps the ISO date beside it.

/// The languages dates and captions are written in; any other falls back
/// to English.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    En,
    Sk,
    De,
}

impl Lang {
    /// The language of a tag such as `de-AT`, else English.
    #[must_use]
    pub fn from_tag(tag: &str) -> Lang {
        let primary = tag
            .split(['-', '_'])
            .next()
            .unwrap_or("")
            .to_ascii_lowercase();
        match primary.as_str() {
            "sk" => Lang::Sk,
            "de" => Lang::De,
            _ => Lang::En,
        }
    }

    /// The month's name; Slovak dates take it in the genitive.
    fn month(self, month: usize) -> &'static str {
        let names = match self {
            Lang::En => [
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
            ],
            Lang::Sk => [
                "januára",
                "februára",
                "marca",
                "apríla",
                "mája",
                "júna",
                "júla",
                "augusta",
                "septembra",
                "októbra",
                "novembra",
                "decembra",
            ],
            Lang::De => [
                "Januar",
                "Februar",
                "März",
                "April",
                "Mai",
                "Juni",
                "Juli",
                "August",
                "September",
                "Oktober",
                "November",
                "Dezember",
            ],
        };
        names[month - 1]
    }

    fn days_in(year: u32, month: u32) -> u32 {
        match month {
            2 if (year.is_multiple_of(4) && !year.is_multiple_of(100))
                || year.is_multiple_of(400) =>
            {
                29
            }
            2 => 28,
            4 | 6 | 9 | 11 => 30,
            _ => 31,
        }
    }

    /// `value` (YYYY-MM-DD) in words; `long` spells the month out. A date
    /// that does not exist is written as it was given.
    #[must_use]
    pub fn format_date(self, value: &str, long: bool) -> String {
        let parts: Vec<&str> = value.split('-').collect();
        let [y, m, d] = parts[..] else {
            return value.to_string();
        };
        let (Ok(year), Ok(month), Ok(day)) =
            (y.parse::<u32>(), m.parse::<usize>(), d.parse::<u32>())
        else {
            return value.to_string();
        };
        let Ok(month_number) = u32::try_from(month) else {
            return value.to_string();
        };
        if y.len() != 4
            || !(1..=12).contains(&month)
            || day == 0
            || day > Self::days_in(year, month_number)
        {
            return value.to_string();
        }
        let name = self.month(month);
        match (self, long) {
            (Lang::Sk, false) => format!("{day}. {month}. {year}"),
            (Lang::De, false) => format!("{day:02}.{month:02}.{year}"),
            (Lang::En, false) => format!("{day} {} {year}", &name[..3]),
            (Lang::Sk | Lang::De, true) => format!("{day}. {name} {year}"),
            (Lang::En, true) => format!("{day} {name} {year}"),
        }
    }
}
