// SPDX-License-Identifier: MIT OR Apache-2.0
//! The day of a release, as its entry records it: `YYYY-MM-DD`, a day of the
//! calendar. It is given to the command, and nothing here reads a clock.

/// Returns whether `text` is a day written `YYYY-MM-DD`: four digits, two
/// and two, with a month from `01` to `12` and a day that the month has in
/// that year.
#[must_use]
pub fn is_day(text: &str) -> bool {
    let parts: Vec<&str> = text.split('-').collect();
    let [year, month, day] = parts.as_slice() else {
        return false;
    };
    let digits = |part: &str, count: usize| {
        part.len() == count && part.bytes().all(|byte| byte.is_ascii_digit())
    };
    if !(digits(year, 4) && digits(month, 2) && digits(day, 2)) {
        return false;
    }
    let (Ok(year), Ok(month), Ok(day)) = (
        year.parse::<u32>(),
        month.parse::<u32>(),
        day.parse::<u32>(),
    ) else {
        return false;
    };
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return false,
    };
    (1..=days).contains(&day)
}

#[cfg(test)]
mod tests {
    use super::is_day;

    /// A day is four digits, two and two, that name a day of the calendar.
    ///
    /// Scenario: five texts that are days are read: the first and the last day of a year, the last of a month of 30 days, and 29 February of two leap years, one of them a century.
    ///
    /// Expected behavior:
    /// - each of `2026-01-01`, `2026-12-31`, `2026-11-30`, `2028-02-29` and `2000-02-29` is a day.
    #[test]
    fn a_day_is_four_digits_two_and_two_that_name_a_day_of_the_calendar() {
        for text in [
            "2026-01-01",
            "2026-12-31",
            "2026-11-30",
            "2028-02-29",
            "2000-02-29",
        ] {
            assert!(is_day(text), "{text}");
        }
    }

    /// A text of another form, or that names no day of the calendar, is no day.
    ///
    /// Scenario: thirteen texts are read: a month and a day of one digit, a year of two, a day with a time, no hyphen, an empty text, a letter, the months 00 and 13, the days 00 and 31 of a month of 30, and 29 February of a year that is not leap and of a century that is not.
    ///
    /// Expected behavior:
    /// - none of `2026-1-01`, `2026-01-1`, `26-01-01`, `2026-01-01T00:00`, `20260101`, the empty text, `2026-0a-01`, `2026-00-10`, `2026-13-10`, `2026-11-00`, `2026-11-31`, `2026-02-29` and `1900-02-29` is a day.
    #[test]
    fn a_text_of_another_form_or_that_names_no_day_is_no_day() {
        for text in [
            "2026-1-01",
            "2026-01-1",
            "26-01-01",
            "2026-01-01T00:00",
            "20260101",
            "",
            "2026-0a-01",
            "2026-00-10",
            "2026-13-10",
            "2026-11-00",
            "2026-11-31",
            "2026-02-29",
            "1900-02-29",
        ] {
            assert!(!is_day(text), "{text}");
        }
    }
}
