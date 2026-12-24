"""Print section 13 of the tour: currencies, amounts, ratios, quantities, dates, times, identifiers, and language tags, on their own."""

import copy
import dataclasses
import math
from collections.abc import Mapping, Sequence
from typing import ClassVar, Final, final, override

from eranos import (
    CalendarDate,
    ConvertedCost,
    CurrencyCode,
    EqualSplit,
    EranosError,
    ExchangeRate,
    ExpenseItem,
    IdError,
    IdFailure,
    Language,
    MemberId,
    Money,
    MoneyError,
    Parts,
    Percentage,
    Quantity,
    TimeOfDay,
    parse_member_id,
)
from examples.grand_tour.tour import People, eur, ron
from examples.report import Row, message, print_lines, print_table, refusal, section

__all__: Final[tuple[str, ...]] = ('values',)


@final
@dataclasses.dataclass(frozen=True, slots=True, kw_only=True)
class _CurrencyRow(Row):
    """A row of the table of currencies: what the library knows of a currency."""

    HEADERS: ClassVar[Final[tuple[str, ...]]] = ('Code', 'Name', 'Numeric code', 'Decimal places')

    code: Final[str]
    """The ISO 4217 code."""

    name: Final[str]
    """The currency's English name."""

    numeric_code: Final[int]
    """The ISO 4217 number."""

    decimal_places: Final[int]
    """The digits of the minor unit."""

    @override
    def cells(self) -> tuple[str, ...]:
        return self.code, self.name, str(self.numeric_code), str(self.decimal_places)


@final
@dataclasses.dataclass(frozen=True, slots=True, kw_only=True)
class _ValueRow(Row):
    """A row of a table of values: an input, and what the library makes of it."""

    HEADERS: ClassVar[Final[tuple[str, ...]]] = ('Input', 'Result')

    input: Final[str]
    """What the library reads."""

    result: Final[str]
    """The value as the library writes it, or the library's message."""

    @override
    def cells(self) -> tuple[str, ...]:
        return self.input, self.result


def _truth(value: bool) -> str:
    """
    Write value as the report writes a truth value.

    Args:
        value: The truth value.

    Returns:
        The text, ``"true"`` or ``"false"``.

    """
    return 'true' if value else 'false'


def _currencies() -> None:
    """Print a few currencies with what the library knows of them, and the code it refuses."""
    listed: Final[Sequence[CurrencyCode]] = [CurrencyCode(code) for code in ('EUR', 'RON', 'JPY', 'BHD')]
    unknown: Final[EranosError | None] = refusal(lambda: CurrencyCode('XYZ'))

    print_lines(
        f'Currencies are the {len(CurrencyCode.all())} active ISO 4217 codes with a minor unit; an unknown code is',
        f'refused ({message(unknown)}):',
    )
    print_table(
        kind=_CurrencyRow,
        rows=[
            _CurrencyRow(code=currency.code, name=currency.name, numeric_code=currency.numeric_code, decimal_places=currency.decimal_places)
            for currency in listed
        ],
        numbers_from=2,
    )
    assert CurrencyCode('BHD').decimal_places == 3


def _amounts() -> None:
    """Print amounts added, subtracted, parsed, made from minor units, and entered at a rate, and what the library refuses."""
    total: Final[Money] = eur('12.34').plus(eur('0.66'))
    change: Final[Money] = eur('5.00').minus(eur('7.50'))
    mixed: Final[EranosError | None] = refusal(lambda: eur('1.00').plus(ron('1.00')))
    yen: Final[Money] = Money.parse(text='1500', currency=CurrencyCode('JPY'))
    dinars: Final[Money] = Money(minor_units=1_234, currency=CurrencyCode('BHD'))
    nothing: Final[Money] = Money.zero(CurrencyCode('RON'))
    cost: Final[ConvertedCost] = ConvertedCost(amount=eur('10.00'), rate=ExchangeRate('4.9765'))
    doubled: Final[ConvertedCost] = copy.replace(cost, amount=eur('20.00'))

    # The double nearest 1.005 lies just below it; its shortest form, 1.005, is what rounds.
    from_double: Final[Money] = Money.from_float(value=1.005, currency=CurrencyCode('EUR'))
    not_a_number: Final[EranosError | None] = refusal(lambda: Money.from_float(value=math.nan, currency=CurrencyCode('EUR')))

    print_lines('Amounts are exact minor units in their currency:')
    print_table(
        kind=_ValueRow,
        rows=[
            _ValueRow(input='12.34 EUR + 0.66 EUR', result=str(total)),
            _ValueRow(input='5.00 EUR \N{MINUS SIGN} 7.50 EUR', result=f'{change}, negative: {_truth(change.minor_units < 0)}'),
            _ValueRow(input='1.00 EUR + 1.00 RON', result=message(mixed)),
            _ValueRow(input='1.005 EUR', result=message(refusal(lambda: eur('1.005')))),
            _ValueRow(input='1.005 as a double, in EUR', result=str(from_double)),
            _ValueRow(input='NaN as a double, in EUR', result=message(not_a_number)),
            _ValueRow(input='1500 JPY', result=f'{yen}, {yen.minor_units} minor units'),
            _ValueRow(input='1234 minor units of BHD', result=str(dinars)),
            _ValueRow(input='zero RON', result=f'{nothing}, zero: {_truth(nothing.minor_units == 0)}'),
            _ValueRow(input='10.00 EUR at 4.9765', result=f'{cost.amount} at {cost.rate}, then {doubled.amount} at the same rate'),
        ],
        numbers_from=2,
    )
    assert total == eur('13.00')
    assert change.minor_units == -250
    assert mixed is not None
    assert from_double == eur('1.01')
    assert not_a_number is not None
    assert str(dinars) == '1.234 BHD'


def _ratios() -> None:
    """Print percentages, parts, and rates as the library reads and writes them, and what it refuses."""
    percentage: Final[Percentage] = Percentage.parse('12.5')
    parts: Final[Parts] = Parts.parse('1.5')
    rate: Final[ExchangeRate] = ExchangeRate('4.97650')

    # 0.30000000000000004 as a double, which rounds to two decimal places.
    total: Final[Percentage] = Percentage.from_float(value=0.1 + 0.2)
    print_lines('Percentages, parts, and rates are exact decimals:')
    print_table(
        kind=_ValueRow,
        rows=[
            _ValueRow(input='12.5%', result=f'{percentage}, {percentage.basis_points} basis points'),
            _ValueRow(input='333 basis points', result=str(Percentage(basis_points=333))),
            _ValueRow(input='33.333%', result=message(refusal(lambda: Percentage.parse('33.333')))),
            _ValueRow(input='0.1 + 0.2 as a double, a percentage', result=str(total)),
            _ValueRow(input='1.5 parts', result=f'{parts}, {parts.hundredths} hundredths'),
            _ValueRow(input='3 whole parts', result=str(Parts(hundredths=300))),
            _ValueRow(input='25 hundredths of a part', result=str(Parts(hundredths=25))),
            _ValueRow(input='0 parts', result=message(refusal(lambda: Parts.parse('0')))),
            _ValueRow(input='a rate of 4.97650', result=str(rate)),
            _ValueRow(input='a rate of 0', result=message(refusal(lambda: ExchangeRate('0')))),
        ],
        numbers_from=2,
    )
    assert percentage.basis_points == 1_250
    assert total.basis_points == 30
    assert parts.hundredths == 150
    assert Parts.parse('1').hundredths == 100
    # A rate keeps no trailing zero.
    assert str(rate) == '4.9765'


def _quantities(people: People) -> None:
    """
    Print a quantity as the library reads and writes it, what it refuses, and a line total it rounds.

    Args:
        people: The members of the trip.

    """
    weight: Final[Quantity] = Quantity.parse('0.452')

    # 0.335 at 1.00 EUR is 33.5 cents, which rounds away from zero.
    olives: Final[ExpenseItem] = ExpenseItem(name='Olives', unit_price=eur('1.00'), split=EqualSplit((people.ana,)), quantity=Quantity.parse('0.335'))
    five_decimals: Final[EranosError | None] = refusal(lambda: Quantity.parse('0.00005'))
    zero: Final[EranosError | None] = refusal(lambda: Quantity.parse('0'))

    print_lines('Quantities have four decimal places; line totals round half away from zero:')
    print_table(
        kind=_ValueRow,
        rows=[
            _ValueRow(input='a quantity of 0.452', result=f'{weight}, {weight.ten_thousandths} ten-thousandths'),
            _ValueRow(input='a quantity of 0.00005', result=message(five_decimals)),
            _ValueRow(input='a quantity of 0', result=message(zero)),
            _ValueRow(input='0.335 at 1.00 EUR', result=str(olives.line_total())),
        ],
        numbers_from=2,
    )
    assert weight.ten_thousandths == 4_520

    for error in (five_decimals, zero):
        assert isinstance(error, MoneyError), 'the quantity is refused'
        assert error.failure == MoneyError.InvalidQuantity()

    assert olives.line_total() == eur('0.34')


def _dates_and_identifiers(people: People) -> None:
    """
    Print dates, times, an identifier, and language tags as the library reads and writes them, and what it refuses.

    Args:
        people: The members of the trip.

    """
    date: Final[CalendarDate] = CalendarDate.parse('2026-10-01')
    time: Final[TimeOfDay] = TimeOfDay.parse('22:15')
    parsed: Final[MemberId] = parse_member_id(str(people.ana))
    empty: Final[EranosError | None] = refusal(lambda: parse_member_id(''))
    after_a_space: Final[EranosError | None] = refusal(lambda: parse_member_id(' ana'))
    with_a_tab: Final[EranosError | None] = refusal(lambda: parse_member_id('a\tb'))
    too_long: Final[EranosError | None] = refusal(lambda: parse_member_id('a' * 65))
    language: Final[Language] = Language('pt-pt')

    print_lines('Dates, times, identifiers, and language tags read and print the ISO forms:')
    print_table(
        kind=_ValueRow,
        rows=[
            _ValueRow(input='2026-10-01', result=f'{date}: day {date.day}, month {date.month}, year {date.year}'),
            _ValueRow(input='29 February 2027', result=message(refusal(lambda: CalendarDate(2027, 2, 29)))),
            _ValueRow(input='22:15', result=f'{time}: hour {time.hour}, minute {time.minute}'),
            _ValueRow(input='24:00', result=message(refusal(lambda: TimeOfDay(24, 0)))),
            _ValueRow(input="Ana's identifier", result=f'{parsed}, the same after a round trip: {_truth(parsed == people.ana)}'),
            _ValueRow(input='empty text', result=message(empty)),
            _ValueRow(input='ana after a space', result=message(after_a_space)),
            _ValueRow(input='a tab between a and b', result=message(with_a_tab)),
            _ValueRow(input='65 letters a', result=message(too_long)),
            _ValueRow(input='pt-pt', result=str(language)),
            _ValueRow(input='pt_PT', result=message(refusal(lambda: Language('pt_PT')))),
        ],
        numbers_from=2,
    )
    assert date.day == 1
    assert date.month == 10
    assert date.year == 2026
    assert time.hour == 22
    assert time.minute == 15
    assert parsed == people.ana

    refused: Final[Mapping[IdFailure, EranosError | None]] = {
        IdError.Empty(): empty,
        IdError.SurroundingWhitespace(): after_a_space,
        IdError.ControlCharacter(): with_a_tab,
        IdError.TooLong(): too_long,
    }

    for failure, error in refused.items():
        assert isinstance(error, IdError), f'the identifier is refused with {failure}'
        assert error.failure == failure


def values(people: People) -> None:
    """
    Print section 13: the library's values on their own.

    Args:
        people: The members of the trip.

    """
    section('13. Values on their own')
    _currencies()
    _amounts()
    _ratios()
    _quantities(people)
    _dates_and_identifiers(people)
