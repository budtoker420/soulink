//! The daily dungeon (spec 4.7): a run whose seed comes from the date, so
//! that everybody who plays that day gets the same dungeon, with nothing
//! sent or fetched. A day is counted from the Unix epoch, in UTC.

use crate::{rng::Rng, save};

/// Names the stream the days' seeds come from. Never to change, nor what
/// [`seed`] makes of it: two versions of the game must agree on a day.
const DAILY_SALT: u64 = 0xDA11_D0C5;

/// The day it is now.
pub fn today() -> u32 {
    (save::now() / (24 * 3600)) as u32
}

/// The seed of the run of `day`.
pub fn seed(day: u32) -> u64 {
    Rng::for_floor(u64::from(day), 0, DAILY_SALT).next_u64()
}

/// The date of `day`: "1 January 2027".
pub fn date(day: u32) -> String {
    const MONTHS: [&str; 12] = [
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
    // Counted from 1 March of the year 0, so that a leap day ends its year,
    // in the 400 years after which the calendar comes round again.
    let days = u64::from(day) + 719_468;
    let (era, of_era) = (days / 146_097, days % 146_097);
    let year = (of_era - of_era / 1_460 + of_era / 36_524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * year + year / 4 - year / 100);
    let month = (5 * of_year + 2) / 153;
    let of_month = of_year - (153 * month + 2) / 5 + 1;
    // January and February are the last two of the year before.
    let year = era * 400 + year + u64::from(month >= 10);
    let month = MONTHS[(month as usize + 2) % 12];
    format!("{of_month} {month} {year}")
}

/// What the screens before a run say of the one of `day`.
pub fn line(day: u32) -> String {
    format!("Daily dungeon, {}", date(day))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_days_seed_never_changes() {
        // 1, 2 and 3 January 2027.
        assert_eq!(
            [20_819, 20_820, 20_821].map(seed),
            [
                7_010_570_720_208_793_135,
                453_131_749_042_245_779,
                15_392_407_688_359_533_750,
            ]
        );
    }

    #[test]
    fn a_day_has_its_date() {
        for (day, said) in [
            (0, "1 January 1970"),
            (58, "28 February 1970"),
            (59, "1 March 1970"),
            (364, "31 December 1970"),
            (789, "29 February 1972"),
            (11_016, "29 February 2000"),
            (11_017, "1 March 2000"),
            (20_819, "1 January 2027"),
            (21_242, "28 February 2028"),
            (21_243, "29 February 2028"),
            (21_244, "1 March 2028"),
            (21_548, "30 December 2028"),
            (21_549, "31 December 2028"),
            (21_550, "1 January 2029"),
            // No leap year.
            (47_540, "28 February 2100"),
            (47_541, "1 March 2100"),
        ] {
            assert_eq!(date(day), said, "{day}");
        }
        // The last there can be, out of a file nobody should have written.
        assert!(date(u32::MAX).len() < 24);
    }
}
