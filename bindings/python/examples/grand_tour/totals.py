"""Print sections 8 to 11 of the tour: the summary, removing a category, a new group currency, and settling up."""

import dataclasses
import functools
from collections.abc import Iterable
from typing import ClassVar, Final, assert_never, final, override

from eranos import (
    UNCATEGORISED,
    Category,
    CategoryTotal,
    CurrencyCode,
    CurrencyRate,
    EranosError,
    ExchangeRate,
    ExpenseGroup,
    ExpenseGroupError,
    GetsBackBalance,
    Member,
    MemberId,
    MemberSummary,
    Money,
    OwesBalance,
    SettledBalance,
    SettlementPlan,
    SettlementStrategy,
    Summary,
    Transfer,
)
from examples.grand_tour.tour import (
    Categories,
    PaymentRow,
    People,
    eur,
    name,
    october,
    print_balances,
    print_categories,
    print_entries,
    ron,
)
from examples.report import Row, message, print_lines, print_table, refusal, section

__all__: Final[tuple[str, ...]] = (
    'new_currency',
    'removing_a_category',
    'settling_up',
    'summary',
)


@final
@dataclasses.dataclass(frozen=True, slots=True, kw_only=True)
class _MemberCategoryRow(Row):
    """A row of the table of each member's consumption per category."""

    HEADERS: ClassVar[Final[tuple[str, ...]]] = ('Member', 'Food', 'Lodging', 'Getting around', 'Uncategorised')

    name: Final[str]
    """The member's first name."""

    food: Final[Money]
    """What the member consumed in Food."""

    lodging: Final[Money]
    """What the member consumed in Lodging."""

    transport: Final[Money]
    """What the member consumed in Getting around, which the group added as Transport."""

    uncategorised: Final[Money]
    """What the member consumed in the built-in category."""

    @override
    def cells(self) -> tuple[str, ...]:
        return self.name, str(self.food), str(self.lodging), str(self.transport), str(self.uncategorised)


@final
@dataclasses.dataclass(frozen=True, slots=True, kw_only=True)
class _StrategyRow(Row):
    """A row of the table of the strategies: a strategy, the strategy the settlement names, and the number of payments of its plan."""

    HEADERS: ClassVar[Final[tuple[str, ...]]] = ('Strategy', 'Computed by', 'Payments')

    strategy: Final[str]
    """The name of the strategy asked for."""

    computed_by: Final[str]
    """The name of the strategy the settlement names: the one asked for, or the one whose plan the adaptive strategy chose."""

    payments: Final[int]
    """The number of payments of the settlement's plan."""

    @override
    def cells(self) -> tuple[str, ...]:
        return self.strategy, self.computed_by, str(self.payments)


def _add_up(*, currency: CurrencyCode, amounts: Iterable[Money]) -> Money:
    """
    Add up amounts, all in currency, with the library's checks.

    Args:
        currency: The currency of every amount.
        amounts: The amounts.

    Returns:
        The sum, zero for no amounts.

    """
    return functools.reduce(Money.plus, amounts, initial=Money.zero(currency))


def _by_category(*, summary: Summary, member: MemberId) -> tuple[CategoryTotal, ...]:
    """
    Find what member consumed in each category.

    Args:
        summary: The group's summary.
        member: The member.

    Returns:
        The member's totals per category, none for a member the summary leaves out.

    """
    return next((entry.totals for entry in summary.member_category_totals if entry.member == member), ())


def _consumption_row(*, member: Member, summary: Summary, categories: Categories) -> _MemberCategoryRow:
    """
    Write the row of member among the consumptions per category.

    Args:
        member: The member.
        summary: The group's summary.
        categories: The categories the group adds.

    Returns:
        The row: the member's first name and what they consumed in each category.

    """
    return _MemberCategoryRow(
        name=member.first_name,
        food=summary.member_category_total(member_id=member.id, category_id=categories.food),
        lodging=summary.member_category_total(member_id=member.id, category_id=categories.lodging),
        transport=summary.member_category_total(member_id=member.id, category_id=categories.transport),
        uncategorised=summary.member_category_total(member_id=member.id, category_id=UNCATEGORISED),
    )


def summary(*, group: ExpenseGroup, people: People, categories: Categories) -> None:
    """
    Print section 8: what the group spent, each member's totals, and the spending per category.

    Args:
        group: The group.
        people: The members of the trip.
        categories: The categories the group adds.

    """
    section('8. The summary')
    summary: Final[Summary] = group.summary()
    print_lines(
        f'The group spent {summary.total_spent} in all. For each member, what they paid, what they',
        'consumed, the transfers they sent and received, and what is left:',
    )
    print_balances(group)
    print_lines('The spending per category:')
    print_categories(group)
    print_lines("And each member's consumption per category:")

    zero: Final[Money] = Money.zero(group.currency())
    print_table(
        kind=_MemberCategoryRow,
        rows=[_consumption_row(member=member, summary=summary, categories=categories) for member in group.members()],
        numbers_from=1,
    )

    assert summary.total_spent == eur('1222.90')

    ana: Final[MemberSummary] = summary.member(people.ana)
    assert ana.paid == eur('890.00')
    assert ana.received == eur('140.00')
    assert summary.member(people.bob).sent == eur('20.00')
    assert summary.member(people.dan).balance == GetsBackBalance(eur('12.55'))
    assert summary.member(people.eva).balance == OwesBalance(eur('42.60'))
    assert summary.category_total(categories.food) == eur('174.40')
    assert summary.category_total(categories.lodging) == eur('800.00')
    assert summary.category_total(categories.transport) == eur('188.50')
    assert summary.category_total(UNCATEGORISED) == eur('60.00')

    for found in summary.members:
        assert _add_up(currency=zero.currency, amounts=(entry.total for entry in _by_category(summary=summary, member=found.member))) == found.share

    assert _add_up(currency=zero.currency, amounts=(found.net for found in summary.members)).minor_units == 0


def removing_a_category(*, group: ExpenseGroup, categories: Categories) -> None:
    """
    Print section 9: remove a category, whose expenses move to the built-in one, which cannot be removed.

    Args:
        group: The group.
        categories: The categories the group adds.

    """
    section('9. Removing a category')
    removed: Final[Category] = group.remove_category(categories.transport)
    built_in: Final[EranosError | None] = refusal(lambda: group.remove_category(UNCATEGORISED))

    print_lines(
        f'Removing {removed.name} moves its expenses to Uncategorised and the category',
        'totals with them; no balance changes. The built-in category cannot be removed:',
        f'  error: {message(built_in)}',
    )
    print_categories(group)

    assert isinstance(built_in, ExpenseGroupError)
    assert built_in.failure == ExpenseGroupError.BuiltInCategory()
    assert group.category(categories.transport) is None
    assert group.summary().category_total(UNCATEGORISED) == eur('248.50')
    assert all(expense.category != categories.transport for expense in group.expenses())


def new_currency(*, group: ExpenseGroup, people: People) -> None:
    """
    Print section 10: move the group to lei, with the rate of the euro, and show every entry converted again.

    Args:
        group: The group.
        people: The members of the trip.

    """
    section('10. A new currency')
    euro: Final[CurrencyCode] = CurrencyCode('EUR')
    leu: Final[CurrencyCode] = CurrencyCode('RON')
    missing: Final[EranosError | None] = refusal(lambda: group.change_currency(currency=leu, rates=()))

    group.change_currency(currency=leu, rates=(CurrencyRate(currency=euro, rate=ExchangeRate('5')),))
    print_lines(
        'Home again, the group moves its books to RON. The change needs a rate into RON',
        'for every other currency in use, here only EUR, or it is refused:',
        f'  error: {message(missing)}',
        'Entries in EUR take the new rate, and the RON parking and cash become local:',
    )
    print_entries(group=group, shown=lambda _: True)
    print_lines(
        'Each entry keeps its currency and converts at the new rate. At 5 every share',
        'converts exactly, so each balance is five times what it was. The trip cost',
        f'{group.summary().total_spent}:',
    )
    print_balances(group)

    summary: Final[Summary] = group.summary()
    assert isinstance(missing, ExpenseGroupError)
    assert missing.failure == ExpenseGroupError.MissingExchangeRate(currency=euro)
    assert group.currency() == leu
    assert summary.total_spent == ron('6114.50')
    assert summary.member(people.dan).balance == GetsBackBalance(ron('62.75'))
    assert summary.member(people.eva).balance == OwesBalance(ron('213.00'))


def _strategy_name(strategy: SettlementStrategy) -> str:
    """
    Name strategy as the apps show it.

    Args:
        strategy: The strategy.

    Returns:
        The name, such as ``"MinimumTransfers"``.

    """
    match strategy:
        case SettlementStrategy.Adaptive:
            return 'Adaptive'
        case SettlementStrategy.MinimumTransfers:
            return 'MinimumTransfers'
        case SettlementStrategy.Greedy:
            return 'Greedy'
        case SettlementStrategy.Direct:
            return 'Direct'
        case _:
            assert_never(strategy)


def settling_up(group: ExpenseGroup) -> None:
    """
    Print section 11: the payments of each strategy, and the minimum plan, recorded as transfers.

    Args:
        group: The group.

    """
    section('11. Settling up')
    counts: Final[list[_StrategyRow]] = []

    for strategy in SettlementStrategy:
        settlement = group.settlement(strategy)

        # The group's open balances are well within the adaptive strategy's limit, so it settles them exactly.
        computed_by = SettlementStrategy.MinimumTransfers if strategy is SettlementStrategy.Adaptive else strategy
        assert settlement.strategy == computed_by

        counts.append(
            _StrategyRow(
                strategy=_strategy_name(strategy),
                computed_by=_strategy_name(settlement.strategy),
                payments=len(settlement.payments),
            )
        )

    print_lines(
        'Each strategy turns the balances into payments: the direct one pays back every',
        "pair's own debts, greedy pays the largest amounts first, the minimum one finds",
        'the fewest payments, and the adaptive one finds the fewest while that is quick',
        "and greedy's beyond, naming the strategy whose plan it chose.",
    )
    print_table(kind=_StrategyRow, rows=counts, numbers_from=2)

    plan: Final[SettlementPlan] = group.settlement(SettlementStrategy.MinimumTransfers)
    print_lines('The group follows the minimum plan:')
    print_table(
        kind=PaymentRow,
        rows=[
            PaymentRow(sender=name(group=group, member=payment.sender), receiver=name(group=group, member=payment.receiver), amount=payment.amount)
            for payment in plan.payments
        ],
        numbers_from=2,
    )

    for payment in plan.payments:
        group.add_transfer(Transfer.from_payment(payment=payment, date=october(day=7)))

    print_lines('Each payment, once made, is recorded as a transfer, and every balance is settled:')
    print_balances(group)

    assert len(group.settlement(SettlementStrategy.Greedy).payments) == 0
    assert len(plan.payments) == 4
    assert all(found.balance == SettledBalance() for found in group.summary().members)
