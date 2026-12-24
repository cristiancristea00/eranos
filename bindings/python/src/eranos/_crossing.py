"""Cross values to and from the generated module where its types say less than its values hold."""

from collections.abc import Callable
from typing import Any, Final

__all__: Final[tuple[str, ...]] = (
    'assign',
    'fitting',
    'optional',
    'variant',
)


assign: Final[Callable[[object, str, Any], None]] = object.__setattr__
"""
Assign a value's attribute by its name, past a frozen dataclass's refusal and without the class's constructor.

The functions that convert what the library gives make their value with ``object.__new__`` and fill it with this, as the constructor
of a frozen dataclass does, so no check that the class makes of an app's input runs again on the library's answer. Its arguments go by
position, since ``object.__setattr__`` accepts no keywords, and a function that did would add a call for each field of each value read.
"""


def variant[Kind](*, kind: type[Kind], value: object) -> Kind:
    """
    Narrow value, a case of the generated data enum kind, to the enum.

    The generated module makes each case a subclass of its enum after it defines them, which a type checker cannot follow;
    at run time the check holds for every case.

    Args:
        kind: The generated data enum.
        value: A case of it.

    Returns:
        The case, as the enum.

    """
    assert isinstance(value, kind)

    return value


def optional[Value, Converted](*, value: Value | None, convert: Callable[[Value], Converted]) -> Converted | None:
    """
    Convert value with convert, if present.

    Args:
        value: The generated value, or none.
        convert: What converts it.

    Returns:
        The converted value, or none.

    """
    return None if value is None else convert(value)


def fitting(*, value: int, bits: int, refused: int) -> int:
    """
    Give value as the library can take it.

    The generated module raises a ``ValueError`` of its own for an integer that does not fit its type, before the library
    checks the value. One the library refuses in its place raises the library's error.

    Args:
        value: The integer.
        bits: The width of the signed type that carries it.
        refused: An integer the library refuses as it would refuse value.

    Returns:
        The value when it fits the type, and refused otherwise.

    """
    limit: Final[int] = 1 << (bits - 1)

    return value if -limit <= value < limit else refused
