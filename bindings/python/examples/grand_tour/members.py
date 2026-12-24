"""Print sections 1 to 3 of the tour: the group and its details, the members with their contact details and accounts, and the categories."""

import copy
import dataclasses
from collections.abc import Callable
from typing import ClassVar, Final, assert_never, final, override

from eranos import (
    UNCATEGORISED,
    Category,
    CategoryId,
    CurrencyCode,
    Email,
    EranosError,
    ExpenseGroup,
    ExpenseGroupError,
    Iban,
    IbanPaymentAccountDetails,
    Language,
    Member,
    MemberId,
    PaymentAccount,
    PaymentAccountDetails,
    PhoneNumber,
    Username,
    UsernamePaymentAccountDetails,
    parse_category_id,
)
from examples.grand_tour.tour import Categories, People, RefusalRow, cell
from examples.report import Row, message, print_lines, print_table, refusal, section

__all__: Final[tuple[str, ...]] = (
    'add_categories',
    'members',
    'the_group',
)


@final
@dataclasses.dataclass(frozen=True, slots=True, kw_only=True)
class _DetailRow(Row):
    """A row of the table of the group's details."""

    HEADERS: ClassVar[Final[tuple[str, ...]]] = ('Detail', 'Value')

    detail: Final[str]
    """Which detail it is."""

    value: Final[str]
    """The detail's value."""

    @override
    def cells(self) -> tuple[str, ...]:
        return self.detail, self.value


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
    """A row of the table of what the library checks in a member's details."""

    HEADERS: ClassVar[Final[tuple[str, ...]]] = ('Input', 'Checked as', 'Result')

    input: Final[str]
    """The text checked, in quotes."""

    kind: Final[str]
    """What the text is checked as, such as ``"IBAN"``."""

    result: Final[str]
    """The value as the library writes it, or the library's message."""

    @override
    def cells(self) -> tuple[str, ...]:
        return self.input, self.kind, self.result


def the_group() -> ExpenseGroup:
    """
    Print section 1: make the group, change its details, and show them.

    Returns:
        The group.

    """
    section('1. The group')
    group: Final[ExpenseGroup] = ExpenseGroup.create(
        name='Lisbon', currency=CurrencyCode('EUR'), note='A week by the Atlantic', language=Language('pt-pt')
    )
    blank: Final[EranosError | None] = refusal(lambda: group.set_name('   '))

    group.set_name('Lisbon and Porto')
    group.set_note('A week by the Atlantic, with a day in Porto')

    language: Final[Language | None] = group.language()
    tag: Final[str] = '' if language is None else str(language)

    print_table(
        kind=_DetailRow,
        rows=[
            _DetailRow(detail='Name', value=group.name()),
            _DetailRow(detail='Currency', value=str(group.currency())),
            _DetailRow(detail='Language', value=tag),
            _DetailRow(detail='Description', value=group.note() or ''),
        ],
        numbers_from=2,
    )
    print_lines(
        'The group started as Lisbon and was renamed when a day in Porto joined the plan.',
        f'Every total is kept in its currency, {group.currency()}. The language is a BCP 47 tag the apps',
        f'show the group in, stored in canonical form: pt-pt became {tag}. A blank name is',
        'refused:',
        f'  error: {message(blank)}',
    )

    assert isinstance(blank, ExpenseGroupError)
    assert blank.failure == ExpenseGroupError.EmptyName()
    assert group.name() == 'Lisbon and Porto'
    assert tag == 'pt-PT'

    return group


def _describe(account: PaymentAccount) -> str:
    """
    Describe account: its label, its kind, and its details.

    Args:
        account: The account.

    Returns:
        The note, such as ``"Revolut, username @ana"``.

    """
    details: Final[PaymentAccountDetails] = account.details

    match details:
        case IbanPaymentAccountDetails(iban=iban):
            return f'{account.name}, IBAN {iban}'
        case UsernamePaymentAccountDetails(username=username):
            return f'{account.name}, username {username}'
        case _:
            assert_never(details)


def _print_members(group: ExpenseGroup) -> None:
    """
    Print every member with their contact details and accounts.

    Args:
        group: The group.

    """
    print_table(
        kind=_MemberRow,
        rows=[
            _MemberRow(
                name=' '.join(part for part in (member.first_name, member.last_name) if part is not None),
                email='' if member.email is None else str(member.email),
                phone='' if member.phone is None else member.phone.international,
                accounts=cell(_describe(account) for account in member.accounts),
            )
            for member in group.members()
        ],
        numbers_from=4,
    )


def _outcome[Value](*, make: Callable[[], Value], shown: Callable[[Value], str]) -> str:
    """
    Write ``valid:`` with what shown writes of the value make returns, or ``refused:`` with the library's message.

    Args:
        make: The call that checks the value.
        shown: What writes the value.

    Returns:
        The outcome, such as ``"valid: ana@example.com"``.

    """
    try:
        value: Final[Value] = make()
    except EranosError as error:
        return f'refused: {error}'

    return f'valid: {shown(value)}'


def _iban(text: str) -> _CheckRow:
    """
    Check text as an IBAN.

    Args:
        text: The IBAN as entered.

    Returns:
        The row of the check.

    """
    return _CheckRow(
        input=f'"{text}"', kind='IBAN', result=_outcome(make=lambda: Iban(text), shown=lambda iban: f'{iban}, country {iban.country_code}')
    )


def _phone(text: str) -> _CheckRow:
    """
    Check text as a phone number.

    Args:
        text: The number as entered.

    Returns:
        The row of the check.

    """
    return _CheckRow(
        input=f'"{text}"',
        kind='phone',
        result=_outcome(make=lambda: PhoneNumber(text), shown=lambda phone: f'{phone.international}, stored as {phone.e164}'),
    )


def _validation(group: ExpenseGroup) -> None:
    """
    Print what the library checks in a member's details: IBANs, emails, phone numbers, and required text.

    Args:
        group: The group, which checks a member's first name when it adds them.

    """
    print_lines(
        'IBANs are checked against the SWIFT registry and their mod-97 check digits,',
        "emails against RFC 5321 and 5322, and phone numbers against their country's",
        'numbering plan. Required text must not be blank:',
    )
    print_table(
        kind=_CheckRow,
        rows=[
            _iban('ro49 aaaa 1b31 0075 9384 0000'),
            _iban('RO49 AAAA 1B31 0075 9384 0001'),
            _CheckRow(input='"ana..popescu@example.com"', kind='email', result=_outcome(make=lambda: Email('ana..popescu@example.com'), shown=str)),
            _phone('+351 912 345 678'),
            _phone('+40 612 345 678'),
            _CheckRow(input='"   "', kind='username', result=_outcome(make=lambda: Username('   '), shown=str)),
            _CheckRow(input='"  "', kind='first name', result=_outcome(make=lambda: group.add_member(Member.create(first_name='  ')), shown=str)),
        ],
        numbers_from=3,
    )


def members(group: ExpenseGroup) -> People:
    """
    Print section 2: add the members, edit one, and show how the library checks their details.

    Args:
        group: The group.

    Returns:
        The members.

    """
    section('2. Members')
    ana: Final[MemberId] = group.add_member(
        Member.create(
            first_name='Ana',
            last_name='Popescu',
            email=Email('ana@example.com'),
            phone=PhoneNumber('+40 712 345 678'),
            accounts=(
                PaymentAccount(name='ING', details=IbanPaymentAccountDetails(Iban('RO49 AAAA 1B31 0075 9384 0000'))),
                PaymentAccount(name='Revolut', details=UsernamePaymentAccountDetails(Username('@ana'))),
            ),
        )
    )
    bob: Final[MemberId] = group.add_member(Member.create(first_name='Bob'))
    carol: Final[MemberId] = group.add_member(Member.create(first_name='Carol'))
    dan: Final[MemberId] = group.add_member(Member.create(first_name='Dan'))
    eva: Final[MemberId] = group.add_member(Member.create(first_name='Eva'))
    filip: Final[MemberId] = group.add_member(Member.create(first_name='Filip'))

    # An edit starts from a copy of the member, which keeps its identifier.
    stored: Final[Member | None] = group.member(bob)
    assert stored is not None, 'Bob is a member'

    edited: Final[Member] = copy.replace(stored, last_name='Ionescu', email=Email('bob@example.com'))
    before: Final[Member] = group.replace_member(edited)

    _print_members(group)
    print_lines(
        'Only a first name is required. Ana gave every detail; Bob added his last name and',
        'email later, through an edit that kept his identifier:',
        f'  {bob}',
        "Eva is Carol's daughter, and Filip was added by mistake.",
    )
    _validation(group)

    assert before.last_name is None
    assert group.member(bob) == edited

    found: Final[Member | None] = group.member(ana)
    assert found is not None
    assert len(found.accounts) == 2

    return People(ana=ana, bob=bob, carol=carol, dan=dan, eva=eva, filip=filip)


def add_categories(group: ExpenseGroup) -> Categories:
    """
    Print section 3: add the categories, rename one, and show what the group refuses.

    Args:
        group: The group.

    Returns:
        The categories the group adds.

    """
    section('3. Categories')
    food: Final[CategoryId] = group.add_category(Category.create(name='Food'))

    # An app that keeps its categories elsewhere gives them its own keys.
    lodging: Final[CategoryId] = group.add_category(Category(id=parse_category_id('lodging'), name='Lodging'))
    transport: Final[CategoryId] = group.add_category(Category.create(name='Transport'))
    homonym: Final[EranosError | None] = refusal(lambda: group.add_category(Category.create(name='FOOD')))
    stored: Final[Category | None] = group.category(transport)
    assert stored is not None, 'Transport was added'

    group.replace_category(copy.replace(stored, name='Getting around'))

    uncategorised: Final[Category | None] = group.category(UNCATEGORISED)
    assert uncategorised is not None, 'every group has the built-in category'

    other: Final[Category] = copy.replace(uncategorised, name='Other')
    built_in: Final[EranosError | None] = refusal(lambda: group.replace_category(other))
    listed: Final[str] = ', '.join(category.name for category in group.categories())

    print_lines(
        'Every group has the built-in Uncategorised; this one adds Food, Lodging, under the',
        'identifier lodging that the app gives it, and Transport, then renames Transport, which',
        'keeps its identifier. In identifier order, where lodging follows the generated ones:',
        f'  {listed}',
        'Names are compared caselessly, and the built-in category keeps its name:',
    )
    print_table(
        kind=RefusalRow,
        rows=[
            RefusalRow(change='Add a category named FOOD', error=message(homonym)),
            RefusalRow(change='Rename Uncategorised to Other', error=message(built_in)),
        ],
        numbers_from=2,
    )

    assert isinstance(homonym, ExpenseGroupError)
    assert homonym.failure == ExpenseGroupError.DuplicateCategoryName(existing=food)
    assert isinstance(built_in, ExpenseGroupError)
    assert built_in.failure == ExpenseGroupError.BuiltInCategory()

    renamed: Final[Category | None] = group.category(transport)
    assert renamed is not None
    assert renamed.name == 'Getting around'
    assert lodging == 'lodging'
    assert [category.id for category in group.categories()] == [UNCATEGORISED, food, transport, lodging]

    return Categories(food=food, lodging=lodging, transport=transport)
