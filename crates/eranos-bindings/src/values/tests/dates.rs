//! Dates, times, and languages. One read or written another way than the
//! library's, or a check that disagreed with the library, would show an entry
//! on another day, or refuse one the library takes.

use std::assert_matches;

use super::*;
use crate::{CalendarFailure, LanguageFailure};

/// Dates, times, and language tags would be read or written another way
/// than the library's, or one the library refuses would come back as a
/// value.
#[test]
fn dates_times_and_languages_parse_and_format_as_the_library_does() {
    let date = CalendarDate {
        year: 2026,
        month: 9,
        day: 23,
    };

    assert_eq!(calendar_date_parse("2026-09-23"), Ok(date));
    assert_eq!(calendar_date_format(date), "2026-09-23");
    assert_matches!(
        calendar_date_parse("2026-02-30"),
        Err(EranosError::Calendar {
            failure: CalendarFailure::InvalidDate,
            ..
        })
    );

    let time = TimeOfDay {
        hour: 18,
        minute: 30,
    };

    assert_eq!(time_of_day_parse("18:30"), Ok(time));
    assert_eq!(time_of_day_format(time), "18:30");
    assert_matches!(
        time_of_day_parse("25:00"),
        Err(EranosError::Calendar {
            failure: CalendarFailure::InvalidTime,
            ..
        })
    );

    assert_eq!(language_parse("pt-pt").as_deref(), Ok("pt-PT"));
    assert_matches!(
        language_parse("not a tag"),
        Err(EranosError::Language {
            failure: LanguageFailure::InvalidLanguage,
            ..
        })
    );
}

/// A binding would show a date or a time otherwise than the library writes
/// it, or, holding fields the library refuses, would fail to show them, or
/// fall back to a text of its own.
#[test]
fn dates_and_times_format_any_fields_as_the_library_writes_them() {
    // Every day of a leap year, and the bounds, as the library writes them.
    let days = (1..=12)
        .flat_map(|month| (1..=31).map(move |day| calendar::CalendarDate::new(2028, month, day)))
        .filter_map(Result::ok)
        .chain([
            calendar::CalendarDate::new(1, 1, 1).unwrap(),
            calendar::CalendarDate::new(9999, 12, 31).unwrap(),
        ]);

    for day in days {
        assert_eq!(
            calendar_date_format(CalendarDate::from_library(day)),
            day.to_string()
        );
    }

    // Every minute of the day, as the library writes it.
    for hour in 0..=23 {
        for minute in 0..=59 {
            let time = calendar::TimeOfDay::new(hour, minute).unwrap();
            assert_eq!(
                time_of_day_format(TimeOfDay::from_library(time)),
                time.to_string()
            );
        }
    }

    // Fields the library refuses, written the same way.
    assert_eq!(
        calendar_date_format(CalendarDate {
            year: 2026,
            month: 2,
            day: 30,
        }),
        "2026-02-30"
    );
    assert_eq!(
        calendar_date_format(CalendarDate {
            year: 0,
            month: 13,
            day: 0,
        }),
        "0000-13-00"
    );
    assert_eq!(
        calendar_date_format(CalendarDate {
            year: -1,
            month: 100,
            day: -5,
        }),
        "-001-100--5"
    );

    assert_eq!(
        time_of_day_format(TimeOfDay {
            hour: 24,
            minute: 60,
        }),
        "24:60"
    );
    assert_eq!(
        time_of_day_format(TimeOfDay {
            hour: -1,
            minute: i32::MAX,
        }),
        "-1:2147483647"
    );
}

/// A binding that checks a date or a time before it builds an entry would
/// let through one the library refuses, or refuse one it holds.
#[test]
fn dates_and_times_check_as_the_library_does() {
    for accepted in [
        CalendarDate {
            year: 2028,
            month: 2,
            day: 29,
        },
        CalendarDate {
            year: 1,
            month: 1,
            day: 1,
        },
        CalendarDate {
            year: 9999,
            month: 12,
            day: 31,
        },
    ] {
        assert_eq!(calendar_date_check(accepted), Ok(()));
    }

    // A day the month lacks, a year outside 1 to 9999, and numbers too large
    // for the library's fields.
    for refused in [
        CalendarDate {
            year: 2026,
            month: 2,
            day: 29,
        },
        CalendarDate {
            year: 0,
            month: 1,
            day: 1,
        },
        CalendarDate {
            year: 10_000,
            month: 1,
            day: 1,
        },
        CalendarDate {
            year: 2026,
            month: 256,
            day: 1,
        },
        CalendarDate {
            year: -1,
            month: 1,
            day: 1,
        },
    ] {
        assert_matches!(
            calendar_date_check(refused),
            Err(EranosError::Calendar {
                failure: CalendarFailure::InvalidDate,
                ..
            }),
            "{refused:?}"
        );
    }

    for accepted in [
        TimeOfDay { hour: 0, minute: 0 },
        TimeOfDay {
            hour: 23,
            minute: 59,
        },
    ] {
        assert_eq!(time_of_day_check(accepted), Ok(()));
    }

    for refused in [
        TimeOfDay {
            hour: 24,
            minute: 0,
        },
        TimeOfDay {
            hour: 0,
            minute: 60,
        },
        TimeOfDay {
            hour: -1,
            minute: 0,
        },
        TimeOfDay {
            hour: 0,
            minute: 256,
        },
    ] {
        assert_matches!(
            time_of_day_check(refused),
            Err(EranosError::Calendar {
                failure: CalendarFailure::InvalidTime,
                ..
            }),
            "{refused:?}"
        );
    }
}
