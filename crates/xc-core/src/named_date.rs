//! Named dates for setting and filtering `due` and `wait` fields.

use jiff::ToSpan;
use jiff::civil::{Date, Weekday};

/// A named date usable as `+NAME` (uppercase) or `due:<name>` / `wait:<name>` (lowercase).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NamedDate {
    Today,
    Eod,
    Tomorrow,
    Mon,
    Tue,
    Wed,
    Thu,
    Fri,
    Sat,
    Sun,
    Eow,
    Sonw,
    Eom,
    Sonm,
    Eoq,
    Eoy,
    Later,
    Someday,
    Overdue,
    Week,
}

impl NamedDate {
    /// All named dates in canonical order.
    pub const ALL: [Self; 20] = [
        Self::Today,
        Self::Eod,
        Self::Tomorrow,
        Self::Mon,
        Self::Tue,
        Self::Wed,
        Self::Thu,
        Self::Fri,
        Self::Sat,
        Self::Sun,
        Self::Eow,
        Self::Sonw,
        Self::Eom,
        Self::Sonm,
        Self::Eoq,
        Self::Eoy,
        Self::Later,
        Self::Someday,
        Self::Overdue,
        Self::Week,
    ];

    /// Parses an uppercase named date (e.g. `"EOM"`).
    #[must_use]
    pub fn parse_upper(s: &str) -> Option<Self> {
        match s {
            "TODAY" => Some(Self::Today),
            "EOD" => Some(Self::Eod),
            "TOMORROW" => Some(Self::Tomorrow),
            "MON" => Some(Self::Mon),
            "TUE" => Some(Self::Tue),
            "WED" => Some(Self::Wed),
            "THU" => Some(Self::Thu),
            "FRI" => Some(Self::Fri),
            "SAT" => Some(Self::Sat),
            "SUN" => Some(Self::Sun),
            "EOW" => Some(Self::Eow),
            "SONW" => Some(Self::Sonw),
            "EOM" => Some(Self::Eom),
            "SONM" => Some(Self::Sonm),
            "EOQ" => Some(Self::Eoq),
            "EOY" => Some(Self::Eoy),
            "LATER" => Some(Self::Later),
            "SOMEDAY" => Some(Self::Someday),
            "OVERDUE" => Some(Self::Overdue),
            "WEEK" => Some(Self::Week),
            _ => None,
        }
    }

    /// Parses a lowercase named date (e.g. `"eom"`).
    #[must_use]
    pub fn parse_lower(s: &str) -> Option<Self> {
        match s {
            "today" => Some(Self::Today),
            "eod" => Some(Self::Eod),
            "tomorrow" => Some(Self::Tomorrow),
            "mon" => Some(Self::Mon),
            "tue" => Some(Self::Tue),
            "wed" => Some(Self::Wed),
            "thu" => Some(Self::Thu),
            "fri" => Some(Self::Fri),
            "sat" => Some(Self::Sat),
            "sun" => Some(Self::Sun),
            "eow" => Some(Self::Eow),
            "sonw" => Some(Self::Sonw),
            "eom" => Some(Self::Eom),
            "sonm" => Some(Self::Sonm),
            "eoq" => Some(Self::Eoq),
            "eoy" => Some(Self::Eoy),
            "later" => Some(Self::Later),
            "someday" => Some(Self::Someday),
            "overdue" => Some(Self::Overdue),
            "week" => Some(Self::Week),
            _ => None,
        }
    }

    /// Returns the canonical uppercase name of this date.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Today => "TODAY",
            Self::Eod => "EOD",
            Self::Tomorrow => "TOMORROW",
            Self::Mon => "MON",
            Self::Tue => "TUE",
            Self::Wed => "WED",
            Self::Thu => "THU",
            Self::Fri => "FRI",
            Self::Sat => "SAT",
            Self::Sun => "SUN",
            Self::Eow => "EOW",
            Self::Sonw => "SONW",
            Self::Eom => "EOM",
            Self::Sonm => "SONM",
            Self::Eoq => "EOQ",
            Self::Eoy => "EOY",
            Self::Later => "LATER",
            Self::Someday => "SOMEDAY",
            Self::Overdue => "OVERDUE",
            Self::Week => "WEEK",
        }
    }

    /// Resolves this named date to a concrete civil date relative to `today`.
    ///
    /// Returns `None` for filter-only dates (`Overdue` and `Week`).
    #[must_use]
    pub fn resolve(self, today: Date) -> Option<Date> {
        match self {
            Self::Today | Self::Eod => Some(today),
            Self::Tomorrow => today.tomorrow().ok(),
            Self::Mon => next_weekday(today, Weekday::Monday),
            Self::Tue => next_weekday(today, Weekday::Tuesday),
            Self::Wed => next_weekday(today, Weekday::Wednesday),
            Self::Thu => next_weekday(today, Weekday::Thursday),
            Self::Fri => next_weekday(today, Weekday::Friday),
            Self::Sat => next_weekday(today, Weekday::Saturday),
            Self::Sun => next_weekday(today, Weekday::Sunday),
            Self::Eow => {
                let offset = 6 - today.weekday().to_monday_zero_offset();
                today.checked_add(i64::from(offset).days()).ok()
            }
            Self::Sonw => {
                let offset = 7 - today.weekday().to_monday_zero_offset();
                today.checked_add(i64::from(offset).days()).ok()
            }
            Self::Eom => Some(today.last_of_month()),
            Self::Sonm => today.last_of_month().tomorrow().ok(),
            Self::Eoq => {
                let quarter_end_month = ((today.month() - 1) / 3 + 1) * 3;
                Date::new(today.year(), quarter_end_month, 1)
                    .ok()
                    .map(Date::last_of_month)
            }
            Self::Eoy => Date::new(today.year(), 12, 31).ok(),
            Self::Later | Self::Someday => Date::new(9999, 12, 30).ok(),
            Self::Overdue | Self::Week => None,
        }
    }

    /// Reports whether `due` falls within this named date's filter window relative to `today`.
    #[must_use]
    pub fn matches(self, due: Date, today: Date) -> bool {
        match self {
            Self::Overdue => due < today,
            Self::Week => {
                let days = (due - today).get_days();
                (0..=6).contains(&days)
            }
            Self::Eow | Self::Eom | Self::Eoq | Self::Eoy => {
                self.resolve(today).is_some_and(|end| due >= today && due <= end)
            }
            Self::Today
            | Self::Eod
            | Self::Tomorrow
            | Self::Mon
            | Self::Tue
            | Self::Wed
            | Self::Thu
            | Self::Fri
            | Self::Sat
            | Self::Sun
            | Self::Sonw
            | Self::Sonm
            | Self::Later
            | Self::Someday => self.resolve(today) == Some(due),
        }
    }
}

fn next_weekday(today: Date, target: Weekday) -> Option<Date> {
    let diff = (target.to_monday_zero_offset() - today.weekday().to_monday_zero_offset()).rem_euclid(7);
    let days = if diff == 0 { 7 } else { diff };
    today.checked_add(i64::from(days).days()).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::date;

    #[test]
    fn resolves_every_name_from_saturday() {
        let today = date(2026, 11, 28);
        assert_eq!(NamedDate::Today.resolve(today), Some(date(2026, 11, 28)));
        assert_eq!(NamedDate::Eod.resolve(today), Some(date(2026, 11, 28)));
        assert_eq!(NamedDate::Tomorrow.resolve(today), Some(date(2026, 11, 29)));
        assert_eq!(NamedDate::Mon.resolve(today), Some(date(2026, 11, 30)));
        assert_eq!(NamedDate::Tue.resolve(today), Some(date(2026, 12, 1)));
        assert_eq!(NamedDate::Wed.resolve(today), Some(date(2026, 12, 2)));
        assert_eq!(NamedDate::Thu.resolve(today), Some(date(2026, 12, 3)));
        assert_eq!(NamedDate::Fri.resolve(today), Some(date(2026, 12, 4)));
        assert_eq!(NamedDate::Sat.resolve(today), Some(date(2026, 12, 5)));
        assert_eq!(NamedDate::Sun.resolve(today), Some(date(2026, 11, 29)));
        assert_eq!(NamedDate::Eow.resolve(today), Some(date(2026, 11, 29)));
        assert_eq!(NamedDate::Sonw.resolve(today), Some(date(2026, 11, 30)));
        assert_eq!(NamedDate::Eom.resolve(today), Some(date(2026, 11, 30)));
        assert_eq!(NamedDate::Sonm.resolve(today), Some(date(2026, 12, 1)));
        assert_eq!(NamedDate::Eoq.resolve(today), Some(date(2026, 12, 31)));
        assert_eq!(NamedDate::Eoy.resolve(today), Some(date(2026, 12, 31)));
        assert_eq!(NamedDate::Later.resolve(today), Some(date(9999, 12, 30)));
        assert_eq!(NamedDate::Someday.resolve(today), Some(date(9999, 12, 30)));
        assert_eq!(NamedDate::Overdue.resolve(today), None);
        assert_eq!(NamedDate::Week.resolve(today), None);
    }

    #[test]
    fn week_edges() {
        let sunday = date(2026, 11, 29);
        assert_eq!(NamedDate::Eow.resolve(sunday), Some(date(2026, 11, 29)));
        assert_eq!(NamedDate::Sonw.resolve(sunday), Some(date(2026, 11, 30)));

        let monday = date(2026, 11, 30);
        assert_eq!(NamedDate::Eow.resolve(monday), Some(date(2026, 12, 6)));
        assert_eq!(NamedDate::Sonw.resolve(monday), Some(date(2026, 12, 7)));
        assert_eq!(NamedDate::Mon.resolve(monday), Some(date(2026, 12, 7)));
    }

    #[test]
    fn quarter_edge() {
        let friday = date(2026, 5, 15);
        assert_eq!(NamedDate::Eoq.resolve(friday), Some(date(2026, 6, 30)));
    }

    #[test]
    fn windows() {
        let today = date(2026, 11, 28);

        assert!(NamedDate::Eom.matches(date(2026, 11, 28), today));
        assert!(NamedDate::Eom.matches(date(2026, 11, 30), today));
        assert!(!NamedDate::Eom.matches(date(2026, 11, 27), today));
        assert!(!NamedDate::Eom.matches(date(2026, 12, 1), today));

        assert!(NamedDate::Sat.matches(date(2026, 12, 5), today));
        assert!(!NamedDate::Sat.matches(date(2026, 11, 28), today));
        assert!(!NamedDate::Sat.matches(date(2026, 12, 4), today));

        assert!(NamedDate::Overdue.matches(date(2026, 11, 27), today));
        assert!(!NamedDate::Overdue.matches(date(2026, 11, 28), today));

        assert!(NamedDate::Week.matches(date(2026, 11, 28), today));
        assert!(NamedDate::Week.matches(date(2026, 12, 4), today));
        assert!(!NamedDate::Week.matches(date(2026, 11, 27), today));
        assert!(!NamedDate::Week.matches(date(2026, 12, 5), today));

        assert!(NamedDate::Today.matches(date(2026, 11, 28), today));
        assert!(!NamedDate::Today.matches(date(2026, 11, 29), today));
    }

    #[test]
    fn names_round_trip() {
        for n in NamedDate::ALL {
            assert_eq!(NamedDate::parse_upper(n.name()), Some(n));
            assert_eq!(NamedDate::parse_lower(&n.name().to_lowercase()), Some(n));
        }
        assert_eq!(NamedDate::parse_upper("eom"), None);
        assert_eq!(NamedDate::parse_lower("EOM"), None);
    }
}
