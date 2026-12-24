"""Print what every port prints its report with: the headings and the tables of the Rust examples, and the helpers the ports share."""

from collections.abc import Callable, Iterable, Sequence
from typing import ClassVar, Final, Protocol, assert_never

from eranos import EranosError, ExpenseGroup, MemberId

__all__: Final[tuple[str, ...]] = (
    'Row',
    'message',
    'names',
    'print_lines',
    'print_table',
    'refusal',
    'section',
    'status',
    'title',
)


def print_lines(*lines: str) -> None:
    """
    Print lines, one below the other.

    Args:
        *lines: The lines.

    """
    print('\n'.join(lines))


def title(text: str) -> None:
    """
    Print text with a double line under it, as an example opens.

    Args:
        text: The title.

    """
    print_lines(text, '═' * len(text))


def section(text: str) -> None:
    """
    Print a section heading with a line under it, after a blank line.

    Args:
        text: The heading.

    """
    print_lines('', text, '─' * len(text))


class Row(Protocol):
    """
    A row of a report's table, as the Rust example's row type derives it with tabled.

    A row type names its columns once: HEADERS holds the headings the Rust type renames its fields to, in the order the Rust
    type declares them, and cells writes the fields in that order.

    """

    __slots__ = ()

    HEADERS: ClassVar[tuple[str, ...]]
    """The heading of each column, in the order the columns are printed."""

    def cells(self) -> tuple[str, ...]:
        """
        Write the row's cells, as the Rust example writes its fields.

        Returns:
            The text of each column, in the order of HEADERS.

        """
        ...


def print_table[TableRow: Row](*, kind: type[TableRow], rows: Iterable[TableRow], numbers_from: int) -> None:
    """
    Print rows under the headings of kind with rounded borders, as the Rust examples' tables are printed.

    The columns from numbers_from on are right-aligned, and a cell of several lines makes its row as tall as its tallest
    cell. A width counts code points, since the reports keep to characters one column wide.

    Args:
        kind: The type of the rows, which names the columns; a table without rows still prints them.
        rows: The rows.
        numbers_from: The first column whose cells are right-aligned.

    """
    table: Final[Sequence[list[list[str]]]] = [[cell.split('\n') for cell in row] for row in (kind.HEADERS, *(row.cells() for row in rows))]
    widths: Final[Sequence[int]] = [max(len(line) for row in table for line in row[column]) for column in range(len(kind.HEADERS))]

    def border(*, left: str, middle: str, right: str) -> str:
        return left + middle.join('─' * (width + 2) for width in widths) + right

    def aligned(*, column: int, text: str) -> str:
        return text.rjust(widths[column]) if numbers_from <= column else text.ljust(widths[column])

    def lines(row: list[list[str]]) -> list[str]:
        height: Final[int] = max(len(cell) for cell in row)
        padded: Final[Sequence[list[str]]] = [cell + [''] * (height - len(cell)) for cell in row]

        return ['│' + ''.join(f' {aligned(column=column, text=cell[index])} │' for column, cell in enumerate(padded)) for index in range(height)]

    header: Final[Sequence[str]] = lines(table[0])
    body: Final[Sequence[str]] = [line for row in table[1:] for line in lines(row)]

    print_lines(
        border(left='╭', middle='┬', right='╮'), *header, border(left='├', middle='┼', right='┤'), *body, border(left='╰', middle='┴', right='╯')
    )


def names(*, group: ExpenseGroup, members: Iterable[MemberId]) -> str:
    """
    Join the first names of members in group with commas, writing ``?`` for one the group does not hold.

    Args:
        group: The group.
        members: The members.

    Returns:
        The names, such as ``"Ana, Bob"``.

    """
    return ', '.join(member.first_name if (member := group.member(identifier)) is not None else '?' for identifier in members)


def refusal(change: Callable[[], object]) -> EranosError | None:
    """
    Tell what the library refuses change with.

    Args:
        change: The call to make.

    Returns:
        The library's error, or none for a change it accepts.

    """
    try:
        change()
    except EranosError as error:
        return error

    return None


def message(refused: EranosError | None) -> str:
    """
    Write the message of refused.

    Args:
        refused: What the library refused a change with, or none.

    Returns:
        The library's message, or ``"accepted"``.

    """
    return 'accepted' if refused is None else str(refused)


def status(archived: bool | None) -> str:
    """
    Name where a member stands in a group from whether they are archived.

    Args:
        archived: Whether the member is archived, or none for a member the group does not hold.

    Returns:
        ``"archived"``, ``"active"``, or ``"not in the group"``.

    """
    match archived:
        case True:
            return 'archived'
        case False:
            return 'active'
        case None:
            return 'not in the group'
        case _:
            assert_never(archived)
