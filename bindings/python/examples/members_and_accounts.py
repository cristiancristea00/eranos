"""
Print a flat's members with their contact details and accounts, what validation accepts of each, and a flatmate who moves out.

The port of the Rust example ``members_and_accounts``, which prints the same report.

"""

import dataclasses
from collections.abc import Callable
from typing import ClassVar, Final, assert_never, final, override

from eranos import (
    Balance,
    CalendarDate,
    CurrencyCode,
    Email,
    EqualSplit,
    EranosError,
    Expense,
    ExpenseGroup,
    ExpenseGroupError,
    ExpenseId,
    Iban,
    IbanPaymentAccountDetails,
    LocalCost,
    Member,
    MemberId,
    Money,
    OwesBalance,
    PaymentAccount,
    PhoneNumber,
    Summary,
    Username,
    UsernamePaymentAccountDetails,
    WholeExpenseSplit,
)
from examples.report import Row, print_lines, print_table, refusal, section, status, title


@final
@dataclasses.dataclass(frozen=True, slots=True, kw_only=True)
class _MemberRow(Row):
    """A row of the table of members: a member's full name, contact details, and accounts."""

    HEADERS: ClassVar[Final[tuple[str, ...]]] = ('Member', 'Email', 'Phone', 'Accounts')

    name: Final[str]
    """The member's full name."""

    email: Final[str]
    """The member's email, or nothing."""

    phone: Final[str]
    """The member's phone number, grouped for reading, or nothing."""

    accounts: Final[str]
    """The member's accounts, a line each."""

    @override
    def cells(self) -> tuple[str, ...]:
        return self.name, self.email, self.phone, self.accounts


@final
@dataclasses.dataclass(frozen=True, slots=True, kw_only=True)
class _CheckRow(Row):
    """A row of the table of what validation accepts."""

    HEADERS: ClassVar[Final[tuple[str, ...]]] = ('Input', 'Checked as', 'Result')

    input: Final[str]
    """The text checked."""

    kind: Final[str]
    """What the text is checked as, such as ``"IBAN"``."""

    result: Final[str]
    """The value as the library writes it, or the library's message."""

    @override
    def cells(self) -> tuple[str, ...]:
        return self.input, self.kind, self.result


@final
@dataclasses.dataclass(frozen=True, slots=True, kw_only=True)
class _BalanceRow(Row):
    """A row of the table of balances: whether a member is active, what they consumed, and where they stand."""

    HEADERS: ClassVar[Final[tuple[str, ...]]] = ('Member', 'Status', 'Consumed', 'Balance')

    name: Final[str]
    """The member's first name."""

    status: Final[str]
    """Whether the member is active or archived."""

    consumed: Final[Money]
    """What the member consumed."""

    balance: Final[Balance]
    """Where the member stands."""

    @override
    def cells(self) -> tuple[str, ...]:
        return self.name, self.status, str(self.consumed), str(self.balance)


@final
@dataclasses.dataclass(frozen=True, slots=True, kw_only=True)
class _Flatmates:
    """The two flatmates: Ana, who gives every detail, and Bob, who moves out."""

    ana: Final[MemberId]
    """Ana, who pays the rent."""

    bob: Final[MemberId]
    """Bob, who moves out."""


def _describe(account: PaymentAccount) -> str:
    """
    Write an account with its label and its details.

    Args:
        account: The account.

    Returns:
        The text, such as ``"ING: RO49AAAA1B31007593840000"``.

    """
    match account.details:
        case IbanPaymentAccountDetails(iban=iban):
            details = str(iban)
        case UsernamePaymentAccountDetails(username=username):
            details = str(username)
        case _:
            assert_never(account.details)

    return f'{account.name}: {details}'


def _checked[Value](*, text: str, kind: str, parse: Callable[[str], Value], shown: Callable[[Value], str] = str) -> _CheckRow:
    """
    Check text as kind with parse.

    Args:
        text: The text to check.
        kind: What the text is checked as, such as ``"IBAN"``.
        parse: What checks the text, such as ``Iban``.
        shown: What writes the value for the table: its text, unless the table shows another form.

    Returns:
        The row of the table of what validation accepts, whose result is ``valid:`` with the value as the library writes
        it, or ``refused:`` with the library's message.

    """
    try:
        value: Final[Value] = parse(text)
    except EranosError as error:
        return _CheckRow(input=text, kind=kind, result=f'refused: {error}')

    return _CheckRow(input=text, kind=kind, result=f'valid: {shown(value)}')


def _print_members(group: ExpenseGroup) -> None:
    """
    Print each member's full name, email, phone, and accounts, an account per line.

    Args:
        group: The group.

    """
    print_table(
        kind=_MemberRow,
        rows=[
            _MemberRow(
                name=' '.join(name for name in (member.first_name, member.last_name) if name is not None),
                email='' if member.email is None else str(member.email),
                phone='' if member.phone is None else member.phone.international,
                accounts='\n'.join(_describe(account) for account in member.accounts),
            )
            for member in group.members()
        ],
        numbers_from=4,
    )


def _print_balances(group: ExpenseGroup) -> None:
    """
    Print whether each member is active or archived, what they consumed, and where they stand.

    Args:
        group: The group.

    """
    summary: Final[Summary] = group.summary()
    print_table(
        kind=_BalanceRow,
        rows=[
            _BalanceRow(
                name=member.first_name,
                status=status(group.is_archived(member.id)),
                consumed=found.share,
                balance=found.balance,
            )
            for member in group.members()
            for found in (summary.member(member.id),)
        ],
        numbers_from=2,
    )


def _members(group: ExpenseGroup) -> _Flatmates:
    """
    Add Ana, with every detail a member can have, and Bob, with a first name only, and print them.

    Args:
        group: The group.

    Returns:
        The flatmates.

    """
    section('1. Members')
    ana: Final[MemberId] = group.add_member(
        Member.create(
            first_name='Ana',
            last_name='Popescu',
            email=Email('ana@example.com'),
            phone=PhoneNumber('+40 712 345 678'),
            accounts=(
                PaymentAccount(name='ING', details=IbanPaymentAccountDetails(Iban('ro49 aaaa 1b31 0075 9384 0000'))),
                PaymentAccount(name='Revolut', details=UsernamePaymentAccountDetails(Username('@ana'))),
            ),
        )
    )
    bob: Final[MemberId] = group.add_member(Member.create(first_name='Bob'))

    _print_members(group)
    print_lines(
        'The phone number was stored in E.164 form, +40712345678, and the table shows it',
        'grouped for reading; the IBAN was stored in its electronic form, uppercase and',
        'without spaces, the way banking apps accept it.',
    )

    return _Flatmates(ana=ana, bob=bob)


def _validation() -> None:
    """Print what validation makes of IBANs, emails, and phone numbers, valid and mistyped."""
    section('2. What validation accepts')
    print_lines(
        'IBANs are checked against the SWIFT registry: the country, its length, which',
        'positions hold digits and which letters, and the mod-97 check digits, which catch',
        'any single mistyped character. Emails are checked against the rules of RFC 5321',
        'and 5322, which refuse the doubled dots and stray commas of hurried typing, and',
        "phone numbers against their country's numbering plan, stored in E.164 form.",
    )
    print_table(
        kind=_CheckRow,
        rows=[
            _checked(text='ro49 aaaa 1b31 0075 9384 0000', kind='IBAN', parse=Iban),
            _checked(text='RO49 AAAA 1B31 0075 9384 0001', kind='IBAN', parse=Iban),
            _checked(text='RO49 AAAA 1B31 0075', kind='IBAN', parse=Iban),
            _checked(text='DE46 37O4 0044 0532 0130 00', kind='IBAN', parse=Iban),
            _checked(text='ana@example.com', kind='email', parse=Email),
            _checked(text='ana.example.com', kind='email', parse=Email),
            _checked(text='ana..popescu@example.com', kind='email', parse=Email),
            _checked(text='+40 (712) 345-678', kind='phone', parse=PhoneNumber, shown=lambda phone: phone.e164),
            _checked(text='0712 345 678', kind='phone', parse=PhoneNumber, shown=lambda phone: phone.e164),
            _checked(text='+40 612 345 678', kind='phone', parse=PhoneNumber, shown=lambda phone: phone.e164),
            _checked(text='+44 (0)20 7946 0958', kind='phone', parse=PhoneNumber, shown=lambda phone: phone.e164),
        ],
        numbers_from=3,
    )


def _moving_out(*, group: ExpenseGroup, flatmates: _Flatmates) -> None:
    """
    Archive Bob after he shares the rent, print the balances, and print what the group refuses of him.

    Args:
        group: The group.
        flatmates: Ana, who pays the rent, and Bob, who moves out.

    """
    section('3. A flatmate moves out')
    ana: Final[MemberId] = flatmates.ana
    bob: Final[MemberId] = flatmates.bob
    euro: Final[CurrencyCode] = CurrencyCode('EUR')
    both: Final[WholeExpenseSplit] = WholeExpenseSplit(EqualSplit((ana, bob)))
    rent: Final[ExpenseId] = group.add_expense(
        Expense.create(
            name='Rent',
            cost=LocalCost(Money.parse(text='900.00', currency=euro)),
            payers=EqualSplit((ana,)),
            split=both,
            date=CalendarDate(2026, 9, 1),
        )
    )

    group.archive_member(bob)
    print_lines(
        "Bob shared September's rent, then moved out. He is archived, not removed: his",
        'history and his balance stay, and he can still pay Ana back.',
    )
    _print_balances(group)

    utilities: Final[Expense] = Expense.create(
        name='Utilities',
        cost=LocalCost(Money.parse(text='60.00', currency=euro)),
        payers=EqualSplit((ana,)),
        split=both,
        date=CalendarDate(2026, 10, 1),
    )
    refused: Final[EranosError | None] = refusal(lambda: group.add_expense(utilities))
    assert isinstance(refused, ExpenseGroupError), 'the archived member must be refused'

    print_lines("October's utilities cannot include him:", f'  error: {refused}')

    removal: Final[EranosError | None] = refusal(lambda: group.remove_member(bob))
    assert isinstance(removal, ExpenseGroupError), 'the referenced member must stay'

    print_lines('Nor can he be removed while the rent references him:', f'  error: {removal}')

    assert refused.failure == ExpenseGroupError.ArchivedMember(bob)
    assert isinstance(removal.failure, ExpenseGroupError.MemberInUse)
    assert group.summary().member(bob).balance == OwesBalance(Money.parse(text='450.00', currency=euro))
    assert group.expense(rent) is not None


def main() -> None:
    """Print the report, checking its key numbers."""
    group: Final[ExpenseGroup] = ExpenseGroup.create(name='Flat 4B', currency=CurrencyCode('EUR'))
    title('Flat 4B: members and their accounts')
    print_lines(
        'Ana and Bob share a flat. A member needs only a first name; the last name,',
        'email, phone, and the accounts they can be paid to are optional.',
    )

    flatmates: Final[_Flatmates] = _members(group)
    _validation()
    _moving_out(group=group, flatmates=flatmates)


if __name__ == '__main__':
    main()
