"""Name the currencies an amount can be in: those of ISO 4217 with minor units, as the library lists them."""

import functools
from collections.abc import Mapping
from typing import Final, final, override

# The module of errors, not its function: its conversions make currencies, so whichever of this module and it is
# imported first finds the other partly run.
from eranos import _errors
from eranos._crossing import assign
from eranos._internal import eranos as generated

__all__: Final[tuple[str, ...]] = (
    'CurrencyCode',
    'currency_of',
)


@final
@functools.total_ordering
class CurrencyCode:
    """
    A currency with minor units, as ISO 4217 lists it: the only currencies an amount can be in.

    An app makes a currency from its code, which names one of the currencies the library lists; a currency the library
    answers with, in an amount, as a group's currency, or in a failure, is the listed one. Currencies compare, hash, and
    order by code.
    """

    __slots__: Final[tuple[str, ...]] = ('_details',)

    def __init__(self, code: str) -> None:
        """
        Look up the currency of the ISO 4217 code code.

        The library refuses a code that names no currency with minor units with ``MoneyError.UnknownCurrency``, in a
        ``MoneyError``.

        Args:
            code: The three-letter code: ``"EUR"``.

        """
        listed: Final[CurrencyCode] = _BY_CODE.get(code) or _looked_up(code)
        # The listed currency is of this class, and nothing changes its details, so the two share them.
        self._details: Final[generated.CurrencyDetails] = listed._details  # ruff: ignore[private-member-access]

    @classmethod
    def all(cls) -> tuple[CurrencyCode, ...]:
        """
        List every currency with minor units, by code.

        Returns:
            The currencies.

        """
        return tuple(_BY_CODE.values())

    @property
    def code(self) -> str:
        """The three-letter code, such as ``"EUR"``."""
        return self._details.code

    @property
    def name(self) -> str:
        """The English name, such as ``"Euro"``."""
        return self._details.name

    @property
    def numeric_code(self) -> int:
        """The three-digit numeric code, 978 for the euro."""
        return self._details.numeric_code

    @property
    def decimal_places(self) -> int:
        """How many decimal places its minor unit has, 2 for the euro and 0 for the yen."""
        return self._details.decimal_places

    @override
    def __eq__(self, other: object) -> bool:
        """
        Tell whether other is the currency of the same code.

        Args:
            other: The object to compare.

        Returns:
            Whether the two are equal.

        """
        return isinstance(other, CurrencyCode) and self._details.code == other._details.code

    @override
    def __hash__(self) -> int:
        """
        Hash the code.

        Returns:
            The hash.

        """
        return hash(self._details.code)

    def __lt__(self, other: object) -> bool:
        """
        Tell whether this currency's code comes before other's.

        Args:
            other: The currency to compare.

        Returns:
            Whether this one orders first, or ``NotImplemented`` for an object that is not a currency, on which ``<`` raises
            ``TypeError``.

        """
        if not isinstance(other, CurrencyCode):
            return NotImplemented

        return self._details.code < other._details.code

    @override
    def __repr__(self) -> str:
        """
        Write the call that makes the currency.

        Returns:
            The text, such as ``"CurrencyCode('EUR')"``.

        """
        return f'CurrencyCode({self._details.code!r})'

    @override
    def __str__(self) -> str:
        """
        Write the code.

        Returns:
            The text, such as ``"EUR"``.

        """
        return self._details.code


def _looked_up(code: str) -> CurrencyCode:
    """
    Look up the currency of the ISO 4217 code code in the library, which reads it in either case and refuses a code that names none.

    Args:
        code: The code.

    Returns:
        The listed currency.

    """
    with _errors.library_errors():
        return currency_of(generated.currency_parse(code))


def _holding(details: generated.CurrencyDetails) -> CurrencyCode:
    """
    Make the currency that holds details, without looking its code up.

    Args:
        details: The generated details.

    Returns:
        The currency.

    """
    currency: Final[CurrencyCode] = object.__new__(CurrencyCode)
    assign(currency, '_details', details)

    return currency


_BY_CODE: Final[Mapping[str, CurrencyCode]] = frozendict({details.code: _holding(details) for details in generated.currencies()})
"""Every currency the library lists, by its code."""

_BY_NUMERIC_CODE: Final[Mapping[int, CurrencyCode]] = frozendict({currency.numeric_code: currency for currency in _BY_CODE.values()})
"""The same currencies by their numeric codes, as which they cross: the objects the amounts, groups, and failures of the library's answers hold."""


def currency_of(numeric_code: int) -> CurrencyCode:
    """
    Find the currency that crosses as numeric_code, without a call of the library.

    Args:
        numeric_code: The numeric code of a currency the library lists.

    Returns:
        The listed currency.

    """
    return _BY_NUMERIC_CODE[numeric_code]
