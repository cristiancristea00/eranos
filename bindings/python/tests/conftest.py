"""Share the group the tests read and change: Ana and Bob, who share a flat, its food, a dinner, and a repayment."""

import dataclasses
from collections.abc import Iterator
from typing import Final, final

import pytest

from eranos import (
    CalendarDate,
    Category,
    CategoryId,
    CurrencyCode,
    EqualSplit,
    Expense,
    ExpenseId,
    ExpenseGroup,
    Language,
    LocalCost,
    Member,
    MemberId,
    Money,
    Transfer,
    TransferId,
    WholeExpenseSplit,
)

__all__: Final[tuple[str, ...]] = (
    'Flat',
    'flat',
)


@final
@dataclasses.dataclass(frozen=True, slots=True, kw_only=True)
class Flat:
    """A group of two, Ana and Bob, with a category, an expense, and a transfer, and the identifiers they were made with."""

    group: Final[ExpenseGroup]
    """The group."""

    euro: Final[CurrencyCode]
    """The group currency."""

    day: Final[CalendarDate]
    """The day of every entry."""

    ana: Final[MemberId]
    """Ana, who paid the dinner and received the repayment."""

    bob: Final[MemberId]
    """Bob, who shared the dinner and sent the repayment."""

    food: Final[CategoryId]
    """The food category, which the dinner is in."""

    dinner: Final[ExpenseId]
    """The dinner of 30.00 EUR that Ana paid for the two of them."""

    repayment: Final[TransferId]
    """The 10.00 EUR that Bob sent Ana."""

    def euros(self, cents: int) -> Money:
        """
        Make an amount of euros from its cents.

        Args:
            cents: The amount in cents.

        Returns:
            The amount.

        """
        return Money(minor_units=cents, currency=self.euro)

    def expense(self, *, name: str, payer: MemberId, members: tuple[MemberId, ...]) -> Expense:
        """
        Make an expense of 30.00 EUR, called name, that payer paid and members share equally, under a generated identifier.

        Args:
            name: What it was.
            payer: Who paid it.
            members: Who share it.

        Returns:
            The expense, to add.

        """
        return Expense.create(
            name=name,
            cost=LocalCost(self.euros(cents=3000)),
            payers=EqualSplit((payer,)),
            split=WholeExpenseSplit(EqualSplit(members)),
            date=self.day,
        )


@pytest.fixture
def flat() -> Iterator[Flat]:
    """
    Make the flat: its group, members, category, dinner, and repayment.

    Yields:
        The flat, whose group is freed after the test.

    """
    euro: Final[CurrencyCode] = CurrencyCode('EUR')
    day: Final[CalendarDate] = CalendarDate(2026, 9, 23)

    with ExpenseGroup.create(name='Flat', currency=euro, note='Rent', language=Language('pt-pt')) as group:
        ana: Final[MemberId] = group.add_member(Member.create(first_name='Ana'))
        bob: Final[MemberId] = group.add_member(Member.create(first_name='Bob'))
        food: Final[CategoryId] = group.add_category(Category.create(name='Food'))
        dinner: Final[ExpenseId] = group.add_expense(
            Expense.create(
                name='Dinner',
                cost=LocalCost(Money(minor_units=3000, currency=euro)),
                payers=EqualSplit((ana,)),
                split=WholeExpenseSplit(EqualSplit((ana, bob))),
                date=day,
                category=food,
            )
        )
        repayment: Final[TransferId] = group.add_transfer(
            Transfer.create(sender=bob, receiver=ana, cost=LocalCost(Money(minor_units=1000, currency=euro)), date=day)
        )

        yield Flat(group=group, euro=euro, day=day, ana=ana, bob=bob, food=food, dinner=dinner, repayment=repayment)
