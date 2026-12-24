"""Cross values to and from the generated module where its types say less than its values hold."""

from collections.abc import Callable
from typing import Final


def variant[Kind](kind: type[Kind], value: object) -> Kind:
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


def optional[Value, Converted](value: Value | None, convert: Callable[[Value], Converted]) -> Converted | None:
    """
    Convert value with convert, if present.

    Args:
        value: The generated value, or none.
        convert: What converts it.

    Returns:
        The converted value, or none.

    """
    return None if value is None else convert(value)


def fitting(value: int, bits: int, refused: int) -> int:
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
