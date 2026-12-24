"""Hold amounts of money: whole numbers of minor units of a currency."""

import dataclasses
from typing import Final, final, override

# The module of errors, not its function: its conversions make amounts, so whichever of this module and it is imported
# first finds the other partly run.
from eranos import _errors
from eranos._crossing import assign, fitting
from eranos._currency_code import CurrencyCode, currency_of
from eranos._internal import eranos as generated

__all__: Final[tuple[str, ...]] = (
    'Money',
    'generated_money',
    'money_of',
)


@final
@dataclasses.dataclass(frozen=True, slots=True, kw_only=True)
class Money:
    """
    An amount: a whole number of minor units of a currency, cents for the euro.

    An amount prints as the library writes it, ``12.50 EUR``, with the decimal places its currency holds, and adds and
    subtracts with the library's checks: both amounts in one currency, and the result within the range of a 64-bit number
    of minor units. An amount made past that range is refused with ``MoneyError.Overflow``, in a ``MoneyError``.
    """

    minor_units: Final[int]
    """The amount in minor units, cents for the euro and none for the yen."""

    currency: Final[CurrencyCode]
    """The currency."""

    def __post_init__(self) -> None:
        """
        Refuse a number of minor units that does not fit the library's 64 bits, as the library refuses a sum of that size.

        Raises:
            MoneyError: With ``MoneyError.Overflow``.

        """
        if self.minor_units != fitting(value=self.minor_units, bits=64, refused=0):
            raise _errors.MoneyError(failure=_errors.MoneyError.Overflow(), message='value out of range')

    @classmethod
    def zero(cls, currency: CurrencyCode) -> Money:
        """
        Make zero in currency.

        Args:
            currency: The currency.

        Returns:
            Zero minor units of the currency.

        """
        return cls(minor_units=0, currency=currency)

    @classmethod
    def parse(cls, *, text: str, currency: CurrencyCode) -> Money:
        """
        Parse the amount written text in currency: ``"12.50"``, ``"12.5"``, or ``"-3"``.

        The library refuses text that is not a decimal number with ``MoneyError.InvalidAmount``, and more decimal places
        than the currency has with ``MoneyError.TooManyDecimals``, in a ``MoneyError``.

        Args:
            text: The amount's text.
            currency: The currency.

        Returns:
            The amount.

        """
        with _errors.library_errors():
            return money_of(generated.money_parse(text=text, currency=currency.numeric_code))

    @classmethod
    def from_float(cls, *, value: float, currency: CurrencyCode) -> Money:
        """
        Convert the float value into an amount of currency, for an app that holds amounts as floats.

        The library writes the float in its shortest decimal form, the shortest text that reads back as the same float, rounds
        it half away from zero to the currency's decimal places, and parses it, so the same float is the same amount in every
        language: ``1.005`` is 1.01 EUR, though the float nearest 1.005 lies below it. The library refuses NaN and the
        infinities with ``MoneyError.NotFinite``, and an amount that does not fit in 64-bit minor units with
        ``MoneyError.Overflow``, in a ``MoneyError``.

        Args:
            value: The amount, as a float.
            currency: The currency.

        Returns:
            The amount.

        """
        with _errors.library_errors():
            return money_of(generated.money_from_f64(value=value, currency=currency.numeric_code))

    def plus(self, other: Money) -> Money:
        """
        Add other to this amount.

        The library refuses amounts in two currencies with ``MoneyError.CurrencyMismatch``, and a sum out of range with
        ``MoneyError.Overflow``, in a ``MoneyError``.

        Args:
            other: The amount to add.

        Returns:
            The sum.

        """
        # The library adds the minor units of two amounts in one currency, as this does, and the class refuses a sum out of range as
        # the library does, so only two currencies need a call, which gives the error.
        if self.currency == other.currency:
            return Money(minor_units=self.minor_units + other.minor_units, currency=self.currency)

        with _errors.library_errors():
            return money_of(generated.money_add(left=generated_money(self), right=generated_money(other)))

    def minus(self, other: Money) -> Money:
        """
        Subtract other from this amount.

        The library refuses amounts in two currencies with ``MoneyError.CurrencyMismatch``, and a difference out of range
        with ``MoneyError.Overflow``, in a ``MoneyError``.

        Args:
            other: The amount to subtract.

        Returns:
            The difference.

        """
        # As in plus, only two currencies need a call.
        if self.currency == other.currency:
            return Money(minor_units=self.minor_units - other.minor_units, currency=self.currency)

        with _errors.library_errors():
            return money_of(generated.money_subtract(left=generated_money(self), right=generated_money(other)))

    def is_zero(self) -> bool:
        """
        Tell whether the amount is zero.

        Returns:
            Whether it is zero.

        """
        return self.minor_units == 0

    def is_positive(self) -> bool:
        """
        Tell whether the amount is above zero.

        Returns:
            Whether it is above zero.

        """
        return self.minor_units > 0

    def is_negative(self) -> bool:
        """
        Tell whether the amount is below zero.

        Returns:
            Whether it is below zero.

        """
        return self.minor_units < 0

    def __add__(self, other: Money) -> Money:
        """
        Add other to this amount, as plus does.

        Args:
            other: The amount to add.

        Returns:
            The sum.

        """
        return self.plus(other)

    def __sub__(self, other: Money) -> Money:
        """
        Subtract other from this amount, as minus does.

        Args:
            other: The amount to subtract.

        Returns:
            The difference.

        """
        return self.minus(other)

    def __neg__(self) -> Money:
        """
        Negate the amount, subtracting it from zero as minus does.

        The library refuses the lowest amount, whose negation does not fit in 64-bit minor units, with ``MoneyError.Overflow``,
        in a ``MoneyError``.

        Returns:
            The amount with its sign turned.

        """
        return Money.zero(self.currency).minus(self)

    @override
    def __str__(self) -> str:
        """
        Write the amount as the library does.

        Returns:
            The text, such as ``"12.50 EUR"``.

        """
        return generated.money_format(generated_money(self))


def money_of(value: generated.Money) -> Money:
    """
    Convert the amount the generated module holds as value, without checking its range.

    Args:
        value: The generated amount.

    Returns:
        The amount.

    """
    # The class's own constructor checks the range, for an app's input; the library's amounts are 64-bit integers already.
    money: Final[Money] = object.__new__(Money)
    assign(money, 'minor_units', value.minor_units)
    assign(money, 'currency', currency_of(value.currency))

    return money


def generated_money(money: Money) -> generated.Money:
    """
    Convert money into the amount the generated module holds.

    Args:
        money: The amount.

    Returns:
        The generated amount.

    """
    return generated.Money(minor_units=money.minor_units, currency=money.currency.numeric_code)
