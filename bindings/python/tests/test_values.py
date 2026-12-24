"""Check the values the library checks and writes: identifiers, currencies, amounts, ratios, quantities, dates, times, contacts, and accounts."""

import dataclasses
import functools
import inspect
import math
import operator
import uuid
from collections.abc import Callable, Iterator, Mapping, Sequence
from typing import Final, final

import pytest

import eranos
from eranos import (
    UNCATEGORISED,
    CalendarDate,
    CalendarError,
    CalendarFailure,
    ContactError,
    CurrencyCode,
    Email,
    ExchangeRate,
    ExpenseError,
    GetsBackBalance,
    Iban,
    IdError,
    IdFailure,
    Language,
    LanguageError,
    Money,
    MoneyError,
    MoneyFailure,
    OwesBalance,
    Parts,
    PaymentAccountError,
    Percentage,
    PhoneNumber,
    Quantity,
    SettledBalance,
    TimeOfDay,
    Username,
    generate_category_id,
    generate_expense_group_id,
    generate_expense_id,
    generate_member_id,
    generate_transfer_id,
    parse_category_id,
    parse_expense_group_id,
    parse_expense_id,
    parse_member_id,
    parse_transfer_id,
)


def _public_calls(value: object) -> Iterator[Callable[..., object]]:
    """
    Find what an app can call of value: a function, or a class with its public methods and the classes nested in it.

    Args:
        value: What the package exports.

    Yields:
        Each call.

    """
    if inspect.isfunction(value):
        yield value
    elif inspect.isclass(value):
        # An enum and the base of the errors have no constructor of their own, and an app makes neither.
        if '__init__' in vars(value):
            yield value

        for name in vars(value):
            if not name.startswith('_'):
                yield from _public_calls(getattr(value, name))
    elif inspect.ismethod(value):
        yield value


def test_a_call_that_takes_several_arguments_takes_them_by_keyword() -> None:
    """
    A call that took two members, currencies, or numbers by position would take them swapped, and an app's money would move the other way.

    A date and a time of day alone take their fields by position too, in the order ISO 8601 writes them, as ``datetime`` does.
    """
    ordered: Final[Mapping[Callable[..., object], Sequence[str]]] = {CalendarDate: ('year', 'month', 'day'), TimeOfDay: ('hour', 'minute')}
    calls: Final[Sequence[Callable[..., object]]] = [call for name in eranos.__all__ for call in _public_calls(getattr(eranos, name))]
    assert Money.parse in calls
    assert ExpenseError.CurrencyMismatch in calls

    for call in calls:
        parameters = [parameter for name, parameter in inspect.signature(call).parameters.items() if name != 'self']

        if call in ordered:
            assert tuple(parameter.name for parameter in parameters) == ordered[call], call
            assert {parameter.kind for parameter in parameters} == {inspect.Parameter.POSITIONAL_OR_KEYWORD}, call
        elif len(parameters) > 1:
            assert {parameter.kind for parameter in parameters} == {inspect.Parameter.KEYWORD_ONLY}, call


def test_an_identifier_parses_as_the_library_reads_it() -> None:
    """An app would store an identifier the library refuses, see its text changed, or not learn which rule the text broke."""
    parsers: Final[tuple[Callable[[str], str], ...]] = (
        parse_expense_group_id,
        parse_member_id,
        parse_category_id,
        parse_expense_id,
        parse_transfer_id,
    )

    # The limit counts bytes of UTF-8: 32 letters é fill it, and 33 pass it.
    refused: Final[Mapping[str, IdFailure]] = {
        '': IdError.Empty(),
        'x' * 65: IdError.TooLong(),
        'é' * 33: IdError.TooLong(),
        'a\tb': IdError.ControlCharacter(),
        ' x': IdError.SurroundingWhitespace(),
    }

    for parse in parsers:
        # Kept as it is, case and inner spaces included.
        for text in ('-food', '!a', 'zz', 'Lisboa · 2026', 'é' * 32):
            assert parse(text) == text, text

        for text, failure in refused.items():
            with pytest.raises(IdError) as refusal:
                parse(text)
            assert refusal.value.failure == failure, text


def test_a_generated_identifier_is_new_and_parses_as_the_library_reads_it() -> None:
    """
    A repeated generated identifier would collide with another entry, and one out of order would list entries out of creation order.

    Every kind draws from the library's one generator a UUID v7 in lowercase hyphenated form, which the parse of every kind accepts and which
    orders after every one generated before it.
    """
    generators: Final[tuple[Callable[[], str], ...]] = (
        generate_expense_group_id,
        generate_member_id,
        generate_category_id,
        generate_expense_id,
        generate_transfer_id,
    )
    parsers: Final[tuple[Callable[[str], str], ...]] = (
        parse_expense_group_id,
        parse_member_id,
        parse_category_id,
        parse_expense_id,
        parse_transfer_id,
    )
    identifiers: Final[Sequence[str]] = [generate() for generate in generators + generators]

    for parse, identifier in zip(parsers + parsers, identifiers, strict=True):
        assert parse(identifier) == identifier
        assert str(uuid.UUID(identifier)) == identifier
        assert uuid.UUID(identifier).version == 7

    assert identifiers == sorted(identifiers)
    assert len(set(identifiers)) == len(identifiers)


def test_the_built_in_category_is_named_by_the_nil_uuid() -> None:
    """An app that left an expense in the built-in category would name another category than the one every group has, or one the rules refuse."""
    assert UNCATEGORISED == '00000000-0000-0000-0000-000000000000'
    assert parse_category_id(UNCATEGORISED) == UNCATEGORISED


def test_a_currency_holds_what_the_library_knows_of_it() -> None:
    """A currency whose details came out wrong would format every amount in it wrongly."""
    euro: Final[CurrencyCode] = CurrencyCode('EUR')
    assert euro.code == 'EUR'
    assert euro.name == 'Euro'
    assert euro.numeric_code == 978
    assert euro.decimal_places == 2
    assert CurrencyCode('JPY').decimal_places == 0
    assert euro == CurrencyCode('EUR')
    assert euro != CurrencyCode('JPY')
    assert euro != 'EUR'
    assert hash(euro) == hash(CurrencyCode('EUR'))
    assert euro < CurrencyCode('JPY')
    with pytest.raises(TypeError):
        operator.lt(euro, 'JPY')
    assert repr(euro) == "CurrencyCode('EUR')"
    assert str(euro) == 'EUR'


def test_every_currency_the_library_lists_is_listed_by_code() -> None:
    """A list that missed a currency or came out of order would hide one from the currency pickers of an app."""
    listed: Final[tuple[CurrencyCode, ...]] = CurrencyCode.all()
    assert list(listed) == sorted(listed)
    assert CurrencyCode('EUR') in listed


def test_a_code_the_library_does_not_list_is_refused() -> None:
    """A code the library does not list, taken, would make an amount no call can format."""
    with pytest.raises(MoneyError) as refused:
        CurrencyCode('XYZ')
    assert refused.value.failure == MoneyError.UnknownCurrency()
    assert str(refused.value) == 'unknown currency code'


def test_text_that_is_not_utf8_is_refused_before_the_library_sees_it() -> None:
    """Text with a lone surrogate, passed on, would reach the library as text it cannot hold."""
    with pytest.raises(UnicodeEncodeError):
        CurrencyCode('\ud800')


def test_an_amount_parses_and_formats_as_the_library_writes_it() -> None:
    """An amount that parsed or formatted otherwise than the library does would show one number in an app and store another."""
    euro: Final[CurrencyCode] = CurrencyCode('EUR')
    price: Final[Money] = Money.parse(text='12.5', currency=euro)

    assert price == Money(minor_units=1250, currency=euro)
    assert str(price) == '12.50 EUR'

    with pytest.raises(MoneyError) as word:
        Money.parse(text='twelve', currency=euro)
    assert word.value.failure == MoneyError.InvalidAmount()

    with pytest.raises(MoneyError) as precise:
        Money.parse(text='1.234', currency=euro)
    assert precise.value.failure == MoneyError.TooManyDecimals(currency=euro, allowed=2)


def test_an_amount_and_a_balance_format_with_their_currencys_decimal_places() -> None:
    """An amount written with other decimal places than its currency has would show a price ten or a hundred times off."""
    assert str(Money(minor_units=-12345, currency=CurrencyCode('JPY'))) == '-12345 JPY'
    assert str(Money(minor_units=-12345, currency=CurrencyCode('EUR'))) == '-123.45 EUR'
    assert str(Money(minor_units=-12345, currency=CurrencyCode('BHD'))) == '-12.345 BHD'
    assert str(Money(minor_units=-12345, currency=CurrencyCode('CLF'))) == '-1.2345 CLF'
    assert str(Money(minor_units=5, currency=CurrencyCode('CLF'))) == '0.0005 CLF'
    assert str(OwesBalance(Money(minor_units=1500, currency=CurrencyCode('JPY')))) == 'owes 1500 JPY'
    assert str(SettledBalance()) == 'settled'
    assert str(GetsBackBalance(Money(minor_units=1234, currency=CurrencyCode('BHD')))) == 'gets back 1.234 BHD'


def test_amounts_in_one_currency_add_and_subtract() -> None:
    """Arithmetic that mixed currencies or wrapped around would put a wrong total in a report."""
    euro: Final[CurrencyCode] = CurrencyCode('EUR')
    lei: Final[CurrencyCode] = CurrencyCode('RON')

    assert Money(minor_units=1000, currency=euro).plus(Money(minor_units=250, currency=euro)) == Money(minor_units=1250, currency=euro)
    assert Money(minor_units=1000, currency=euro).minus(Money(minor_units=250, currency=euro)) == Money(minor_units=750, currency=euro)
    assert Money(minor_units=1000, currency=euro) + Money(minor_units=250, currency=euro) == Money(minor_units=1250, currency=euro)
    assert Money(minor_units=1000, currency=euro) - Money(minor_units=250, currency=euro) == Money(minor_units=750, currency=euro)
    assert -Money(minor_units=1000, currency=euro) == Money(minor_units=-1000, currency=euro)

    zero: Final[Money] = Money.zero(euro)
    assert zero == Money(minor_units=0, currency=euro)
    assert zero.is_zero()
    assert not zero.is_positive()
    assert not zero.is_negative()

    cent: Final[Money] = Money(minor_units=1, currency=euro)
    assert not cent.is_zero()
    assert cent.is_positive()
    assert not cent.is_negative()

    debt: Final[Money] = Money(minor_units=-1, currency=euro)
    assert not debt.is_zero()
    assert not debt.is_positive()
    assert debt.is_negative()

    with pytest.raises(MoneyError) as negated:
        -Money(minor_units=-(2**63), currency=euro)
    assert negated.value.failure == MoneyError.Overflow()

    with pytest.raises(MoneyError) as mixed:
        Money(minor_units=1, currency=euro).plus(Money(minor_units=1, currency=lei))
    assert mixed.value.failure == MoneyError.CurrencyMismatch(left=euro, right=lei)

    with pytest.raises(MoneyError) as largest:
        Money(minor_units=2**63 - 1, currency=euro).plus(Money(minor_units=1, currency=euro))
    assert largest.value.failure == MoneyError.Overflow()

    with pytest.raises(MoneyError) as smallest:
        Money(minor_units=-(2**63), currency=euro).minus(Money(minor_units=1, currency=euro))
    assert smallest.value.failure == MoneyError.Overflow()


def test_a_rate_parses_and_converts_as_the_library_does() -> None:
    """A rate that parsed or converted otherwise than the library does would change the share of every converted expense."""
    euro: Final[CurrencyCode] = CurrencyCode('EUR')
    lei: Final[CurrencyCode] = CurrencyCode('RON')
    rate: Final[ExchangeRate] = ExchangeRate('4.970')

    assert str(rate) == '4.97'
    assert rate == ExchangeRate('4.97')
    assert rate != ExchangeRate('5')
    assert rate != Percentage(basis_points=497)
    assert hash(rate) == hash(ExchangeRate('4.97'))
    assert repr(rate) == "ExchangeRate('4.97')"
    assert ExchangeRate('0.25').convert(amount=Money(minor_units=2, currency=lei), currency=euro) == Money(minor_units=1, currency=euro)

    with pytest.raises(MoneyError) as zero:
        ExchangeRate('0')
    assert zero.value.failure == MoneyError.InvalidExchangeRate()

    with pytest.raises(MoneyError) as overflow:
        ExchangeRate('2').convert(amount=Money(minor_units=2**63 - 1, currency=lei), currency=euro)
    assert overflow.value.failure == MoneyError.Overflow()


def test_percentages_and_parts_parse_and_format_as_the_library_does() -> None:
    """A percentage or a number of parts read otherwise than the library reads it would divide a split otherwise than it shows."""
    percentage: Final[Percentage] = Percentage.parse('12.5 %')
    assert percentage == Percentage(basis_points=1250)
    assert str(percentage) == '12.5%'

    with pytest.raises(MoneyError) as word:
        Percentage.parse('half')
    assert word.value.failure == MoneyError.InvalidPercentage()

    with pytest.raises(MoneyError) as negative:
        Percentage(basis_points=-1)
    assert negative.value.failure == MoneyError.InvalidPercentage()

    parts: Final[Parts] = Parts.parse('0.5')
    assert parts == Parts(hundredths=50)
    assert str(parts) == '0.5'

    with pytest.raises(MoneyError) as parts_word:
        Parts.parse('half')
    assert parts_word.value.failure == MoneyError.InvalidParts()

    with pytest.raises(MoneyError) as none:
        Parts(hundredths=0)
    assert none.value.failure == MoneyError.InvalidParts()


def _money_failure(make: Callable[[], object]) -> object:
    """
    Make a value that the library should refuse, and read what its money module reports.

    Args:
        make: What makes the value.

    Returns:
        The failure.

    """
    with pytest.raises(MoneyError) as refused:
        make()

    return refused.value.failure


def _calendar_failure(make: Callable[[], object]) -> object:
    """
    Make a value that the library should refuse, and read what its calendar module reports.

    Args:
        make: What makes the value.

    Returns:
        The failure.

    """
    with pytest.raises(CalendarError) as refused:
        make()

    return refused.value.failure


def test_an_amount_converts_from_a_float_as_the_library_converts_it() -> None:
    """An app that holds amounts as floats would get other cents than the library rounds to, or an amount from NaN or past the range."""
    euro: Final[CurrencyCode] = CurrencyCode('EUR')

    # The float nearest 1.005 lies just below it; its shortest form, 1.005, is what rounds.
    assert Money.from_float(value=1.005, currency=euro) == Money(minor_units=101, currency=euro)
    # A float parameter also takes an int, as PEP 484 allows.
    assert Money.from_float(value=12, currency=euro) == Money(minor_units=1200, currency=euro)
    assert _money_failure(lambda: Money.from_float(value=math.nan, currency=euro)) == MoneyError.NotFinite()
    assert _money_failure(lambda: Money.from_float(value=1e21, currency=euro)) == MoneyError.Overflow()


def test_rates_percentages_and_parts_convert_from_floats_as_the_library_converts_them() -> None:
    """A rate, a percentage, or parts held as a float would get other digits than the library's, or wrap past the core's integers."""
    assert str(ExchangeRate.from_float(value=0.1 + 0.2)) == '0.30000000000000004'
    assert _money_failure(lambda: ExchangeRate.from_float(value=0.0)) == MoneyError.InvalidExchangeRate()
    assert Percentage.from_float(value=12.345) == Percentage(basis_points=1235)
    # Above 21 474 836.47 %, the basis points no longer fit in 32 bits.
    assert _money_failure(lambda: Percentage.from_float(value=30_000_000.0)) == MoneyError.InvalidPercentage()
    assert Parts.from_float(value=1.005) == Parts(hundredths=101)
    assert _money_failure(lambda: Parts.from_float(value=30_000_000.0)) == MoneyError.InvalidParts()


def test_percentages_and_parts_print_as_the_library_writes_them() -> None:
    """A percentage or parts printed otherwise than the library writes them would show an app one value and the group another."""
    assert str(Percentage(basis_points=1250)) == '12.5%'
    assert str(Percentage(basis_points=2**31 - 1)) == '21474836.47%'
    assert str(Parts(hundredths=50)) == '0.5'
    assert str(Parts(hundredths=2**31 - 1)) == '21474836.47'


def test_percentages_parts_dates_and_times_are_refused_as_the_library_refuses_them() -> None:
    """A value the layer took and the library refuses would fail only when an entry carries it; one it refused would keep an app from entering it."""
    assert Percentage(basis_points=2**31 - 1).basis_points == 2**31 - 1
    assert _money_failure(lambda: Percentage(basis_points=-1)) == MoneyError.InvalidPercentage()
    assert Parts(hundredths=2**31 - 1).hundredths == 2**31 - 1
    assert _money_failure(lambda: Parts(hundredths=0)) == MoneyError.InvalidParts()
    assert _calendar_failure(lambda: CalendarDate(2026, 2, 29)) == CalendarError.InvalidDate()
    assert _calendar_failure(lambda: TimeOfDay(24, 0)) == CalendarError.InvalidTime()


def test_a_quantity_parses_and_prints_as_the_library_reads_and_writes_it() -> None:
    """A quantity read or printed otherwise than the library reads and writes it would multiply a price by another number than a receipt shows."""
    weight: Final[Quantity] = Quantity.parse('0.452')
    assert weight == Quantity(ten_thousandths=4520)
    assert weight.ten_thousandths == 4520
    assert str(weight) == '0.452'
    assert Quantity.whole(units=3) == Quantity(ten_thousandths=30_000)
    assert str(Quantity.whole(units=3)) == '3'
    assert Quantity(ten_thousandths=10_000) == Quantity.ONE
    assert Quantity.whole(units=1) == Quantity.ONE
    assert str(Quantity(ten_thousandths=2**63 - 1)) == '922337203685477.5807'
    assert Quantity.parse('922337203685477.5807') == Quantity(ten_thousandths=2**63 - 1)


def test_a_quantity_is_refused_as_the_library_refuses_it() -> None:
    """A quantity the layer took and the library refuses would fail only when an item holds it; one it refused would keep an app from entering it."""
    assert _money_failure(lambda: Quantity(ten_thousandths=0)) == MoneyError.InvalidQuantity()
    # Past 922 337 203 685 477 units, the ten-thousandths no longer fit in 64 bits.
    assert _money_failure(lambda: Quantity.whole(units=922_337_203_685_478)) == MoneyError.InvalidQuantity()

    for text in ('half', '922337203685477.5808'):
        assert _money_failure(functools.partial(Quantity.parse, text)) == MoneyError.InvalidQuantity(), text


def test_a_quantity_converts_from_a_float_as_the_library_converts_it() -> None:
    """A quantity held as a float would round otherwise than the library rounds it, or come from a number past the range."""
    assert Quantity.from_float(value=0.45205) == Quantity(ten_thousandths=4521)
    # A float parameter also takes an int, as PEP 484 allows.
    assert Quantity.from_float(value=2) == Quantity.whole(units=2)
    assert _money_failure(lambda: Quantity.from_float(value=1e15)) == MoneyError.InvalidQuantity()


def test_dates_and_times_are_checked_when_made() -> None:
    """A date or a time the calendar does not have, taken, would date an expense on a day that never was."""
    date: Final[CalendarDate] = CalendarDate(2026, 9, 23)
    assert date.year == 2026
    assert date.month == 9
    assert date.day == 23
    assert str(date) == '2026-09-23'
    assert CalendarDate.parse('2026-09-23') == date
    assert CalendarDate(2026, 8, 24) < date < CalendarDate(2027, 1, 1)

    with pytest.raises(CalendarError) as february:
        CalendarDate(2026, 2, 30)
    assert february.value.failure == CalendarError.InvalidDate()

    with pytest.raises(CalendarError) as parsed:
        CalendarDate.parse('2026-02-30')
    assert parsed.value.failure == CalendarError.InvalidDate()

    time: Final[TimeOfDay] = TimeOfDay(18, 30)
    assert time.hour == 18
    assert time.minute == 30
    assert str(time) == '18:30'
    assert TimeOfDay.parse('18:30') == time
    assert TimeOfDay(9, 45) < time < TimeOfDay(18, 31)

    with pytest.raises(CalendarError) as hour:
        TimeOfDay(25, 0)
    assert hour.value.failure == CalendarError.InvalidTime()

    with pytest.raises(CalendarError) as parsed_time:
        TimeOfDay.parse('25:00')
    assert parsed_time.value.failure == CalendarError.InvalidTime()


def test_contacts_and_accounts_are_checked_and_made_canonical() -> None:
    """Contact details and accounts kept as typed would differ from the same details typed otherwise, and a wrong one would pass."""
    assert str(Email(' ana@example.com ')) == 'ana@example.com'
    assert Email('ana@example.com') != Email('bob@example.com')

    with pytest.raises(ContactError) as email:
        Email('ana')
    assert email.value.failure == ContactError.InvalidEmail()

    phone: Final[PhoneNumber] = PhoneNumber('+40 712 345 678')
    assert phone.e164 == '+40712345678'
    assert phone.international == '+40 712 345 678'
    assert str(phone) == '+40 712 345 678'

    with pytest.raises(ContactError) as local:
        PhoneNumber('0712345678')
    assert local.value.failure == ContactError.InvalidPhoneNumber()

    iban: Final[Iban] = Iban('ro49 aaaa 1b31 0075 9384 0000')
    assert str(iban) == 'RO49AAAA1B31007593840000'
    assert iban.country_code == 'RO'

    with pytest.raises(PaymentAccountError) as checksum:
        Iban('RO49AAAA1B31007593840001')
    assert checksum.value.failure == PaymentAccountError.InvalidIban(PaymentAccountError.InvalidIban.InvalidChecksum())
    assert str(checksum.value) == 'invalid IBAN: the check digits do not match'

    with pytest.raises(PaymentAccountError) as length:
        Iban('RO49AAAA1B3100759384000')
    assert length.value.failure == PaymentAccountError.InvalidIban(PaymentAccountError.InvalidIban.WrongLength(expected=24, found=23))
    assert str(Username(' ana.pays ')) == 'ana.pays'

    with pytest.raises(PaymentAccountError) as blank:
        Username(' ')
    assert blank.value.failure == PaymentAccountError.EmptyUsername()
    assert Language('pt-pt') == Language('pt-PT')
    assert str(Language('pt-pt')) == 'pt-PT'

    with pytest.raises(LanguageError) as tag:
        Language('not a tag')
    assert tag.value.failure == LanguageError.InvalidLanguage()


@final
@dataclasses.dataclass(frozen=True, slots=True, kw_only=True)
class _Refusal:
    """A value the library cannot hold, and the failure it is refused with."""

    make: Final[Callable[[], object]]
    """What makes the value."""

    failure: Final[CalendarFailure | MoneyFailure]
    """The failure."""


def test_an_integer_too_large_for_the_library_is_refused_as_the_library_refuses_it() -> None:
    """An integer past the library's range that raised another error would escape an app's handling of refused input."""
    euro: Final[CurrencyCode] = CurrencyCode('EUR')

    for refusal in (
        _Refusal(make=lambda: CalendarDate(2**31, 1, 1), failure=CalendarError.InvalidDate()),
        _Refusal(make=lambda: CalendarDate(2026, 1, -(2**31) - 1), failure=CalendarError.InvalidDate()),
        _Refusal(make=lambda: TimeOfDay(2**31, 0), failure=CalendarError.InvalidTime()),
        _Refusal(make=lambda: Percentage(basis_points=2**31), failure=MoneyError.InvalidPercentage()),
        _Refusal(make=lambda: Parts(hundredths=2**31), failure=MoneyError.InvalidParts()),
        _Refusal(make=lambda: Quantity(ten_thousandths=2**63), failure=MoneyError.InvalidQuantity()),
        _Refusal(make=lambda: Quantity.whole(units=2**63), failure=MoneyError.InvalidQuantity()),
        _Refusal(make=lambda: Money(minor_units=2**63, currency=euro), failure=MoneyError.Overflow()),
        _Refusal(make=lambda: Money(minor_units=-(2**63) - 1, currency=euro), failure=MoneyError.Overflow()),
    ):
        with pytest.raises((CalendarError, MoneyError)) as refused:
            refusal.make()

        assert refused.value.failure == refusal.failure
