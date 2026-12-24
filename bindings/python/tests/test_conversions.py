"""Check that the layer converts every case the generator wrote."""

import asyncio
import copy
import dataclasses
import enum
import functools
import inspect
import itertools
import pickle
from collections.abc import Callable, Mapping, Sequence
from typing import Any, Final, final

import pytest

from conftest import Flat
from eranos import (
    NO_TIP,
    UNCATEGORISED,
    CalendarDate,
    CurrencyCode,
    Email,
    EranosError,
    ExchangeRate,
    ExpenseError,
    ExpenseGroupError,
    Iban,
    IbanPaymentAccountDetails,
    InvalidJsonError,
    Language,
    Member,
    MismatchedField,
    MismatchedRecordError,
    Money,
    MoneyError,
    Parts,
    PaymentAccount,
    PaymentAccountDetails,
    Percentage,
    PhoneNumber,
    Quantity,
    Summary,
    TimeOfDay,
    Username,
    _entries,
    _errors,
    _totals,
)
from eranos._contact import iban_of, phone_number_of
from eranos._crossing import variant
from eranos._errors import library_errors
from eranos._internal import eranos as generated
from eranos._money import generated_money, money_of


@final
@dataclasses.dataclass(frozen=True, slots=True, kw_only=True)
class _CaseTable:
    """A data enum the generator wrote, and the layer's table that converts its cases."""

    kind: Final[type]
    """The generated data enum."""

    table: Final[Mapping[Any, object]]
    """The layer's table, keyed by the cases it converts."""


@final
@dataclasses.dataclass(frozen=True, slots=True, kw_only=True)
class _EnumTable:
    """An enum the generator wrote, the layer's table that converts its members, and the layer's enum of the same members."""

    kind: Final[type[enum.Enum]]
    """The generated enum."""

    table: Final[Mapping[Any, object]]
    """The layer's table, keyed by the members it converts."""

    layer: Final[type[enum.Enum]]
    """The layer's enum."""


@final
@dataclasses.dataclass(frozen=True, slots=True, kw_only=True)
class _Conversion[Error: EranosError]:
    """A module's generated failure, the layer's table of its cases, and the layer's error that holds it."""

    kind: Final[type]
    """The generated failure: a data enum, or an enum of cases without fields."""

    table: Final[Mapping[Any, object]]
    """The layer's table, keyed by the cases it converts."""

    error: Final[type[Error]]
    """The layer's error that holds the failure."""


_FAILURES: Final[Mapping[str, _Conversion[Any]]] = frozendict(
    {
        'Id': _Conversion(kind=generated.IdFailure, table=_errors._ID_FAILURES, error=_errors.IdError),
        'PaymentAccount': _Conversion(
            kind=generated.PaymentAccountFailure, table=_errors._PAYMENT_ACCOUNT_FAILURES, error=_errors.PaymentAccountError
        ),
        'Calendar': _Conversion(kind=generated.CalendarFailure, table=_errors._CALENDAR_FAILURES, error=_errors.CalendarError),
        'Category': _Conversion(kind=generated.CategoryFailure, table=_errors._CATEGORY_FAILURES, error=_errors.CategoryError),
        'Contact': _Conversion(kind=generated.ContactFailure, table=_errors._CONTACT_FAILURES, error=_errors.ContactError),
        'Money': _Conversion(kind=generated.MoneyFailure, table=_errors._MONEY_FAILURES, error=_errors.MoneyError),
        'Member': _Conversion(kind=generated.MemberFailure, table=_errors._MEMBER_FAILURES, error=_errors.MemberError),
        'Expense': _Conversion(kind=generated.ExpenseFailure, table=_errors._EXPENSE_FAILURES, error=_errors.ExpenseError),
        'Settlement': _Conversion(kind=generated.SettlementFailure, table=_errors._SETTLEMENT_FAILURES, error=_errors.SettlementError),
        'Transfer': _Conversion(kind=generated.TransferFailure, table=_errors._TRANSFER_FAILURES, error=_errors.TransferError),
        'ExpenseGroup': _Conversion(kind=generated.ExpenseGroupFailure, table=_errors._EXPENSE_GROUP_FAILURES, error=_errors.ExpenseGroupError),
        'Language': _Conversion(kind=generated.LanguageFailure, table=_errors._LANGUAGE_FAILURES, error=_errors.LanguageError),
    }
)
"""How each module's failure converts, by the module's name."""

_EURO: Final[int] = 978
"""The numeric code of the euro, as which it crosses."""

_DINAR: Final[int] = 48
"""The numeric code of the Bahraini dinar, which has three decimal places."""

_REGROUPED: Final[generated.PhoneNumber] = generated.PhoneNumber(e164='+40712345678', international='+40-712-345-678')
"""A phone number with an international form the library does not write for it: it groups the number ``+40 712 345 678``."""

_IBAN: Final[str] = 'RO49AAAA1B31007593840000'
"""A Romanian IBAN, whose country code is ``RO``."""


def _cases(kind: type) -> list[type]:
    """
    List the cases of a generated data enum, each a nested class named in capitals.

    Args:
        kind: The generated data enum.

    Returns:
        Its cases.

    """
    return [value for name, value in vars(kind).items() if isinstance(value, type) and name.isupper()]


def _instance(case: type) -> object:
    """
    Make a case of a generated data enum, each field an example of its type: a currency's code for text, and its number for an integer.

    Args:
        case: The case.

    Returns:
        The instance.

    """
    examples: Final[Mapping[str, object]] = {
        'str': 'EUR',
        'int': _EURO,
        'Money': generated.Money(minor_units=1, currency=_EURO),
        'typing.List[str]': ['EUR'],
        'IbanReason': generated.IbanReason.INVALID_FORMAT(),
    }
    parameters: Final[Sequence[inspect.Parameter]] = list(inspect.signature(case.__init__).parameters.values())[1:]

    return case(*(examples[parameter.annotation] for parameter in parameters))


def _converted(error: BaseException) -> BaseException:
    """
    Raise error inside library_errors, as a generated call would.

    Args:
        error: The generated error.

    Returns:
        What the layer raised in its place.

    """
    with pytest.raises(BaseException) as caught, library_errors():
        raise error

    return caught.value


def _case_name(*, kind: type, case: type) -> str:
    """
    Name a case as the enum that holds it does.

    The generator gives the case's class a name of its own, which holds the enum's too.

    Args:
        kind: The generated enum.
        case: One of its cases.

    Returns:
        The name, such as ``MEMBER_IN_USE``.

    """
    return next(name for name, value in vars(kind).items() if value is case)


def _title(name: str) -> str:
    """
    Name a case as the layer does: ``MEMBER_IN_USE`` is ``MemberInUse``.

    Args:
        name: The generated case's name.

    Returns:
        The layer's name.

    """
    return ''.join(word.title() for word in name.split('_'))


def test_every_table_converts_every_case_the_generator_wrote() -> None:
    """A case the generator wrote and no table holds would reach an app as a KeyError; one left over would name no case at all."""
    for case_table in [
        _CaseTable(kind=generated.Split, table=_entries._SPLITS),
        _CaseTable(kind=generated.Cost, table=_entries._COSTS),
        _CaseTable(kind=generated.DiscountValue, table=_entries._DISCOUNT_VALUES),
        _CaseTable(kind=generated.TipValue, table=_entries._TIP_VALUES),
        _CaseTable(kind=generated.ExpenseSplit, table=_entries._EXPENSE_SPLITS),
        _CaseTable(kind=generated.PaymentAccountDetails, table=_entries._PAYMENT_ACCOUNT_DETAILS),
        _CaseTable(kind=generated.Balance, table=_totals._BALANCES),
        _CaseTable(kind=generated.IbanReason, table=_errors._IBAN_REASONS),
    ]:
        assert set(case_table.table) == set(_cases(case_table.kind)), case_table.kind

    for enum_table in [
        _EnumTable(kind=generated.DiscountScope, table=_entries._DISCOUNT_SCOPES, layer=_entries.DiscountScope),
        _EnumTable(kind=generated.MismatchedField, table=_errors._MISMATCHED_FIELDS, layer=MismatchedField),
        _EnumTable(kind=generated.SettlementStrategy, table=_totals._STRATEGIES, layer=_totals.SettlementStrategy),
        _EnumTable(kind=generated.TipDistribution, table=_entries._TIP_DISTRIBUTIONS, layer=_entries.TipDistribution),
    ]:
        assert list(enum_table.table) == list(enum_table.kind), enum_table.kind
        assert list(enum_table.table.values()) == list(enum_table.layer), enum_table.layer
        assert [member.name for member in enum_table.layer] == [_title(member.name) for member in enum_table.kind], enum_table.layer

    for conversion in _FAILURES.values():
        expected = set(conversion.kind) if issubclass(conversion.kind, enum.Enum) else set(_cases(conversion.kind))
        assert set(conversion.table) == expected, conversion.kind

    assert set(_errors._ERRORS) == {value for value in vars(generated.EranosError).values() if isinstance(value, type)}


def test_the_built_in_category_and_the_no_tip_rule_are_the_ones_the_core_gives() -> None:
    """A constant that differed from the core's would put an expense the app left alone in another category, or give it a tip."""
    assert generated.category_id_uncategorised() == UNCATEGORISED
    assert _entries._generated_tip(NO_TIP) == generated.tip_rule_none()


def test_every_strategy_converts_into_the_generated_module_and_back() -> None:
    """A strategy that converted to another case would plan by, or name, one the app did not ask for; no group names the adaptive one."""
    for strategy in _totals.SettlementStrategy:
        assert _totals.settlement_of(generated.SettlementPlan(payments=[], strategy=_totals.generated_strategy(strategy))).strategy is strategy


def test_every_failure_the_library_reports_converts_to_the_layers_case_of_its_name() -> None:
    """A failure that converted to another case, or lost its module, would send an app's handling of it to the wrong branch."""
    for module, conversion in _FAILURES.items():
        failures = list(conversion.kind) if issubclass(conversion.kind, enum.Enum) else [_instance(case) for case in _cases(conversion.kind)]

        for failure in failures:
            raised = _converted(getattr(generated.EranosError, module)(failure=failure, detail='the message'))
            assert isinstance(raised, conversion.error), failure
            assert isinstance(raised, EranosError), failure
            assert str(raised) == 'the message'

            name = failure.name if isinstance(failure, enum.Enum) else _case_name(kind=conversion.kind, case=type(failure))
            assert type(raised.failure).__name__ == _title(name), failure

    for case in _cases(generated.IbanReason):
        reason = _instance(case)
        assert isinstance(reason, generated.IbanReason)

        raised = _converted(generated.EranosError.PaymentAccount(failure=generated.PaymentAccountFailure.INVALID_IBAN(reason), detail='the message'))
        assert isinstance(raised, _errors.PaymentAccountError)
        assert isinstance(raised.failure, _errors.PaymentAccountError.InvalidIban)
        assert type(raised.failure.reason).__name__ == _title(_case_name(kind=generated.IbanReason, case=case))


def test_an_error_survives_a_copy_and_a_pickle() -> None:
    """An error that a worker process raised would reach the app as a TypeError about its own constructor, and hide what went wrong."""
    errors: Final[list[BaseException]] = [
        _converted(getattr(generated.EranosError, module)(failure=failure, detail='the message'))
        for module, conversion in _FAILURES.items()
        for failure in (list(conversion.kind) if issubclass(conversion.kind, enum.Enum) else map(_instance, _cases(conversion.kind)))
    ]
    errors.append(_converted(generated.EranosError.InvalidJson(line=2, column=3, detail='the message')))
    errors.append(_converted(generated.EranosError.MismatchedRecord(field=generated.MismatchedField.PHONE_INTERNATIONAL, detail='the message')))

    for error in errors:
        for twin in (pickle.loads(pickle.dumps(error)), copy.copy(error), copy.deepcopy(error)):
            assert type(twin) is type(error)
            assert str(twin) == 'the message'
            assert vars(twin) == vars(error)


def test_the_librarys_own_errors_convert_to_the_standard_errors_they_stand_for() -> None:
    """
    An error a program should not have made that converted to a library error would read as a refusal of valid data.

    A mismatched record that named another field would send the app to check the wrong one.
    """
    invalid: Final[BaseException] = _converted(generated.EranosError.InvalidJson(line=2, column=3, detail='invalid'))
    assert isinstance(invalid, InvalidJsonError)
    assert invalid.line == 2
    assert invalid.column == 3
    assert str(invalid) == 'invalid'

    for field in generated.MismatchedField:
        mismatched = _converted(generated.EranosError.MismatchedRecord(field=field, detail='mismatched'))
        assert isinstance(mismatched, MismatchedRecordError)
        assert mismatched.field is MismatchedField[_title(field.name)]
        assert str(mismatched) == 'mismatched'

    assert isinstance(_converted(generated.EranosError.Cancelled('cancelled')), asyncio.CancelledError)
    assert isinstance(_converted(generated.EranosError.Released('released')), RuntimeError)


def test_an_amount_and_a_failure_find_their_currency_by_its_number_without_a_call(monkeypatch: pytest.MonkeyPatch) -> None:
    """
    A currency crosses as its numeric code alone, so a table that gave another one for a code would show amounts in the wrong currency.

    A currency looked up in the library for each amount and failure it answers with would cost a call each, so a lookup fails the test.
    """

    def looked_up(code: str) -> int:
        raise AssertionError(code)

    monkeypatch.setattr(generated, 'currency_parse', looked_up)

    for currency in CurrencyCode.all():
        amount = money_of(generated.Money(minor_units=-12345, currency=currency.numeric_code))
        assert amount.currency is currency
        assert generated_money(amount).currency == currency.numeric_code

    euro: Final[CurrencyCode] = CurrencyCode('EUR')
    dinar: Final[CurrencyCode] = CurrencyCode('BHD')
    assert euro.numeric_code == _EURO
    assert dinar.numeric_code == _DINAR

    decimals: Final[BaseException] = _converted(
        generated.EranosError.Money(failure=generated.MoneyFailure.TOO_MANY_DECIMALS(currency=_EURO, allowed=4), detail='the message')
    )
    assert isinstance(decimals, MoneyError)
    assert decimals.failure == MoneyError.TooManyDecimals(currency=euro, allowed=4)

    amounts: Final[BaseException] = _converted(
        generated.EranosError.Money(failure=generated.MoneyFailure.CURRENCY_MISMATCH(left=_EURO, right=_DINAR), detail='the message')
    )
    assert isinstance(amounts, MoneyError)
    assert amounts.failure == MoneyError.CurrencyMismatch(left=euro, right=dinar)

    parts: Final[BaseException] = _converted(
        generated.EranosError.Expense(failure=generated.ExpenseFailure.CURRENCY_MISMATCH(expected=_EURO, found=_DINAR), detail='the message')
    )
    assert isinstance(parts, ExpenseError)
    assert parts.failure == ExpenseError.CurrencyMismatch(expected=euro, found=dinar)

    missing: Final[BaseException] = _converted(
        generated.EranosError.ExpenseGroup(failure=generated.ExpenseGroupFailure.MISSING_EXCHANGE_RATE(_EURO), detail='the message')
    )
    assert isinstance(missing, ExpenseGroupError)
    assert missing.failure == ExpenseGroupError.MissingExchangeRate(currency=euro)

    twice: Final[BaseException] = _converted(
        generated.EranosError.ExpenseGroup(failure=generated.ExpenseGroupFailure.DUPLICATE_EXCHANGE_RATE(_EURO), detail='the message')
    )
    assert isinstance(twice, ExpenseGroupError)
    assert twice.failure == ExpenseGroupError.DuplicateExchangeRate(currency=euro)


def test_every_listed_currency_holds_the_details_the_library_gives() -> None:
    """A currency that held other details than the library's for its code would show another name or number of decimal places."""
    listed: Final[tuple[CurrencyCode, ...]] = CurrencyCode.all()

    for currency, details in zip(listed, generated.currencies(), strict=True):
        assert currency.code == details.code
        assert currency.name == details.name
        assert currency.numeric_code == details.numeric_code == generated.currency_parse(currency.code)
        assert currency.decimal_places == details.decimal_places
        assert CurrencyCode(currency.code) == currency
        # Written another way than listed, so the library reads it.
        assert CurrencyCode(currency.code.lower()) == currency

    with pytest.raises(MoneyError) as refused:
        CurrencyCode('XTS')
    assert refused.value.failure == MoneyError.UnknownCurrency()


def test_every_amount_the_library_answers_with_holds_the_listed_currency(flat: Flat) -> None:
    """An amount that held a currency of its own would keep a copy of its details for each amount of a report."""
    listed: Final[CurrencyCode] = next(currency for currency in CurrencyCode.all() if currency.code == 'EUR')
    summary: Final[Summary] = flat.group.summary()

    assert flat.group.currency() is listed
    assert summary.total_spent.currency is listed
    assert all(member.net.currency is listed for member in summary.members)


@final
@dataclasses.dataclass(frozen=True, slots=True, kw_only=True)
class _Refusal:
    """Why an amount was refused."""

    failure: Final[object]
    """The failure."""

    message: Final[str]
    """The library's message."""


def _outcome(compute: Callable[[], Money]) -> Money | _Refusal:
    """
    Run compute, for a sum or its refusal.

    Args:
        compute: What gives the sum.

    Returns:
        The sum, or the refusal of the error it raises.

    """
    try:
        return compute()
    except MoneyError as error:
        return _Refusal(failure=error.failure, message=str(error))


def test_amounts_add_and_subtract_as_the_library_does_up_to_the_ends_of_the_range() -> None:
    """
    A sum the layer worked out where the library refuses it would leave the range of an amount, and one it refused in range would lose an amount.

    The two agree on every pair of amounts at the ends of the range and around zero, and on one in another currency.
    """
    euro: Final[CurrencyCode] = CurrencyCode('EUR')
    ends: Final[tuple[int, ...]] = (-(2**63), 1 - 2**63, -2, -1, 0, 1, 2, 2**63 - 2, 2**63 - 1)

    def answered(call: Callable[..., generated.Money], *, left: Money, right: Money) -> Money:
        with library_errors():
            return money_of(call(left=generated_money(left), right=generated_money(right)))

    amounts: Final[Sequence[Money]] = [
        *(Money(minor_units=minor_units, currency=euro) for minor_units in ends),
        Money(minor_units=1, currency=CurrencyCode('BHD')),
    ]
    for left, right in itertools.product(amounts, repeat=2):
        assert _outcome(functools.partial(left.plus, right)) == _outcome(functools.partial(answered, generated.money_add, left=left, right=right))
        assert _outcome(functools.partial(left.minus, right)) == _outcome(
            functools.partial(answered, generated.money_subtract, left=left, right=right)
        )


def test_a_phone_number_and_an_iban_hold_the_text_the_library_gives_without_a_call(monkeypatch: pytest.MonkeyPatch) -> None:
    """
    A phone number's international form or an IBAN's country code worked out again for each member the library answers with would cost a call each.

    The forms are not the ones the library writes, which no call returns, and a parse fails the test; the member crosses back as it came.
    """

    def parsed(text: str) -> object:
        raise AssertionError(text)

    monkeypatch.setattr(generated, 'phone_number_parse', parsed)
    monkeypatch.setattr(generated, 'iban_parse', parsed)

    german: Final[generated.PaymentAccountDetails] = variant(
        kind=generated.PaymentAccountDetails, value=generated.PaymentAccountDetails.IBAN(iban=_IBAN, country_code='DE')
    )
    record: Final[generated.Member] = generated.Member(
        id='carla',
        first_name='Carla',
        last_name=None,
        email=None,
        phone=_REGROUPED,
        accounts=[generated.PaymentAccount(name='Bank', details=german)],
    )
    carla: Final[Member] = _entries.member_of(record)

    assert carla.phone is not None
    assert carla.phone.e164 == '+40712345678'
    assert carla.phone.international == '+40-712-345-678'
    assert str(carla.phone) == '+40-712-345-678'

    details: Final[PaymentAccountDetails] = carla.accounts[0].details
    assert isinstance(details, IbanPaymentAccountDetails)
    assert str(details.iban) == _IBAN
    assert details.iban.country_code == 'DE'
    assert _entries.generated_member(carla) == record


def test_a_value_the_library_gives_is_not_checked_again_and_one_an_app_makes_is_checked(*, flat: Flat, monkeypatch: pytest.MonkeyPatch) -> None:
    """
    A value checked again for each entry the library answers with would cost a call each, and one an app makes unchecked would fail only in an entry.

    The entries hold values the library refuses, which it never answers with, and every check fails the test; the entries cross back as they came.
    """

    class CheckedError(Exception):
        """A call of the library that checks a value."""

    def checked(value: object) -> object:
        raise CheckedError(value)

    for check in (
        'calendar_date_check',
        'email_parse',
        'exchange_rate_parse',
        'language_parse',
        'parts_check',
        'percentage_check',
        'quantity_check',
        'time_of_day_check',
        'username_parse',
    ):
        monkeypatch.setattr(generated, check, checked)

    price: Final[generated.Money] = generated.Money(minor_units=2**63, currency=_EURO)
    parts: Final[generated.Split] = variant(kind=generated.Split, value=generated.Split.PARTS([generated.MemberParts(member='ana', hundredths=0)]))
    percentages: Final[generated.Split] = variant(
        kind=generated.Split, value=generated.Split.PERCENTAGES([generated.MemberPercentage(member='ana', basis_points=-1)])
    )
    discount: Final[generated.DiscountValue] = variant(kind=generated.DiscountValue, value=generated.DiscountValue.PERCENTAGE(basis_points=-1))
    item: Final[generated.ExpenseItem] = generated.ExpenseItem(
        name='Wine',
        unit_price=price,
        split=parts,
        quantity=0,
        discount=generated.Discount(value=discount, scope=generated.DiscountScope.LINE),
    )
    expense: Final[generated.Expense] = generated.Expense(
        id='dinner',
        name='Dinner',
        cost=variant(kind=generated.Cost, value=generated.Cost.CONVERTED(amount=price, rate='none')),
        payers=percentages,
        split=variant(kind=generated.ExpenseSplit, value=generated.ExpenseSplit.ITEMISED([item])),
        date=generated.CalendarDate(year=2026, month=2, day=30),
        tip=generated.TipRule(
            value=variant(kind=generated.TipValue, value=generated.TipValue.PERCENTAGE(basis_points=-1)), distribution=generated.TipDistribution.EQUAL
        ),
        time=generated.TimeOfDay(hour=24, minute=60),
        category='food',
        note=None,
    )
    app: Final[generated.PaymentAccountDetails] = variant(kind=generated.PaymentAccountDetails, value=generated.PaymentAccountDetails.USERNAME(''))
    member: Final[generated.Member] = generated.Member(
        id='ana', first_name='Ana', last_name=None, email='', phone=None, accounts=[generated.PaymentAccount(name='App', details=app)]
    )

    assert _entries.generated_expense(_entries.expense_of(expense)) == expense
    assert _entries.generated_member(_entries.member_of(member)) == member
    assert str(flat.group.language()) == 'pt-PT'
    assert CalendarDate.parse('2026-09-23') == flat.day
    assert TimeOfDay.parse('18:30').minute == 30
    assert Percentage.parse('12.5').basis_points == 1250
    assert Percentage.from_float(value=12.5).basis_points == 1250
    assert Parts.parse('0.5').hundredths == 50
    assert Parts.from_float(value=0.5).hundredths == 50
    assert Quantity.whole(units=2).ten_thousandths == 20_000
    assert Quantity.parse('0.5').ten_thousandths == 5000
    assert Quantity.from_float(value=0.5).ten_thousandths == 5000
    assert str(ExchangeRate.from_float(value=4.97)) == '4.97'

    for make in (
        lambda: CalendarDate(2026, 9, 23),
        lambda: copy.replace(flat.day, day=24),
        lambda: TimeOfDay(18, 30),
        lambda: Percentage(basis_points=1250),
        lambda: Parts(hundredths=50),
        lambda: Quantity(ten_thousandths=4520),
        lambda: ExchangeRate('4.97'),
        lambda: Email('ana@example.com'),
        lambda: Username('ana.pays'),
        lambda: Language('pt-PT'),
    ):
        with pytest.raises(CheckedError):
            make()


def test_a_phone_number_or_an_iban_whose_derived_text_is_not_the_librarys_is_refused(flat: Flat) -> None:
    """
    A member whose phone number or IBAN carried other text than the library derives from it, taken, would show a form the group does not hold.

    An app makes a phone number and an IBAN only from their text, which the library parses, so only the package's private conversions make one.
    """
    with pytest.raises(MismatchedRecordError) as phone:
        flat.group.add_member(Member.create(first_name='Carla', phone=phone_number_of(_REGROUPED)))
    assert phone.value.field is MismatchedField.PhoneInternational
    assert str(phone.value) == "the phone number's international form is not the one the library writes for it"

    german: Final[PaymentAccount] = PaymentAccount(name='Bank', details=IbanPaymentAccountDetails(iban_of(iban=_IBAN, country_code='DE')))
    with pytest.raises(MismatchedRecordError) as iban:
        flat.group.add_member(Member.create(first_name='Carla', accounts=(german,)))
    assert iban.value.field is MismatchedField.IbanCountryCode
    assert str(iban.value) == "the IBAN's country code is not the one the library derives from it"
    assert len(flat.group.members()) == 2


def test_a_phone_number_or_an_iban_equals_only_one_with_the_same_derived_text() -> None:
    """Two numbers or IBANs equal despite other derived text would let an app's set or cache keep a form the library does not write."""
    phone: Final[PhoneNumber] = PhoneNumber('+40 712 345 678')
    same: Final[PhoneNumber] = phone_number_of(generated.PhoneNumber(e164='+40712345678', international='+40 712 345 678'))

    assert phone == same
    assert hash(phone) == hash(same)
    assert phone != phone_number_of(_REGROUPED)
    assert len({phone, phone_number_of(_REGROUPED)}) == 2
    assert phone != '+40712345678'
    assert repr(phone) == "PhoneNumber('+40712345678')"

    iban: Final[Iban] = Iban(_IBAN)
    assert iban == iban_of(iban=_IBAN, country_code='RO')
    assert hash(iban) == hash(iban_of(iban=_IBAN, country_code='RO'))
    assert iban != iban_of(iban=_IBAN, country_code='DE')
    assert len({iban, iban_of(iban=_IBAN, country_code='DE')}) == 2
    assert iban != _IBAN
    assert repr(iban) == f'Iban({_IBAN!r})'
