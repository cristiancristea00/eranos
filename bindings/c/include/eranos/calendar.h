/// @file eranos/calendar.h
/// Days of the calendar and times of day: plain structs, which the library checks when a call carries one.

#ifndef ERANOS_CALENDAR_H
#define ERANOS_CALENDAR_H

#include "EranosCalendarDate.h"
#include "EranosTimeOfDay.h"
#include "eranos/detail.h"
#include "eranos/text.h"

/// A time of day, to the minute. A plain struct of its hour and minute.
typedef struct EranosTimeOfDay EranosTimeOfDay;
/// A day of the calendar. A plain struct of its year, month, and day.
typedef struct EranosCalendarDate EranosCalendarDate;

/// The date written `text`: "2026-09-23".
///
/// @param text The text, as UTF-8 ended by a NUL; nullptr reads as empty text
/// @param calendarDate Receives the calendar date on success
/// @return nullptr on success, or the error, which the caller destroys with eranosErrorDestroy: one of the kind ERANOS_ERROR_KIND_CALENDAR for text
///   that is not a date, and of the kind ERANOS_ERROR_KIND_INVALID_TEXT for text that is not UTF-8
[[nodiscard]] static inline EranosError *eranosCalendarDateParse(char const *const text, EranosCalendarDate *const calendarDate) {
    EranosCalendarDate_parse_result const result = EranosCalendarDate_parse(eranosDetailView(text));
    *calendarDate = result.is_ok ? result.ok : (EranosCalendarDate){};

    return eranosDetailErrorOf(result.is_ok, &result.err);
}

/// Writes the date as the library does: "2026-09-23". It writes the fields of a day the calendar does not have, which eranosCalendarDateCheck()
/// refuses, the same way: "2026-02-30".
///
/// @param calendarDate The calendar date
/// @param text Receives the text, replacing what it held
static inline void eranosCalendarDateFormat(EranosCalendarDate const calendarDate, EranosText *const text) {
    eranosDetailClear(text);
    EranosCalendarDate_format(calendarDate, text);
    eranosDetailFinish(text);
}

/// Checks that the date is a day of the calendar, between years 1 and 9999, as an entry's date must be.
///
/// @param calendarDate The calendar date
/// @return nullptr on success, or the error, which the caller destroys with eranosErrorDestroy: one of the kind ERANOS_ERROR_KIND_CALENDAR for a day
///   the calendar does not have
[[nodiscard]] static inline EranosError *eranosCalendarDateCheck(EranosCalendarDate const calendarDate) {
    EranosCalendarDate_check_result const result = EranosCalendarDate_check(calendarDate);

    return eranosDetailErrorOf(result.is_ok, &result.err);
}

/// The time written `text`: "18:30".
///
/// @param text The text, as UTF-8 ended by a NUL; nullptr reads as empty text
/// @param timeOfDay Receives the time of day on success
/// @return nullptr on success, or the error, which the caller destroys with eranosErrorDestroy: one of the kind ERANOS_ERROR_KIND_CALENDAR for text
///   that is not a time, and of the kind ERANOS_ERROR_KIND_INVALID_TEXT for text that is not UTF-8
[[nodiscard]] static inline EranosError *eranosTimeOfDayParse(char const *const text, EranosTimeOfDay *const timeOfDay) {
    EranosTimeOfDay_parse_result const result = EranosTimeOfDay_parse(eranosDetailView(text));
    *timeOfDay = result.is_ok ? result.ok : (EranosTimeOfDay){};

    return eranosDetailErrorOf(result.is_ok, &result.err);
}

/// Writes the time as the library does: "18:30". It writes the fields of a time the day does not have, which eranosTimeOfDayCheck() refuses, the
/// same way: "24:00".
///
/// @param timeOfDay The time of day
/// @param text Receives the text, replacing what it held
static inline void eranosTimeOfDayFormat(EranosTimeOfDay const timeOfDay, EranosText *const text) {
    eranosDetailClear(text);
    EranosTimeOfDay_format(timeOfDay, text);
    eranosDetailFinish(text);
}

/// Checks that the time is a time of day, from 00:00 to 23:59, as an entry's time must be.
///
/// @param timeOfDay The time of day
/// @return nullptr on success, or the error, which the caller destroys with eranosErrorDestroy: one of the kind ERANOS_ERROR_KIND_CALENDAR for a time
///   the day does not have
[[nodiscard]] static inline EranosError *eranosTimeOfDayCheck(EranosTimeOfDay const timeOfDay) {
    EranosTimeOfDay_check_result const result = EranosTimeOfDay_check(timeOfDay);

    return eranosDetailErrorOf(result.is_ok, &result.err);
}

#endif // ERANOS_CALENDAR_H
