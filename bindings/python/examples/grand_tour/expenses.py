"""Print section 4 of the tour: an expense for every way of dividing one, with each member's payment and consumption."""

import dataclasses
from collections.abc import Sequence
from typing import ClassVar, Final, assert_never, final, override

from eranos import (
    AmountsSplit,
    EqualSplit,
    Expense,
    ExpenseGroup,
    ExpenseId,
    ExpenseItem,
    ExpenseShares,
    ExpenseSplit,
    FixedTip,
    ItemisedExpenseSplit,
    LocalCost,
    MemberAmount,
    MemberId,
    MemberParts,
    MemberPercentage,
    MemberShare,
    Money,
    Parts,
    PartsSplit,
    Percentage,
    PercentageTip,
    PercentagesSplit,
    Quantity,
    Split,
    TimeOfDay,
    TipDistribution,
    TipRule,
    TipValue,
    WholeExpenseSplit,
)
from examples.grand_tour.tour import Categories, People, cell, eur, name, october
from examples.report import Row, names, print_lines, print_table, section

__all__: Final[tuple[str, ...]] = ('expenses',)


@final
@dataclasses.dataclass(frozen=True, slots=True, kw_only=True)
class _Expenses:
    """The seven expenses, one for every way of dividing one."""

    apartment: Final[ExpenseId]
    """The apartment, divided by percentage."""

    fado: Final[ExpenseId]
    """The fado night, item by item, with two payers and a tip."""

    groceries: Final[ExpenseId]
    """The groceries, divided equally."""

    museum: Final[ExpenseId]
    """The museum, with two payers."""

    seafood: Final[ExpenseId]
    """The seafood dinner, divided by parts."""

    tour: Final[ExpenseId]
    """The tuk-tuk tour, with a fixed tip."""

    train: Final[ExpenseId]
    """The train to Porto, divided by exact amounts."""


@final
@dataclasses.dataclass(frozen=True, slots=True, kw_only=True)
class _ShareRow(Row):
    """A row of the table of shares: an expense, how it divides, and every involved member's payment and consumption."""

    HEADERS: ClassVar[Final[tuple[str, ...]]] = ('Expense', 'Split', 'Member', 'Paid', 'Consumed')

    expense: Final[str]
    """The expense's name."""

    how: Final[str]
    """How the expense divides, in a few words."""

    members: Final[str]
    """The involved members' first names, a line each."""

    paid: Final[str]
    """What each member paid, a line each, blank for a member who paid nothing."""

    consumed: Final[str]
    """What each member consumed, a line each."""

    @override
    def cells(self) -> tuple[str, ...]:
        return self.expense, self.how, self.members, self.paid, self.consumed


@final
@dataclasses.dataclass(frozen=True, slots=True, kw_only=True)
class _ItemRow(Row):
    """A row of the table of an itemised expense's lines."""

    HEADERS: ClassVar[Final[tuple[str, ...]]] = ('Item', 'Shared by', 'Quantity', 'Unit price', 'Line total')

    name: Final[str]
    """What the line is."""

    shared_by: Final[str]
    """Who had it."""

    quantity: Final[Quantity]
    """How many were ordered."""

    unit_price: Final[Money]
    """What one costs."""

    line_total: Final[Money]
    """The unit price times the quantity, as the library works it out."""

    @override
    def cells(self) -> tuple[str, ...]:
        return self.name, self.shared_by, str(self.quantity), str(self.unit_price), str(self.line_total)


def _divided(split: Split) -> str:
    """
    Tell how a whole expense's amount divides, in a word or two.

    Args:
        split: How the amount divides.

    Returns:
        The words, such as ``"by parts"``.

    """
    match split:
        case EqualSplit():
            return 'equally'
        case PartsSplit():
            return 'by parts'
        case PercentagesSplit():
            return 'by percentage'
        case AmountsSplit():
            return 'by amounts'
        case _:
            assert_never(split)


def _worth(value: TipValue) -> str:
    """
    Write what a tip is worth: its amount or its percentage.

    Args:
        value: What the tip is worth.

    Returns:
        The text, such as ``"10%"``.

    """
    match value:
        case PercentageTip(percentage=percentage):
            return str(percentage)
        case FixedTip(amount=amount):
            return str(amount)
        case _:
            assert_never(value)


def _shared(distribution: TipDistribution) -> str:
    """
    Tell how a tip is shared among an expense's participants.

    Args:
        distribution: How the tip divides.

    Returns:
        The words, such as ``"equally"``.

    """
    match distribution:
        case TipDistribution.Proportional:
            return 'in proportion to what each member ordered'
        case TipDistribution.Equal:
            return 'equally'
        case _:
            assert_never(distribution)


def _how(expense: Expense) -> str:
    """
    Tell how expense divides, in a few words.

    Args:
        expense: The expense.

    Returns:
        The words, such as ``"equally, 2 payers"``.

    """
    split: Final[ExpenseSplit] = expense.split

    match split:
        case WholeExpenseSplit(split=whole):
            divided = _divided(whole)
        case ItemisedExpenseSplit(items=items):
            divided = f'{len(items)} items'
        case _:
            assert_never(split)

    count: Final[int] = len(expense.payers.members)
    payers: Final[str] = '' if count == 1 else f', {count} payers'
    worth: Final[str] = '' if expense.tip_amount().minor_units == 0 else f', {_worth(expense.tip.value)} tip'

    return divided + payers + worth


def _share_row(*, group: ExpenseGroup, expense_id: ExpenseId) -> _ShareRow | None:
    """
    Write the row of an expense among the shares: every involved member's payment and consumption.

    Args:
        group: The group.
        expense_id: The expense's identifier.

    Returns:
        The row, or none for an expense the group does not hold.

    """
    expense: Final[Expense | None] = group.expense(expense_id)
    shares: Final[ExpenseShares | None] = group.expense_shares(expense_id)

    if expense is None or shares is None:
        return None

    return _ShareRow(
        expense=expense.name,
        how=_how(expense),
        members=cell(name(group=group, member=share.member) for share in shares.members),
        paid=cell('' if share.paid.minor_units == 0 else str(share.paid) for share in shares.members),
        consumed=cell(str(share.share) for share in shares.members),
    )


def _print_shares(*, group: ExpenseGroup, expenses: Sequence[ExpenseId]) -> None:
    """
    Print each of expenses, with every involved member's payment and consumption.

    Args:
        group: The group.
        expenses: The expenses' identifiers.

    """
    print_table(
        kind=_ShareRow,
        rows=[row for expense_id in expenses if (row := _share_row(group=group, expense_id=expense_id)) is not None],
        numbers_from=3,
    )


def _print_items(*, group: ExpenseGroup, expense: Expense) -> None:
    """
    Print the lines of an itemised expense, and nothing for another.

    Args:
        group: The group.
        expense: The expense.

    """
    split: Final[ExpenseSplit] = expense.split

    if not isinstance(split, ItemisedExpenseSplit):
        return

    print_table(
        kind=_ItemRow,
        rows=[
            _ItemRow(
                name=item.name,
                shared_by=names(group=group, members=item.split.members),
                quantity=item.quantity,
                unit_price=item.unit_price,
                line_total=item.line_total(),
            )
            for item in split.items
        ],
        numbers_from=2,
    )


def _fado_items(people: People) -> tuple[ExpenseItem, ...]:
    """
    Write the receipt of the fado night: every line with its own split.

    Args:
        people: The members of the trip.

    Returns:
        The lines of the bill.

    """
    one: Final[Parts] = Parts.parse('1')

    return (
        ExpenseItem(
            name='Vinho verde', unit_price=eur('12.00'), split=EqualSplit((people.ana, people.bob, people.dan)), quantity=Quantity.whole(units=2)
        ),
        ExpenseItem(name='Bacalhau', unit_price=eur('18.00'), split=EqualSplit((people.carol,))),
        ExpenseItem(
            name='Custard tarts',
            unit_price=eur('1.50'),
            split=PartsSplit(
                (
                    MemberParts(member=people.ana, parts=one),
                    MemberParts(member=people.bob, parts=one),
                    MemberParts(member=people.carol, parts=one),
                    MemberParts(member=people.dan, parts=one),
                    MemberParts(member=people.eva, parts=Parts.parse('2')),
                )
            ),
            quantity=Quantity.whole(units=6),
        ),
        ExpenseItem(name='Juice', unit_price=eur('3.00'), split=EqualSplit((people.eva,))),
    )


def _add_expenses(*, group: ExpenseGroup, people: People, categories: Categories) -> _Expenses:
    """
    Add one expense for every way of dividing one.

    The expenses are added in the order the report lists them, which gives each its identifier.

    Args:
        group: The group.
        people: The members of the trip.
        categories: The categories the group adds.

    Returns:
        The expenses' identifiers.

    """
    ana: Final[MemberId] = people.ana
    bob: Final[MemberId] = people.bob
    carol: Final[MemberId] = people.carol
    dan: Final[MemberId] = people.dan
    eva: Final[MemberId] = people.eva
    one: Final[Parts] = Parts.parse('1')
    groceries: Final[ExpenseId] = group.add_expense(
        Expense.create(
            name='Groceries',
            cost=LocalCost(eur('10.00')),
            payers=EqualSplit((ana,)),
            split=WholeExpenseSplit(EqualSplit((ana, bob, carol))),
            date=october(day=1),
            category=categories.food,
        )
    )
    apartment: Final[ExpenseId] = group.add_expense(
        Expense.create(
            name='Apartment',
            cost=LocalCost(eur('800.00')),
            payers=EqualSplit((ana,)),
            split=WholeExpenseSplit(
                PercentagesSplit(
                    (
                        MemberPercentage(member=ana, percentage=Percentage.parse('25')),
                        MemberPercentage(member=bob, percentage=Percentage.parse('25')),
                        MemberPercentage(member=carol, percentage=Percentage.parse('35')),
                        MemberPercentage(member=dan, percentage=Percentage.parse('15')),
                    )
                )
            ),
            date=october(day=1),
            category=categories.lodging,
        )
    )
    seafood: Final[ExpenseId] = group.add_expense(
        Expense.create(
            name='Seafood dinner',
            cost=LocalCost(eur('90.00')),
            payers=EqualSplit((carol,)),
            split=WholeExpenseSplit(
                PartsSplit(
                    (
                        MemberParts(member=ana, parts=one),
                        MemberParts(member=bob, parts=one),
                        MemberParts(member=carol, parts=one),
                        MemberParts(member=dan, parts=one),
                        MemberParts(member=eva, parts=Parts.parse('0.5')),
                    )
                )
            ),
            date=october(day=2),
            category=categories.food,
        )
    )
    train: Final[ExpenseId] = group.add_expense(
        Expense.create(
            name='Train to Porto',
            cost=LocalCost(eur('88.50')),
            payers=EqualSplit((bob,)),
            split=WholeExpenseSplit(
                AmountsSplit(
                    (
                        MemberAmount(member=ana, amount=eur('24.50')),
                        MemberAmount(member=bob, amount=eur('24.50')),
                        MemberAmount(member=carol, amount=eur('24.50')),
                        MemberAmount(member=eva, amount=eur('15.00')),
                    )
                )
            ),
            date=october(day=3),
            category=categories.transport,
        )
    )
    museum: Final[ExpenseId] = group.add_expense(
        Expense.create(
            name='Museum',
            cost=LocalCost(eur('60.00')),
            payers=EqualSplit((ana, bob)),
            split=WholeExpenseSplit(EqualSplit((ana, bob, carol, dan))),
            date=october(day=3),
        )
    )
    fado: Final[ExpenseId] = group.add_expense(
        Expense.create(
            name='Fado night',
            cost=LocalCost(eur('54.00')),
            payers=AmountsSplit((MemberAmount(member=carol, amount=eur('39.40')), MemberAmount(member=dan, amount=eur('20.00')))),
            split=ItemisedExpenseSplit(_fado_items(people)),
            date=october(day=4),
            tip=TipRule(value=PercentageTip(Percentage.parse('10'))),
            time=TimeOfDay(22, 15),
            category=categories.food,
            note='Tasca do Chico',
        )
    )
    tour: Final[ExpenseId] = group.add_expense(
        Expense.create(
            name='Tuk-tuk tour',
            cost=LocalCost(eur('45.00')),
            payers=EqualSplit((dan,)),
            split=WholeExpenseSplit(EqualSplit((ana, bob, carol, dan, eva))),
            date=october(day=5),
            tip=TipRule(value=FixedTip(eur('5.00')), distribution=TipDistribution.Equal),
            category=categories.transport,
        )
    )

    return _Expenses(apartment=apartment, fado=fado, groceries=groceries, museum=museum, seafood=seafood, tour=tour, train=train)


def _share(*, group: ExpenseGroup, expense_id: ExpenseId, member: MemberId) -> MemberShare | None:
    """
    Find what member paid and consumed of the expense expense_id.

    Args:
        group: The group.
        expense_id: The expense's identifier.
        member: The member.

    Returns:
        The member's share, or none for an expense the group does not hold or a member it does not involve.

    """
    shares: Final[ExpenseShares | None] = group.expense_shares(expense_id)

    return None if shares is None else next((share for share in shares.members if share.member == member), None)


def _consumed(*, group: ExpenseGroup, expense_id: ExpenseId, member: MemberId) -> Money | None:
    """
    Find what member consumed of the expense expense_id.

    Args:
        group: The group.
        expense_id: The expense's identifier.
        member: The member.

    Returns:
        The member's consumption, or none for an expense the group does not hold or a member it does not involve.

    """
    share: Final[MemberShare | None] = _share(group=group, expense_id=expense_id, member=member)

    return None if share is None else share.share


def _print_fado(*, group: ExpenseGroup, fado: Expense) -> None:
    """
    Print how the fado night's tip was shared, and its receipt.

    Args:
        group: The group.
        fado: The fado night.

    """
    tip: Final[TipRule] = fado.tip
    print_lines(
        "The groceries' 10.00 EUR did not divide into thirds, so one member consumed the",
        "leftover cent; the expense's identifier picks which, so it moves from expense to",
        f'expense. The fado night, at {fado.time or ""} on {fado.date} at {fado.note or ""}, was itemised; its',
        f'{_worth(tip.value)} tip of {fado.tip_amount()} was shared {_shared(tip.distribution)}:',
    )
    _print_items(group=group, expense=fado)
    print_lines("The tuk-tuk's fixed 5.00 EUR tip was shared equally instead.")


def expenses(*, group: ExpenseGroup, people: People, categories: Categories) -> ExpenseId:
    """
    Print section 4: add an expense for every way of dividing one, and show each member's payment and consumption.

    Args:
        group: The group.
        people: The members of the trip.
        categories: The categories the group adds.

    Returns:
        The seafood dinner, which section 6 corrects.

    """
    section('4. Expenses, one for every way of dividing')
    added: Final[_Expenses] = _add_expenses(group=group, people=people, categories=categories)
    print_lines(
        'Seven expenses cover every way of dividing one: equally, by percentage, by parts',
        '(Eva counts as half), by exact amounts, with two payers, item by item, and with a',
        "tip. Every member's consumption adds up to the expense's total, to the cent:",
    )
    _print_shares(group=group, expenses=(added.groceries, added.apartment, added.seafood, added.train, added.museum, added.fado, added.tour))

    fado_expense: Final[Expense | None] = group.expense(added.fado)
    assert fado_expense is not None, 'the fado night was added'

    _print_fado(group=group, fado=fado_expense)

    thirds: Final[Sequence[int]] = sorted(
        share.minor_units
        for member in (people.ana, people.bob, people.carol)
        if (share := _consumed(group=group, expense_id=added.groceries, member=member)) is not None
    )
    assert thirds == [333, 333, 334]
    assert _consumed(group=group, expense_id=added.apartment, member=people.carol) == eur('280.00')
    assert _consumed(group=group, expense_id=added.seafood, member=people.eva) == eur('10.00')
    assert _consumed(group=group, expense_id=added.train, member=people.eva) == eur('15.00')

    bob_at_the_museum: Final[MemberShare | None] = _share(group=group, expense_id=added.museum, member=people.bob)
    assert bob_at_the_museum is not None
    assert bob_at_the_museum.paid == eur('30.00')
    assert _consumed(group=group, expense_id=added.museum, member=people.dan) == eur('15.00')

    museum_expense: Final[Expense | None] = group.expense(added.museum)
    assert museum_expense is not None
    assert len(museum_expense.members()) == 4
    assert fado_expense.total() == eur('59.40')
    assert fado_expense.tip_amount() == eur('5.40')
    assert _consumed(group=group, expense_id=added.fado, member=people.carol) == eur('21.45')
    assert _consumed(group=group, expense_id=added.fado, member=people.eva) == eur('6.60')
    assert _consumed(group=group, expense_id=added.tour, member=people.eva) == eur('10.00')

    return added.seafood
