"""Hold what a group adds up: its summary, each expense's shares, and the payments that settle it."""

import dataclasses
import enum
from collections.abc import Callable, Mapping
from typing import Any, Final, assert_never, final, override

from eranos._identifiers import CategoryId, MemberId
from eranos._internal import eranos as generated
from eranos._money import Money, generated_money, money_of
from eranos._crossing import variant

__all__: Final[tuple[str, ...]] = (
    'Balance',
    'CategoryTotal',
    'ExpenseShares',
    'GetsBackBalance',
    'MemberCategoryTotals',
    'MemberShare',
    'MemberSummary',
    'OwesBalance',
    'Payment',
    'SettledBalance',
    'SettlementPlan',
    'SettlementStrategy',
    'Summary',
    'expense_shares_of',
    'generated_strategy',
    'settlement_of',
    'summary_of',
)


@final
@dataclasses.dataclass(frozen=True, slots=True)
class OwesBalance:
    """A member who owes the others amount."""

    amount: Final[Money]
    """What the member owes."""

    @override
    def __str__(self) -> str:
        """
        Write the balance as the library does.

        Returns:
            The text, such as ``"owes 12.00 EUR"``.

        """
        return _balance_text(self)


@final
@dataclasses.dataclass(frozen=True, slots=True)
class SettledBalance:
    """A member who owes nothing and is owed nothing."""

    @override
    def __str__(self) -> str:
        """
        Write the balance as the library does.

        Returns:
            The text, such as ``"settled"``.

        """
        return _balance_text(self)


@final
@dataclasses.dataclass(frozen=True, slots=True)
class GetsBackBalance:
    """A member whom the others owe amount."""

    amount: Final[Money]
    """What the others owe the member."""

    @override
    def __str__(self) -> str:
        """
        Write the balance as the library does.

        Returns:
            The text, such as ``"gets back 12.00 EUR"``.

        """
        return _balance_text(self)


type Balance = OwesBalance | SettledBalance | GetsBackBalance
"""Where a member stands: owing, settled, or owed."""


def _balance_text(balance: Balance) -> str:
    """
    Write balance as the library does.

    Args:
        balance: The balance.

    Returns:
        The text: ``"owes 12.00 EUR"``, ``"settled"``, or ``"gets back 12.00 EUR"``.

    """
    match balance:
        case OwesBalance(amount=amount):
            value = variant(kind=generated.Balance, value=generated.Balance.OWES(generated_money(amount)))
        case SettledBalance():
            value = variant(kind=generated.Balance, value=generated.Balance.SETTLED())
        case GetsBackBalance(amount=amount):
            value = variant(kind=generated.Balance, value=generated.Balance.GETS_BACK(generated_money(amount)))
        case _:
            assert_never(balance)

    return generated.balance_format(value)


_BALANCES: Final[Mapping[type[object], Callable[[Any], Balance]]] = frozendict(
    {
        generated.Balance.OWES: lambda value: OwesBalance(money_of(value.amount)),
        generated.Balance.SETTLED: lambda _: SettledBalance(),
        generated.Balance.GETS_BACK: lambda value: GetsBackBalance(money_of(value.amount)),
    }
)
"""The balance of each case of the generated balance, by its class."""


@final
@dataclasses.dataclass(frozen=True, slots=True, kw_only=True)
class MemberSummary:
    """What one member paid, consumed, sent, and received, and where they stand."""

    member: Final[MemberId]
    """The member."""

    paid: Final[Money]
    """What they paid for expenses."""

    share: Final[Money]
    """What they consumed, their shares of the expenses."""

    sent: Final[Money]
    """What they sent in transfers."""

    received: Final[Money]
    """What they received in transfers."""

    net: Final[Money]
    """What they paid and sent, less what they consumed and received."""

    balance: Final[Balance]
    """Where the member stands."""


@final
@dataclasses.dataclass(frozen=True, slots=True, kw_only=True)
class CategoryTotal:
    """What a group spent in one category."""

    category: Final[CategoryId]
    """The category."""

    total: Final[Money]
    """What was spent in it."""


@final
@dataclasses.dataclass(frozen=True, slots=True, kw_only=True)
class MemberCategoryTotals:
    """What one member consumed in each category."""

    member: Final[MemberId]
    """The member."""

    totals: Final[tuple[CategoryTotal, ...]]
    """What they consumed in each category."""


@final
@dataclasses.dataclass(frozen=True, slots=True, kw_only=True)
class Summary:
    """What a group adds up to: what it spent, by each member, and in each category."""

    total_spent: Final[Money]
    """What the group spent in all."""

    members: Final[tuple[MemberSummary, ...]]
    """The totals of each member."""

    category_totals: Final[tuple[CategoryTotal, ...]]
    """What the group spent in each category."""

    member_category_totals: Final[tuple[MemberCategoryTotals, ...]]
    """What each member consumed in each category."""

    def member(self, member_id: MemberId) -> MemberSummary:
        """
        Find the totals of the member with the identifier member_id: all zero, and settled, for a member without entries.

        Args:
            member_id: The member's identifier.

        Returns:
            The member's totals.

        """
        found: Final[MemberSummary | None] = next((totals for totals in self.members if totals.member == member_id), None)

        if found is not None:
            return found

        zero: Final[Money] = Money.zero(self.total_spent.currency)

        return MemberSummary(member=member_id, paid=zero, share=zero, sent=zero, received=zero, net=zero, balance=SettledBalance())

    def category_total(self, category_id: CategoryId) -> Money:
        """
        Find the spending in the category with the identifier category_id: zero for a category without expenses.

        Args:
            category_id: The category's identifier.

        Returns:
            The spending.

        """
        found: Final[Money | None] = next((total.total for total in self.category_totals if total.category == category_id), None)

        return Money.zero(self.total_spent.currency) if found is None else found

    def member_category_total(self, *, member_id: MemberId, category_id: CategoryId) -> Money:
        """
        Find the share of the member with the identifier member_id of the spending in the category category_id.

        The share is zero when they have none there.

        Args:
            member_id: The member's identifier.
            category_id: The category's identifier.

        Returns:
            The member's share of the spending.

        """
        totals: Final[tuple[CategoryTotal, ...]] = next((entry.totals for entry in self.member_category_totals if entry.member == member_id), ())
        found: Final[Money | None] = next((total.total for total in totals if total.category == category_id), None)

        return Money.zero(self.total_spent.currency) if found is None else found


@final
@dataclasses.dataclass(frozen=True, slots=True, kw_only=True)
class MemberShare:
    """What one member paid of an expense and what they consumed of it."""

    member: Final[MemberId]
    """The member."""

    paid: Final[Money]
    """What they paid of it."""

    share: Final[Money]
    """What they consumed of it."""


@final
@dataclasses.dataclass(frozen=True, slots=True, kw_only=True)
class ExpenseShares:
    """How an expense divides, in the group currency."""

    members: Final[tuple[MemberShare, ...]]
    """What each member paid and consumed."""

    total: Final[Money]
    """The amount with its tip."""

    tip: Final[Money]
    """The tip."""


@final
@dataclasses.dataclass(frozen=True, slots=True, kw_only=True)
class Payment:
    """A payment of a settlement: amount from sender to receiver."""

    sender: Final[MemberId]
    """The member who pays it."""

    receiver: Final[MemberId]
    """The member who receives it."""

    amount: Final[Money]
    """What to pay."""


@final
class SettlementStrategy(enum.Enum):
    """How balances turn into payments."""

    Adaptive = enum.auto()
    """
    The fewest payments while at most 20 balances are left after exact opposites pay each other, the greedy plan beyond.

    The settlement names the strategy whose plan it is.
    """

    MinimumTransfers = enum.auto()
    """The fewest payments possible."""

    Greedy = enum.auto()
    """The largest debtor pays the largest creditor, repeatedly, after exact opposites pay each other where that saves a payment."""

    Direct = enum.auto()
    """Everyone pays back the people who paid for them."""


@final
@dataclasses.dataclass(frozen=True, slots=True, kw_only=True)
class SettlementPlan:
    """The payments that settle a group, and the strategy that planned them."""

    payments: Final[tuple[Payment, ...]]
    """The payments."""

    strategy: Final[SettlementStrategy]
    """The strategy that planned them, which is the one asked for or, for the adaptive strategy, the one whose plan it chose."""


def summary_of(value: generated.Summary) -> Summary:
    """
    Convert the summary the generated module holds as value.

    Args:
        value: The generated summary.

    Returns:
        The summary.

    """
    return Summary(
        total_spent=money_of(value.total_spent),
        members=tuple(
            MemberSummary(
                member=MemberId(member.member),
                paid=money_of(member.paid),
                share=money_of(member.share),
                sent=money_of(member.sent),
                received=money_of(member.received),
                net=money_of(member.net),
                balance=_BALANCES[type(member.balance)](member.balance),
            )
            for member in value.members
        ),
        category_totals=tuple(_category_total_of(total) for total in value.category_totals),
        member_category_totals=tuple(
            MemberCategoryTotals(member=MemberId(totals.member), totals=tuple(_category_total_of(total) for total in totals.totals))
            for totals in value.member_category_totals
        ),
    )


def _category_total_of(value: generated.CategoryTotal) -> CategoryTotal:
    """
    Convert the category's total the generated module holds as value.

    Args:
        value: The generated total.

    Returns:
        The total.

    """
    return CategoryTotal(category=CategoryId(value.category), total=money_of(value.total))


def expense_shares_of(value: generated.ExpenseShares) -> ExpenseShares:
    """
    Convert the expense's shares the generated module holds as value.

    Args:
        value: The generated shares.

    Returns:
        The shares.

    """
    return ExpenseShares(
        members=tuple(MemberShare(member=MemberId(share.member), paid=money_of(share.paid), share=money_of(share.share)) for share in value.members),
        total=money_of(value.total),
        tip=money_of(value.tip),
    )


_STRATEGIES: Final[Mapping[generated.SettlementStrategy, SettlementStrategy]] = frozendict(
    {
        generated.SettlementStrategy.ADAPTIVE: SettlementStrategy.Adaptive,
        generated.SettlementStrategy.MINIMUM_TRANSFERS: SettlementStrategy.MinimumTransfers,
        generated.SettlementStrategy.GREEDY: SettlementStrategy.Greedy,
        generated.SettlementStrategy.DIRECT: SettlementStrategy.Direct,
    }
)
"""The strategy that each of the generated module's is."""

_GENERATED_STRATEGIES: Final[Mapping[SettlementStrategy, generated.SettlementStrategy]] = frozendict(
    {strategy: value for value, strategy in _STRATEGIES.items()}
)
"""The generated module's strategy that each of the layer's is."""


def settlement_of(value: generated.SettlementPlan) -> SettlementPlan:
    """
    Convert the settlement the generated module holds as value.

    Args:
        value: The generated settlement.

    Returns:
        The settlement.

    """
    return SettlementPlan(
        payments=tuple(
            Payment(
                sender=MemberId(payment.sender),
                receiver=MemberId(payment.receiver),
                amount=money_of(payment.amount),
            )
            for payment in value.payments
        ),
        strategy=_STRATEGIES[value.strategy],
    )


def generated_strategy(strategy: SettlementStrategy) -> generated.SettlementStrategy:
    """
    Convert strategy into the strategy the generated module holds.

    Args:
        strategy: The strategy.

    Returns:
        The generated strategy.

    """
    return _GENERATED_STRATEGIES[strategy]
