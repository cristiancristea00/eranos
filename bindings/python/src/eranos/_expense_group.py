"""Hold a group: its details, members, categories, expenses, transfers, totals, and settlements."""

from collections.abc import Iterable
from types import TracebackType
from typing import Final, Self, final

# Lazy, as every import of asyncio in the package: it brings in some 60 modules, and an app that awaits no call needs none of them.
lazy from eranos._awaiting import answered, granted
from eranos._contact import Language, language_of
from eranos._crossing import optional
from eranos._currency_code import CurrencyCode, currency_of
from eranos._entries import (
    Category,
    Expense,
    Member,
    Transfer,
    category_of,
    expense_of,
    generated_category,
    generated_expense,
    generated_member,
    generated_transfer,
    member_of,
    transfer_of,
)
from eranos._errors import library_errors
from eranos._expense_group_reader import ExpenseGroupReader
from eranos._expense_group_writer import ExpenseGroupWriter
from eranos._identifiers import CategoryId, ExpenseId, ExpenseGroupId, MemberId, TransferId, generate_expense_group_id
from eranos._internal import eranos as generated
from eranos._money import Money, money_of
from eranos._owning import SoleOwner
from eranos._ratios import CurrencyRate, generated_rates
from eranos._totals import (
    ExpenseShares,
    SettlementPlan,
    SettlementStrategy,
    Summary,
    expense_shares_of,
    generated_strategy,
    settlement_of,
    summary_of,
)

__all__: Final[tuple[str, ...]] = ('ExpenseGroup',)


# One method per call of the library, twice over: the class is its surface.
# ruff: ignore[too-many-public-methods]
@final
class ExpenseGroup(SoleOwner):
    """
    A group of people who share expenses.

    Every call comes in two forms. The one named for the call blocks the calling thread while another call holds the
    group's lock; its twin, whose name ends in ``_async``, is a coroutine that waits for the lock without blocking the
    event loop, and cancelling its task cancels the call::

        group = ExpenseGroup.create(name='Flat', currency=CurrencyCode('EUR'))
        ana = group.add_member(Member.create(first_name='Ana'))
        bob = await group.add_member_async(Member.create(first_name='Bob'))

    A call that raises ``asyncio.CancelledError`` left the group as it was. One the library completed first returns its
    result, and the request to cancel stays in ``Task.cancelling()``.

    Reads share the lock and run together; a change takes it alone, after the reads in progress. A group is a context
    manager: leaving its block frees it, and every call after that raises ``RuntimeError``. It refuses to be copied or
    pickled, with ``TypeError``: loading what save writes makes another group.
    """

    __slots__: Final[tuple[str, ...]] = ('_handle',)

    def __init__(self, handle: generated.ExpenseGroup) -> None:
        """
        Wrap handle, a group of the generated module: an app makes a group with create or load.

        Args:
            handle: The generated group.

        """
        self._handle: generated.ExpenseGroup | None = handle

    @classmethod
    def create(cls, *, name: str, currency: CurrencyCode, note: str | None = None, language: Language | None = None) -> Self:
        """
        Make a group with no members and no entries, called name, whose totals are in currency, under a generated identifier.

        ``generate_expense_group_id`` generates the identifier when this is called, and create_with_id takes one instead. The library
        refuses a blank name with ``ExpenseGroupError.EmptyName``, in an ``ExpenseGroupError``.

        Args:
            name: The name.
            currency: The group currency.
            note: A note on it, or none.
            language: The language the apps show the group in, or none.

        Returns:
            The group.

        """
        return cls.create_with_id(id=generate_expense_group_id(), name=name, currency=currency, note=note, language=language)

    @classmethod
    def create_with_id(
        cls,
        *,
        # Named id, as every entry's identifier is, though the name shadows the builtin.
        id: ExpenseGroupId,  # ruff: ignore[builtin-parameter-shadowing]
        name: str,
        currency: CurrencyCode,
        note: str | None = None,
        language: Language | None = None,
    ) -> Self:
        """
        Make a group with no members and no entries, called name, whose totals are in currency, under the identifier id.

        create generates the identifier instead. The library refuses text that is not an identifier with an ``IdError``, and a blank name
        with ``ExpenseGroupError.EmptyName``, in an ``ExpenseGroupError``.

        Args:
            id: The identifier the app gives the group, such as the key of its own store, or one ``generate_expense_group_id`` returns.
            name: The name.
            currency: The group currency.
            note: A note on it, or none.
            language: The language the apps show the group in, or none.

        Returns:
            The group.

        """
        details: Final[generated.NewExpenseGroup] = generated.NewExpenseGroup(
            id=id, name=name, currency=currency.code, note=note, language=None if language is None else str(language)
        )
        with library_errors():
            return cls(generated.ExpenseGroup(details))

    @classmethod
    def load(cls, json: str) -> Self:
        """
        Load the group saved as json, through the checks that adding its entries makes.

        The library refuses text that is not the saved form with an ``InvalidJsonError``, a format this release cannot read
        with ``ExpenseGroupError.UnsupportedFormat``, and entries that do not fit together with their failures.

        Args:
            json: The saved group, which save wrote.

        Returns:
            The group.

        """
        with library_errors():
            return cls(generated.ExpenseGroup.load(json))

    @classmethod
    async def load_async(cls, json: str) -> Self:
        """
        Load the group saved as json, through the checks that adding its entries makes.

        The load parses json in one step, without yielding, and yields while it replays the entries; cancelling the call's
        task cancels it. It refuses what load refuses.

        Args:
            json: The saved group, which save wrote.

        Returns:
            The group.

        """
        with library_errors():
            # The generated load names its result by the object's protocol; the object is always the class.
            loaded: Final[generated.ExpenseGroup] = await answered(generated.load_expense_group_async, json)

        return cls(loaded)

    def __enter__(self) -> Self:
        """
        Enter the group's block.

        Returns:
            The group.

        """
        return self

    # A `with` statement calls it with these arguments.
    # ruff: ignore[too-many-positional-parameters]
    def __exit__(self, kind: type[BaseException] | None, error: BaseException | None, trace: TracebackType | None) -> None:
        """
        Free the group at the end of its block; every call after it raises ``RuntimeError``.

        Args:
            kind: The class of the error that ends the block, or none.
            error: The error that ends the block, or none.
            trace: The error's traceback, or none.

        """
        self._handle = None

    def _generated(self) -> generated.ExpenseGroup:
        """
        Read the generated group, which a group that was freed no longer holds.

        Returns:
            The generated group.

        Raises:
            RuntimeError: When the group was freed.

        """
        if self._handle is None:
            message: Final[str] = 'the group was freed'
            raise RuntimeError(message)

        return self._handle

    def read(self) -> ExpenseGroupReader:
        """
        Take a read handle, which holds the shared lock until it is released.

        It blocks the calling thread while a change holds the group's lock. A read handle is a context manager, which releases
        the lock at the end of its block.

        Returns:
            The read handle.

        """
        with library_errors():
            return ExpenseGroupReader(self._generated().read())

    async def read_async(self) -> ExpenseGroupReader:
        """
        Take a read handle, which holds the shared lock until it is released.

        It waits for the group's lock without blocking the event loop; cancelling the call's task cancels the wait.

        Returns:
            The read handle.

        """
        with library_errors():
            return ExpenseGroupReader(await granted(self._generated().read_async))

    def write(self) -> ExpenseGroupWriter:
        """
        Take a write handle, which holds the exclusive lock until it is released, so its reads and changes run with no other call in between.

        It blocks the calling thread while another call holds the group's lock, and a blocking call of the group on the thread that holds the
        handle waits forever: release the handle first. A write handle is a context manager, which releases the lock at the end of its block.

        Returns:
            The write handle.

        """
        with library_errors():
            return ExpenseGroupWriter(self._generated().write())

    async def write_async(self) -> ExpenseGroupWriter:
        """
        Take a write handle, which holds the exclusive lock until it is released, so its reads and changes run with no other call in between.

        It waits for the group's lock without blocking the event loop; cancelling the call's task cancels the wait.

        Returns:
            The write handle.

        """
        with library_errors():
            return ExpenseGroupWriter(await granted(self._generated().write_async))

    def id(self) -> ExpenseGroupId:
        """
        Read the group's identifier.

        Returns:
            The identifier.

        """
        return ExpenseGroupId(self._generated().id())

    async def id_async(self) -> ExpenseGroupId:
        """
        Read the group's identifier.

        Returns:
            The identifier.

        """
        with library_errors():
            return ExpenseGroupId(await answered(self._generated().id_async))

    def categories(self) -> tuple[Category, ...]:
        """
        List every category: the built-in one first, then the others in identifier order, which is creation order for generated identifiers.

        Returns:
            The categories.

        """
        return tuple(category_of(category) for category in self._generated().categories())

    async def categories_async(self) -> tuple[Category, ...]:
        """
        List every category: the built-in one first, then the others in identifier order, which is creation order for generated identifiers.

        Returns:
            The categories.

        """
        with library_errors():
            return tuple(category_of(category) for category in await answered(self._generated().categories_async))

    def category(self, category_id: CategoryId) -> Category | None:
        """
        Find the category with the identifier category_id, if the group holds it.

        It blocks the calling thread while another call holds the group's lock. The library refuses an identifier that is not one with an ``IdError``.

        Args:
            category_id: The category's identifier.

        Returns:
            The category, or none.

        """
        with library_errors():
            return optional(value=self._generated().category(category_id), convert=category_of)

    async def category_async(self, category_id: CategoryId) -> Category | None:
        """
        Find the category with the identifier category_id, if the group holds it.

        It refuses what category refuses.

        Args:
            category_id: The category's identifier.

        Returns:
            The category, or none.

        """
        with library_errors():
            return optional(value=await answered(self._generated().category_async, category_id), convert=category_of)

    def add_category(self, category: Category) -> CategoryId:
        """
        Add category under its identifier and return the identifier.

        It blocks the calling thread while another call holds the group's lock. The library refuses text that is not an identifier with an
        ``IdError``, an identifier the group holds with ``ExpenseGroupError.DuplicateCategory``, a blank name with ``CategoryError.EmptyName``, and a
        name another category has, compared caselessly, with ``ExpenseGroupError.DuplicateCategoryName``.

        Args:
            category: The category.

        Returns:
            The category's identifier.

        """
        with library_errors():
            return CategoryId(self._generated().add_category(generated_category(category)))

    async def add_category_async(self, category: Category) -> CategoryId:
        """
        Add category under its identifier and return the identifier.

        It refuses what add_category refuses.

        Args:
            category: The category.

        Returns:
            The category's identifier.

        """
        with library_errors():
            return CategoryId(await answered(self._generated().add_category_async, generated_category(category)))

    def replace_category(self, category: Category) -> Category:
        """
        Rename the category that category names by its identifier, and return it as it was.

        It blocks the calling thread while another call holds the group's lock. The library refuses a blank name with ``CategoryError.EmptyName``, and
        the category the group does not hold, the built-in one, or a name another category has with ``ExpenseGroupError.UnknownCategory``,
        ``ExpenseGroupError.BuiltInCategory``, and ``ExpenseGroupError.DuplicateCategoryName``.

        Args:
            category: The category.

        Returns:
            The category as it was.

        """
        with library_errors():
            return category_of(self._generated().replace_category(generated_category(category)))

    async def replace_category_async(self, category: Category) -> Category:
        """
        Rename the category that category names by its identifier, and return it as it was.

        It refuses what replace_category refuses.

        Args:
            category: The category.

        Returns:
            The category as it was.

        """
        with library_errors():
            return category_of(await answered(self._generated().replace_category_async, generated_category(category)))

    def remove_category(self, category_id: CategoryId) -> Category:
        """
        Remove the category with the identifier category_id and return it; its expenses move to the built-in one.

        It blocks the calling thread while another call holds the group's lock. The library refuses a category the group does not hold with
        ``ExpenseGroupError.UnknownCategory``, and the built-in one with ``ExpenseGroupError.BuiltInCategory``.

        Args:
            category_id: The category's identifier.

        Returns:
            The category.

        """
        with library_errors():
            return category_of(self._generated().remove_category(category_id))

    async def remove_category_async(self, category_id: CategoryId) -> Category:
        """
        Remove the category with the identifier category_id and return it; its expenses move to the built-in one.

        It refuses what remove_category refuses.

        Args:
            category_id: The category's identifier.

        Returns:
            The category.

        """
        with library_errors():
            return category_of(await answered(self._generated().remove_category_async, category_id))

    def currency(self) -> CurrencyCode:
        """
        Read the group currency, which every total is in.

        Returns:
            The currency.

        """
        return currency_of(self._generated().currency())

    async def currency_async(self) -> CurrencyCode:
        """
        Read the group currency, which every total is in.

        Returns:
            The currency.

        """
        with library_errors():
            return currency_of(await answered(self._generated().currency_async))

    def change_currency(self, *, currency: CurrencyCode, rates: Iterable[CurrencyRate]) -> None:
        """
        Move the group to currency, converting every entry with the rate rates give its currency.

        It blocks the calling thread while another call holds the group's lock. The library refuses a currency in use without a rate with
        ``ExpenseGroupError.MissingExchangeRate``, a rate of the new group currency with ``ExpenseGroupError.UnexpectedExchangeRate``, and a currency
        given two rates with ``ExpenseGroupError.DuplicateExchangeRate``.

        Args:
            currency: The new group currency.
            rates: The rate into the new group currency of every other currency the entries use.

        """
        with library_errors():
            self._generated().change_currency(currency=currency.code, rates=generated_rates(rates))

    async def change_currency_async(self, *, currency: CurrencyCode, rates: Iterable[CurrencyRate]) -> None:
        """
        Move the group to currency, converting every entry with the rate rates give its currency.

        It refuses what change_currency refuses.

        Args:
            currency: The new group currency.
            rates: The rate into the new group currency of every other currency the entries use.

        """
        with library_errors():
            await answered(self._generated().change_currency_async, currency.code, generated_rates(rates))

    def expenses(self) -> tuple[Expense, ...]:
        """
        List every expense, in identifier order, which is creation order for generated identifiers.

        Returns:
            The expenses.

        """
        return tuple(expense_of(expense) for expense in self._generated().expenses())

    async def expenses_async(self) -> tuple[Expense, ...]:
        """
        List every expense, in identifier order, which is creation order for generated identifiers.

        Returns:
            The expenses.

        """
        with library_errors():
            return tuple(expense_of(expense) for expense in await answered(self._generated().expenses_async))

    def expense(self, expense_id: ExpenseId) -> Expense | None:
        """
        Find the expense with the identifier expense_id, if the group holds it.

        It blocks the calling thread while another call holds the group's lock. The library refuses an identifier that is not one with an ``IdError``.

        Args:
            expense_id: The expense's identifier.

        Returns:
            The expense, or none.

        """
        with library_errors():
            return optional(value=self._generated().expense(expense_id), convert=expense_of)

    async def expense_async(self, expense_id: ExpenseId) -> Expense | None:
        """
        Find the expense with the identifier expense_id, if the group holds it.

        It refuses what expense refuses.

        Args:
            expense_id: The expense's identifier.

        Returns:
            The expense, or none.

        """
        with library_errors():
            return optional(value=await answered(self._generated().expense_async, expense_id), convert=expense_of)

    def expense_shares(self, expense_id: ExpenseId) -> ExpenseShares | None:
        """
        Work out how the expense with the identifier expense_id divides, in the group currency, if the group holds it.

        It blocks the calling thread while another call holds the group's lock. The library refuses an identifier that is not one with an ``IdError``.

        Args:
            expense_id: The expense's identifier.

        Returns:
            The expense's shares, or none.

        """
        with library_errors():
            return optional(value=self._generated().expense_shares(expense_id), convert=expense_shares_of)

    async def expense_shares_async(self, expense_id: ExpenseId) -> ExpenseShares | None:
        """
        Work out how the expense with the identifier expense_id divides, in the group currency, if the group holds it.

        It refuses what expense_shares refuses.

        Args:
            expense_id: The expense's identifier.

        Returns:
            The expense's shares, or none.

        """
        with library_errors():
            return optional(value=await answered(self._generated().expense_shares_async, expense_id), convert=expense_shares_of)

    def add_expense(self, expense: Expense) -> ExpenseId:
        """
        Add expense under its identifier and return the identifier.

        It blocks the calling thread while another call holds the group's lock. The library refuses text that is not an identifier with an
        ``IdError``, an identifier the group holds with ``ExpenseGroupError.DuplicateExpense``, an expense that does not build, such as one whose
        amounts do not add up, with an ``ExpenseError``, and one that does not fit the group, such as one that names a member it does not hold or an
        archived one, with ``ExpenseGroupError.UnknownMember`` and ``ExpenseGroupError.ArchivedMember``.

        Args:
            expense: The expense.

        Returns:
            The expense's identifier.

        """
        with library_errors():
            return ExpenseId(self._generated().add_expense(generated_expense(expense)))

    async def add_expense_async(self, expense: Expense) -> ExpenseId:
        """
        Add expense under its identifier and return the identifier.

        It refuses what add_expense refuses.

        Args:
            expense: The expense.

        Returns:
            The expense's identifier.

        """
        with library_errors():
            return ExpenseId(await answered(self._generated().add_expense_async, generated_expense(expense)))

    def replace_expense(self, expense: Expense) -> Expense:
        """
        Replace the expense that expense names by its identifier, and return it as it was.

        It blocks the calling thread while another call holds the group's lock. The library refuses what adding one refuses, and an expense the group
        does not hold with ``ExpenseGroupError.UnknownExpense``.

        Args:
            expense: The expense.

        Returns:
            The expense as it was.

        """
        with library_errors():
            return expense_of(self._generated().replace_expense(generated_expense(expense)))

    async def replace_expense_async(self, expense: Expense) -> Expense:
        """
        Replace the expense that expense names by its identifier, and return it as it was.

        It refuses what replace_expense refuses.

        Args:
            expense: The expense.

        Returns:
            The expense as it was.

        """
        with library_errors():
            return expense_of(await answered(self._generated().replace_expense_async, generated_expense(expense)))

    def remove_expense(self, expense_id: ExpenseId) -> Expense:
        """
        Remove the expense with the identifier expense_id and return it.

        It blocks the calling thread while another call holds the group's lock. The library refuses an expense the group does not hold with
        ``ExpenseGroupError.UnknownExpense``.

        Args:
            expense_id: The expense's identifier.

        Returns:
            The expense.

        """
        with library_errors():
            return expense_of(self._generated().remove_expense(expense_id))

    async def remove_expense_async(self, expense_id: ExpenseId) -> Expense:
        """
        Remove the expense with the identifier expense_id and return it.

        It refuses what remove_expense refuses.

        Args:
            expense_id: The expense's identifier.

        Returns:
            The expense.

        """
        with library_errors():
            return expense_of(await answered(self._generated().remove_expense_async, expense_id))

    def summary(self) -> Summary:
        """
        Add up the group's totals.

        Returns:
            The totals.

        """
        return summary_of(self._generated().summary())

    async def summary_async(self) -> Summary:
        """
        Add up the group's totals.

        Returns:
            The totals.

        """
        with library_errors():
            return summary_of(await answered(self._generated().summary_async))

    def members(self) -> tuple[Member, ...]:
        """
        List every member, archived ones included, in identifier order, which is creation order for generated identifiers.

        Returns:
            The members.

        """
        return tuple(member_of(member) for member in self._generated().members())

    async def members_async(self) -> tuple[Member, ...]:
        """
        List every member, archived ones included, in identifier order, which is creation order for generated identifiers.

        Returns:
            The members.

        """
        with library_errors():
            return tuple(member_of(member) for member in await answered(self._generated().members_async))

    def member(self, member_id: MemberId) -> Member | None:
        """
        Find the member with the identifier member_id, if the group holds them.

        It blocks the calling thread while another call holds the group's lock. The library refuses an identifier that is not one with an ``IdError``.

        Args:
            member_id: The member's identifier.

        Returns:
            The member, or none.

        """
        with library_errors():
            return optional(value=self._generated().member(member_id), convert=member_of)

    async def member_async(self, member_id: MemberId) -> Member | None:
        """
        Find the member with the identifier member_id, if the group holds them.

        It refuses what member refuses.

        Args:
            member_id: The member's identifier.

        Returns:
            The member, or none.

        """
        with library_errors():
            return optional(value=await answered(self._generated().member_async, member_id), convert=member_of)

    def is_archived(self, member_id: MemberId) -> bool | None:
        """
        Tell whether the member with the identifier member_id is archived, if the group holds them.

        It blocks the calling thread while another call holds the group's lock. The library refuses an identifier that is not one with an ``IdError``.

        Args:
            member_id: The member's identifier.

        Returns:
            Whether the member is archived, or none for a member the group does not hold.

        """
        with library_errors():
            return self._generated().is_archived(member_id)

    async def is_archived_async(self, member_id: MemberId) -> bool | None:
        """
        Tell whether the member with the identifier member_id is archived, if the group holds them.

        It refuses what is_archived refuses.

        Args:
            member_id: The member's identifier.

        Returns:
            Whether the member is archived, or none for a member the group does not hold.

        """
        with library_errors():
            return await answered(self._generated().is_archived_async, member_id)

    def add_member(self, member: Member) -> MemberId:
        """
        Add member under their identifier and return the identifier.

        It blocks the calling thread while another call holds the group's lock. The library refuses text that is not an identifier with an
        ``IdError``, an identifier the group holds with ``ExpenseGroupError.DuplicateMember``, a blank first name with ``MemberError.EmptyFirstName``,
        and an account with a blank name with ``PaymentAccountError.EmptyName``.

        Args:
            member: The member.

        Returns:
            The member's identifier.

        """
        with library_errors():
            return MemberId(self._generated().add_member(generated_member(member)))

    async def add_member_async(self, member: Member) -> MemberId:
        """
        Add member under their identifier and return the identifier.

        It refuses what add_member refuses.

        Args:
            member: The member.

        Returns:
            The member's identifier.

        """
        with library_errors():
            return MemberId(await answered(self._generated().add_member_async, generated_member(member)))

    def replace_member(self, member: Member) -> Member:
        """
        Replace the details of the member that member names by their identifier, and return them as they were.

        It blocks the calling thread while another call holds the group's lock. The library refuses what adding one refuses, and a member the group
        does not hold with ``ExpenseGroupError.UnknownMember``.

        Args:
            member: The member.

        Returns:
            The member as they were.

        """
        with library_errors():
            return member_of(self._generated().replace_member(generated_member(member)))

    async def replace_member_async(self, member: Member) -> Member:
        """
        Replace the details of the member that member names by their identifier, and return them as they were.

        It refuses what replace_member refuses.

        Args:
            member: The member.

        Returns:
            The member as they were.

        """
        with library_errors():
            return member_of(await answered(self._generated().replace_member_async, generated_member(member)))

    def archive_member(self, member_id: MemberId) -> None:
        """
        Archive the member with the identifier member_id: they keep their history and balance, and join no new expense.

        It blocks the calling thread while another call holds the group's lock. The library refuses a member the group does not hold with
        ``ExpenseGroupError.UnknownMember``.

        Args:
            member_id: The member's identifier.

        """
        with library_errors():
            self._generated().archive_member(member_id)

    async def archive_member_async(self, member_id: MemberId) -> None:
        """
        Archive the member with the identifier member_id: they keep their history and balance, and join no new expense.

        It refuses what archive_member refuses.

        Args:
            member_id: The member's identifier.

        """
        with library_errors():
            await answered(self._generated().archive_member_async, member_id)

    def unarchive_member(self, member_id: MemberId) -> None:
        """
        Make the archived member with the identifier member_id active again.

        It blocks the calling thread while another call holds the group's lock. The library refuses a member the group does not hold with
        ``ExpenseGroupError.UnknownMember``.

        Args:
            member_id: The member's identifier.

        """
        with library_errors():
            self._generated().unarchive_member(member_id)

    async def unarchive_member_async(self, member_id: MemberId) -> None:
        """
        Make the archived member with the identifier member_id active again.

        It refuses what unarchive_member refuses.

        Args:
            member_id: The member's identifier.

        """
        with library_errors():
            await answered(self._generated().unarchive_member_async, member_id)

    def remove_member(self, member_id: MemberId) -> Member:
        """
        Remove the member with the identifier member_id, who appears in no entry, and return them.

        It blocks the calling thread while another call holds the group's lock. The library refuses a member the group does not hold with
        ``ExpenseGroupError.UnknownMember``, and one entries still name with ``ExpenseGroupError.MemberInUse``, which names the entries; archive such
        a member instead.

        Args:
            member_id: The member's identifier.

        Returns:
            The member.

        """
        with library_errors():
            return member_of(self._generated().remove_member(member_id))

    async def remove_member_async(self, member_id: MemberId) -> Member:
        """
        Remove the member with the identifier member_id, who appears in no entry, and return them.

        It refuses what remove_member refuses.

        Args:
            member_id: The member's identifier.

        Returns:
            The member.

        """
        with library_errors():
            return member_of(await answered(self._generated().remove_member_async, member_id))

    def name(self) -> str:
        """
        Read the group's name.

        Returns:
            The name.

        """
        return self._generated().name()

    async def name_async(self) -> str:
        """
        Read the group's name.

        Returns:
            The name.

        """
        with library_errors():
            return await answered(self._generated().name_async)

    def set_name(self, name: str) -> None:
        """
        Rename the group.

        It blocks the calling thread while another call holds the group's lock. The library refuses a blank name with ``ExpenseGroupError.EmptyName``.

        Args:
            name: The new name.

        """
        with library_errors():
            self._generated().set_name(name)

    async def set_name_async(self, name: str) -> None:
        """
        Rename the group.

        It refuses what set_name refuses.

        Args:
            name: The new name.

        """
        with library_errors():
            await answered(self._generated().set_name_async, name)

    def settlement(self, strategy: SettlementStrategy) -> SettlementPlan:
        """
        Plan the payments that settle every balance by strategy.

        It blocks the calling thread while another call holds the group's lock. The library refuses an exact plan of more open balances than its table
        fits with ``SettlementError.OutOfMemory``.

        Args:
            strategy: How the payments are planned.

        Returns:
            The settlement.

        """
        with library_errors():
            return settlement_of(self._generated().settlement(generated_strategy(strategy)))

    async def settlement_async(self, strategy: SettlementStrategy) -> SettlementPlan:
        """
        Plan the payments that settle every balance by strategy.

        It refuses what settlement refuses.

        Args:
            strategy: How the payments are planned.

        Returns:
            The settlement.

        """
        with library_errors():
            return settlement_of(await answered(self._generated().settlement_async, generated_strategy(strategy)))

    def transfers(self) -> tuple[Transfer, ...]:
        """
        List every transfer, in identifier order, which is creation order for generated identifiers.

        Returns:
            The transfers.

        """
        return tuple(transfer_of(transfer) for transfer in self._generated().transfers())

    async def transfers_async(self) -> tuple[Transfer, ...]:
        """
        List every transfer, in identifier order, which is creation order for generated identifiers.

        Returns:
            The transfers.

        """
        with library_errors():
            return tuple(transfer_of(transfer) for transfer in await answered(self._generated().transfers_async))

    def transfer(self, transfer_id: TransferId) -> Transfer | None:
        """
        Find the transfer with the identifier transfer_id, if the group holds it.

        It blocks the calling thread while another call holds the group's lock. The library refuses an identifier that is not one with an ``IdError``.

        Args:
            transfer_id: The transfer's identifier.

        Returns:
            The transfer, or none.

        """
        with library_errors():
            return optional(value=self._generated().transfer(transfer_id), convert=transfer_of)

    async def transfer_async(self, transfer_id: TransferId) -> Transfer | None:
        """
        Find the transfer with the identifier transfer_id, if the group holds it.

        It refuses what transfer refuses.

        Args:
            transfer_id: The transfer's identifier.

        Returns:
            The transfer, or none.

        """
        with library_errors():
            return optional(value=await answered(self._generated().transfer_async, transfer_id), convert=transfer_of)

    def transfer_amount(self, transfer_id: TransferId) -> Money | None:
        """
        Work out the amount in the group currency of the transfer with the identifier transfer_id, if the group holds it.

        It blocks the calling thread while another call holds the group's lock. The library refuses an identifier that is not one with an ``IdError``.

        Args:
            transfer_id: The transfer's identifier.

        Returns:
            The amount, or none.

        """
        with library_errors():
            return optional(value=self._generated().transfer_amount(transfer_id), convert=money_of)

    async def transfer_amount_async(self, transfer_id: TransferId) -> Money | None:
        """
        Work out the amount in the group currency of the transfer with the identifier transfer_id, if the group holds it.

        It refuses what transfer_amount refuses.

        Args:
            transfer_id: The transfer's identifier.

        Returns:
            The amount, or none.

        """
        with library_errors():
            return optional(value=await answered(self._generated().transfer_amount_async, transfer_id), convert=money_of)

    def add_transfer(self, transfer: Transfer) -> TransferId:
        """
        Add transfer under its identifier and return the identifier.

        It blocks the calling thread while another call holds the group's lock. The library refuses text that is not an identifier with an
        ``IdError``, an identifier the group holds with ``ExpenseGroupError.DuplicateTransfer``, a transfer that does not build, such as one from a
        member to themselves, with a ``TransferError``, and one that names a member the group does not hold with ``ExpenseGroupError.UnknownMember``.

        Args:
            transfer: The transfer.

        Returns:
            The transfer's identifier.

        """
        with library_errors():
            return TransferId(self._generated().add_transfer(generated_transfer(transfer)))

    async def add_transfer_async(self, transfer: Transfer) -> TransferId:
        """
        Add transfer under its identifier and return the identifier.

        It refuses what add_transfer refuses.

        Args:
            transfer: The transfer.

        Returns:
            The transfer's identifier.

        """
        with library_errors():
            return TransferId(await answered(self._generated().add_transfer_async, generated_transfer(transfer)))

    def replace_transfer(self, transfer: Transfer) -> Transfer:
        """
        Replace the transfer that transfer names by its identifier, and return it as it was.

        It blocks the calling thread while another call holds the group's lock. The library refuses what adding one refuses, and a transfer the group
        does not hold with ``ExpenseGroupError.UnknownTransfer``.

        Args:
            transfer: The transfer.

        Returns:
            The transfer as it was.

        """
        with library_errors():
            return transfer_of(self._generated().replace_transfer(generated_transfer(transfer)))

    async def replace_transfer_async(self, transfer: Transfer) -> Transfer:
        """
        Replace the transfer that transfer names by its identifier, and return it as it was.

        It refuses what replace_transfer refuses.

        Args:
            transfer: The transfer.

        Returns:
            The transfer as it was.

        """
        with library_errors():
            return transfer_of(await answered(self._generated().replace_transfer_async, generated_transfer(transfer)))

    def remove_transfer(self, transfer_id: TransferId) -> Transfer:
        """
        Remove the transfer with the identifier transfer_id and return it.

        It blocks the calling thread while another call holds the group's lock. The library refuses a transfer the group does not hold with
        ``ExpenseGroupError.UnknownTransfer``.

        Args:
            transfer_id: The transfer's identifier.

        Returns:
            The transfer.

        """
        with library_errors():
            return transfer_of(self._generated().remove_transfer(transfer_id))

    async def remove_transfer_async(self, transfer_id: TransferId) -> Transfer:
        """
        Remove the transfer with the identifier transfer_id and return it.

        It refuses what remove_transfer refuses.

        Args:
            transfer_id: The transfer's identifier.

        Returns:
            The transfer.

        """
        with library_errors():
            return transfer_of(await answered(self._generated().remove_transfer_async, transfer_id))

    def note(self) -> str | None:
        """
        Read the group's note, if it has one.

        Returns:
            The note, or none.

        """
        return self._generated().note()

    async def note_async(self) -> str | None:
        """
        Read the group's note, if it has one.

        Returns:
            The note, or none.

        """
        with library_errors():
            return await answered(self._generated().note_async)

    def set_note(self, note: str | None) -> None:
        """
        Set the group's note, trimmed; none or blank text clears it.

        Args:
            note: The note, or none.

        """
        self._generated().set_note(note)

    async def set_note_async(self, note: str | None) -> None:
        """
        Set the group's note, trimmed; none or blank text clears it.

        Args:
            note: The note, or none.

        """
        with library_errors():
            await answered(self._generated().set_note_async, note)

    def language(self) -> Language | None:
        """
        Read the language the apps show the group in, if it has one.

        Returns:
            The language, or none.

        """
        return optional(value=self._generated().language(), convert=language_of)

    async def language_async(self) -> Language | None:
        """
        Read the language the apps show the group in, if it has one.

        Returns:
            The language, or none.

        """
        with library_errors():
            return optional(value=await answered(self._generated().language_async), convert=language_of)

    def set_language(self, language: Language | None) -> None:
        """
        Set the language the apps show the group in; none clears it.

        Args:
            language: The language, or none.

        """
        with library_errors():
            self._generated().set_language(None if language is None else str(language))

    async def set_language_async(self, language: Language | None) -> None:
        """
        Set the language the apps show the group in; none clears it.

        It refuses what set_language refuses.

        Args:
            language: The language, or none.

        """
        with library_errors():
            await answered(self._generated().set_language_async, None if language is None else str(language))

    def save(self) -> str:
        """
        Save the group as JSON, which ExpenseGroup.load reads back.

        Returns:
            The saved group.

        """
        return self._generated().save()

    async def save_async(self) -> str:
        """
        Save the group as JSON, which ExpenseGroup.load reads back.

        Returns:
            The saved group.

        """
        with library_errors():
            return await answered(self._generated().save_async)
