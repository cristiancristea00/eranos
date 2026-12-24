"""Hold dates and times of day, without a time zone, which the library checks when they are made."""

import dataclasses
from typing import final, override

from eranos._crossing import fitting
from eranos._errors import library_errors
from eranos._internal import eranos as generated


@final
@dataclasses.dataclass(frozen=True, slots=True, order=True)
class CalendarDate:
    """
    A day of the calendar, without a time zone: the day an entry happened, wherever it happened.

    The library checks the date when it is made, and refuses a day the calendar does not have, such as 30 February, with
    ``CalendarError.InvalidDate``, in a ``CalendarError``. Dates order by day.
    """

    year: int
    """The year, from 1 to 9999."""

    month: int
    """The month, from 1 for January."""

    day: int
    """The day of the month, from 1."""

    def __post_init__(self) -> None:
        """Check the date with the library."""
        with library_errors():
            generated.calendar_date_check(
                generated.CalendarDate(year=fitting(self.year, 32, 0), month=fitting(self.month, 32, 0), day=fitting(self.day, 32, 0))
            )

    @classmethod
    def parse(cls, text: str) -> CalendarDate:
        """
        Parse the date written text in ISO 8601: ``"2026-09-23"``.

        The library refuses text that is not a date with ``CalendarError.InvalidDate``, in a ``CalendarError``.

        Args:
            text: The date's text.

        Returns:
            The date.

        """
        with library_errors():
            return date_of(generated.calendar_date_parse(text))

    @override
    def __str__(self) -> str:
        """
        Write the date as the library does, in ISO 8601.

        Returns:
            The text, such as ``"2026-09-23"``.

        """
        return generated.calendar_date_format(generated_date(self))


@final
@dataclasses.dataclass(frozen=True, slots=True, order=True)
class TimeOfDay:
    """
    A time of day, to the minute, without a time zone.

    The library checks the time when it is made, and refuses an hour or a minute out of range with
    ``CalendarError.InvalidTime``, in a ``CalendarError``. Times order by minute of the day.
    """

    hour: int
    """The hour, from 0 to 23."""

    minute: int
    """The minute, from 0 to 59."""

    def __post_init__(self) -> None:
        """Check the time with the library."""
        with library_errors():
            generated.time_of_day_check(generated.TimeOfDay(hour=fitting(self.hour, 32, -1), minute=fitting(self.minute, 32, -1)))

    @classmethod
    def parse(cls, text: str) -> TimeOfDay:
        """
        Parse the time written text in ISO 8601: ``"18:30"``.

        The library refuses text that is not a time with ``CalendarError.InvalidTime``, in a ``CalendarError``.

        Args:
            text: The time's text.

        Returns:
            The time.

        """
        with library_errors():
            return time_of(generated.time_of_day_parse(text))

    @override
    def __str__(self) -> str:
        """
        Write the time as the library does, in ISO 8601.

        Returns:
            The text, such as ``"18:30"``.

        """
        return generated.time_of_day_format(generated_time(self))


def date_of(value: generated.CalendarDate) -> CalendarDate:
    """
    Convert the date the generated module holds as value.

    Args:
        value: The generated date.

    Returns:
        The date.

    """
    return CalendarDate(value.year, value.month, value.day)


def generated_date(date: CalendarDate) -> generated.CalendarDate:
    """
    Convert date into the date the generated module holds.

    Args:
        date: The date.

    Returns:
        The generated date.

    """
    return generated.CalendarDate(year=date.year, month=date.month, day=date.day)


def time_of(value: generated.TimeOfDay) -> TimeOfDay:
    """
    Convert the time the generated module holds as value.

    Args:
        value: The generated time.

    Returns:
        The time.

    """
    return TimeOfDay(value.hour, value.minute)


def generated_time(time: TimeOfDay) -> generated.TimeOfDay:
    """
    Convert time into the time the generated module holds.

    Args:
        time: The time.

    Returns:
        The generated time.

    """
    return generated.TimeOfDay(hour=time.hour, minute=time.minute)
