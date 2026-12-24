"""Check the asynchronous form of every call, the read handle, and the cancellation of a call through its task."""

import asyncio
import copy
import math
import os
import subprocess
import sys
from collections.abc import Coroutine, Mapping
from typing import Any, Final, final

import pytest

from conftest import Flat
from eranos import (
    Category,
    CategoryId,
    CurrencyCode,
    CurrencyRate,
    ExchangeRate,
    Expense,
    ExpenseGroup,
    ExpenseGroupError,
    ExpenseGroupId,
    ExpenseGroupReader,
    ExpenseId,
    ExpenseShares,
    InvalidJsonError,
    Language,
    LocalCost,
    Member,
    MemberId,
    SettlementPlan,
    SettlementStrategy,
    Summary,
    Transfer,
    TransferId,
)


def test_an_app_that_awaits_no_call_never_loads_asyncio() -> None:
    """An import that loaded asyncio would make a command-line tool that uses only the blocking calls slower to start."""
    program: Final[str] = """
import sys

import eranos

eranos.ExpenseGroup.create(name='Flat', currency=eranos.CurrencyCode('EUR')).name()
sys.exit('asyncio' in sys.modules)
"""
    environment: Final[Mapping[str, str]] = {**os.environ, 'PYTHONPATH': os.pathsep.join(sys.path)}
    assert subprocess.run([sys.executable, '-c', program], check=False, env=environment).returncode == 0


def test_every_asynchronous_read_returns_what_its_synchronous_form_returns(flat: Flat) -> None:
    """An asynchronous read that returned otherwise than its synchronous form would give an app two answers to one question."""

    async def reads() -> None:
        group: Final[ExpenseGroup] = flat.group
        assert await group.id_async() == group.id()
        assert await group.name_async() == group.name()
        assert await group.currency_async() == group.currency()
        assert await group.note_async() == group.note()
        assert await group.language_async() == group.language()
        assert await group.save_async() == group.save()
        assert await group.categories_async() == group.categories()
        assert await group.category_async(flat.food) == group.category(flat.food)
        assert await group.expenses_async() == group.expenses()
        assert await group.expense_async(flat.dinner) == group.expense(flat.dinner)
        assert await group.expense_shares_async(flat.dinner) == group.expense_shares(flat.dinner)
        assert await group.summary_async() == group.summary()
        assert await group.members_async() == group.members()
        assert await group.member_async(flat.ana) == group.member(flat.ana)
        assert await group.is_archived_async(flat.ana) == group.is_archived(flat.ana)
        assert await group.settlement_async(SettlementStrategy.Greedy) == group.settlement(SettlementStrategy.Greedy)
        assert await group.transfers_async() == group.transfers()
        assert await group.transfer_async(flat.repayment) == group.transfer(flat.repayment)
        assert await group.transfer_amount_async(flat.repayment) == group.transfer_amount(flat.repayment)

    asyncio.run(reads())


def test_every_asynchronous_change_of_an_entry_does_what_its_synchronous_form_does(flat: Flat) -> None:
    """
    An asynchronous change that did otherwise than its synchronous form would leave an app's entries in another state.

    A member it removed who still read as archived or active would stay on the app's list of members.
    """

    async def changes() -> None:
        group: Final[ExpenseGroup] = flat.group
        lunch: Final[ExpenseId] = await group.add_expense_async(flat.expense(name='Lunch', payer=flat.bob, members=(flat.ana,)))
        added: Final[Expense | None] = group.expense(lunch)
        assert added is not None

        brunch: Final[Expense] = copy.replace(added, name='Brunch')
        assert await group.replace_expense_async(brunch) == added
        assert await group.remove_expense_async(lunch) == brunch

        cash: Final[TransferId] = await group.add_transfer_async(
            Transfer.create(sender=flat.ana, receiver=flat.bob, cost=LocalCost(flat.euros(cents=100)), date=flat.day)
        )
        sent: Final[Transfer | None] = group.transfer(cash)
        assert sent is not None

        coins: Final[Transfer] = copy.replace(sent, note='Coins')
        assert await group.replace_transfer_async(coins) == sent
        assert await group.remove_transfer_async(cash) == coins

        carla: Final[MemberId] = await group.add_member_async(Member.create(first_name='Carla'))
        joined: Final[Member | None] = group.member(carla)
        assert joined is not None

        maria: Final[Member] = copy.replace(joined, first_name='Carla Maria')
        assert await group.replace_member_async(maria) == joined

        await group.archive_member_async(carla)
        assert group.is_archived(carla) is True
        assert await group.is_archived_async(carla) is True

        await group.unarchive_member_async(carla)
        assert group.is_archived(carla) is False
        assert await group.is_archived_async(carla) is False
        assert await group.remove_member_async(carla) == maria
        assert group.is_archived(carla) is None
        assert await group.is_archived_async(carla) is None

        drinks: Final[CategoryId] = await group.add_category_async(Category.create(name='Drinks'))
        coffee: Final[Category] = Category(id=drinks, name='Coffee')

        assert await group.replace_category_async(coffee) == Category(id=drinks, name='Drinks')
        assert await group.remove_category_async(drinks) == coffee

    asyncio.run(changes())


def test_every_asynchronous_change_of_the_details_does_what_its_synchronous_form_does(flat: Flat) -> None:
    """An asynchronous change of the group's details that did otherwise than its synchronous form would show an app another group."""

    async def changes() -> None:
        group: Final[ExpenseGroup] = flat.group
        await group.set_name_async('Home')
        await group.set_note_async('Bills')
        await group.set_language_async(Language('ro-RO'))
        assert group.name() == 'Home'
        assert group.note() == 'Bills'
        assert group.language() == Language('ro-RO')

        await group.set_note_async(note=None)
        await group.set_language_async(language=None)
        assert group.note() is None
        assert group.language() is None

        await group.set_note_async(' Rent\n')
        assert group.note() == 'Rent'

        await group.set_note_async(' ')
        assert group.note() is None

        await group.change_currency_async(currency=CurrencyCode('RON'), rates=[CurrencyRate(currency=flat.euro, rate=ExchangeRate('5'))])
        assert group.currency() == CurrencyCode('RON')

        with await ExpenseGroup.load_async(group.save()) as loaded:
            assert loaded.save() == group.save()

    asyncio.run(changes())


def test_an_asynchronous_call_reports_the_error_its_synchronous_form_raises(flat: Flat) -> None:
    """An asynchronous call that swallowed its failure would leave an app waiting for a change that never happened."""
    nobody: Final[MemberId] = MemberId('0199a000-0000-7000-8000-00000000ffff')

    async def calls() -> None:
        with pytest.raises(ExpenseGroupError) as removing:
            await flat.group.remove_member_async(nobody)
        assert removing.value.failure == ExpenseGroupError.UnknownMember(member=nobody)

        with pytest.raises(ExpenseGroupError) as archiving:
            await flat.group.archive_member_async(nobody)
        assert archiving.value.failure == ExpenseGroupError.UnknownMember(member=nobody)

        with pytest.raises(InvalidJsonError):
            await ExpenseGroup.load_async('{')

    asyncio.run(calls())


def test_a_reader_reads_the_group_until_it_is_released(flat: Flat) -> None:
    """
    A read handle that let a change in, or read after its release, would show a report two states of one group.

    One that read a member the group does not hold as active would list in the report a member the group refuses.
    """
    group: Final[ExpenseGroup] = flat.group
    group.archive_member(flat.bob)

    with group.read() as reader:
        assert reader.id() == group.id()
        assert reader.name() == 'Flat'
        assert reader.currency() == flat.euro
        assert reader.note() == 'Rent'
        assert reader.language() == Language('pt-PT')
        assert reader.save() == group.save()
        assert reader.categories() == group.categories()
        assert reader.category(flat.food) == group.category(flat.food)
        assert reader.expenses() == group.expenses()
        assert reader.expense(flat.dinner) == group.expense(flat.dinner)
        assert reader.expense_shares(flat.dinner) == group.expense_shares(flat.dinner)
        assert reader.summary() == group.summary()
        assert reader.members() == group.members()
        assert reader.member(flat.ana) == group.member(flat.ana)
        assert reader.is_archived(flat.ana) is False
        assert reader.is_archived(flat.bob) is True
        assert reader.is_archived(MemberId('0199a000-0000-7000-8000-00000000ffff')) is None
        assert reader.settlement(SettlementStrategy.Direct) == group.settlement(SettlementStrategy.Direct)
        assert reader.transfers() == group.transfers()
        assert reader.transfer(flat.repayment) == group.transfer(flat.repayment)
        assert reader.transfer_amount(flat.repayment) == flat.euros(cents=1000)

    with pytest.raises(RuntimeError, match='released'):
        reader.name()

    async def read() -> str:
        with await group.read_async() as asynchronous:
            return asynchronous.name()

    assert asyncio.run(read()) == 'Flat'


def test_a_writer_reads_the_group_as_the_group_does(flat: Flat) -> None:
    """
    A write handle that let another call in would show a report two states of one group.

    One that answered another way than the group would show an app entries, totals, or plans the group does not hold.
    """
    group: Final[ExpenseGroup] = flat.group
    group.archive_member(flat.bob)

    group_id: Final[ExpenseGroupId] = group.id()
    saved: Final[str] = group.save()
    categories: Final[tuple[Category, ...]] = group.categories()
    expenses: Final[tuple[Expense, ...]] = group.expenses()
    shares: Final[ExpenseShares | None] = group.expense_shares(flat.dinner)
    summary: Final[Summary] = group.summary()
    members: Final[tuple[Member, ...]] = group.members()
    settlement: Final[SettlementPlan] = group.settlement(SettlementStrategy.Direct)
    transfers: Final[tuple[Transfer, ...]] = group.transfers()

    with group.write() as writer:
        assert writer.id() == group_id
        assert writer.name() == 'Flat'
        assert writer.currency() == flat.euro
        assert writer.note() == 'Rent'
        assert writer.language() == Language('pt-PT')
        assert writer.save() == saved
        assert writer.categories() == categories
        assert writer.category(flat.food) == categories[-1]
        assert writer.expenses() == expenses
        assert writer.expense(flat.dinner) == expenses[0]
        assert writer.expense_shares(flat.dinner) == shares
        assert writer.summary() == summary
        assert writer.members() == members
        assert writer.member(flat.ana) == members[0]
        assert writer.is_archived(flat.ana) is False
        assert writer.is_archived(flat.bob) is True
        assert writer.settlement(SettlementStrategy.Direct) == settlement
        assert writer.transfers() == transfers
        assert writer.transfer(flat.repayment) == transfers[0]
        assert writer.transfer_amount(flat.repayment) == flat.euros(cents=1000)

    with pytest.raises(RuntimeError, match='released'):
        writer.name()


def test_a_writer_changes_the_group_until_it_is_released(flat: Flat) -> None:
    """
    A write handle whose change did not take effect, or ran after its release, would change a group the app no longer holds the lock of.

    One held after its block would stop every later call.
    """
    group: Final[ExpenseGroup] = flat.group
    with group.write() as writer:
        writer.set_name('Home')
        writer.set_note(note=None)
        writer.set_language(language=None)
        assert writer.name() == 'Home'
        assert writer.note() is None
        assert writer.language() is None

        food: Final[Category | None] = writer.category(flat.food)
        assert food is not None
        assert writer.replace_category(food) == food

        dinner: Final[Expense | None] = writer.expense(flat.dinner)
        assert dinner is not None
        assert writer.replace_expense(dinner) == dinner
        assert writer.remove_expense(flat.dinner) == dinner
        assert writer.add_expense(dinner) == flat.dinner

        repayment: Final[Transfer | None] = writer.transfer(flat.repayment)
        assert repayment is not None
        assert writer.replace_transfer(repayment) == repayment
        assert writer.remove_transfer(flat.repayment) == repayment
        assert writer.add_transfer(repayment) == flat.repayment

        carol: Final[MemberId] = writer.add_member(Member.create(first_name='Carol'))
        popa: Final[Member | None] = writer.member(carol)
        assert popa is not None
        assert writer.replace_member(popa) == popa

        writer.archive_member(carol)
        assert writer.is_archived(carol) is True

        writer.unarchive_member(carol)
        assert writer.remove_member(carol) == popa
        assert writer.remove_category(flat.food) == food
        assert writer.add_category(food) == flat.food

        lei: Final[CurrencyCode] = CurrencyCode('RON')
        writer.change_currency(currency=lei, rates=[CurrencyRate(currency=flat.euro, rate=ExchangeRate('5'))])
        assert writer.currency() == lei

    with pytest.raises(RuntimeError, match='released'):
        writer.set_name('Flat')
    assert group.name() == 'Home'

    async def write() -> str:
        with await group.write_async() as asynchronous:
            asynchronous.set_name('Flat')

            return asynchronous.name()

    assert asyncio.run(write()) == 'Flat'


def test_a_change_waiting_behind_a_reader_is_cancelled_and_leaves_the_group_as_it_was(flat: Flat) -> None:
    """
    A cancelled change that still ran would change the group after the app gave it up.

    One that kept waiting would hold the lock's queue, and every later read would wait behind it.
    """

    async def change() -> None:
        reader: Final[ExpenseGroupReader] = await flat.group.read_async()
        changing: Final[asyncio.Task[None]] = asyncio.create_task(
            flat.group.change_currency_async(currency=CurrencyCode('RON'), rates=[CurrencyRate(currency=flat.euro, rate=ExchangeRate('5'))]),
            eager_start=True,
        )

        await asyncio.sleep(delay=0)
        assert not changing.done()

        changing.cancel()

        with pytest.raises(asyncio.CancelledError):
            await changing

        reader.release()

    asyncio.run(change())
    assert flat.group.currency() == flat.euro


async def _cancelled_once_polled[Answer](call: Coroutine[Any, Any, Answer]) -> asyncio.Task[Answer]:
    """
    Cancel call once the library ran its first poll, which completes a call on a group no other call holds.

    Args:
        call: The call.

    Returns:
        The call's task, done.

    """
    task: Final[asyncio.Task[Answer]] = asyncio.create_task(call)
    await asyncio.sleep(delay=0)
    task.cancel()
    await asyncio.wait([task])

    return task


def test_a_handle_granted_to_a_cancelled_call_is_released(flat: Flat) -> None:
    """A lock taken for a call whose task was cancelled would keep every later call of the group waiting for good."""

    async def cancel() -> str:
        for take in (flat.group.write_async, flat.group.read_async):
            task = await _cancelled_once_polled(take())
            assert task.cancelled()

        async with asyncio.timeout(delay=5):
            await flat.group.set_name_async('Home')

            return await flat.group.name_async()

    assert asyncio.run(cancel()) == 'Home'


def test_a_change_made_before_its_cancellation_returns_its_result(flat: Flat) -> None:
    """A change reported as cancelled although the group holds it would be made twice by an app that tries again."""

    async def cancel() -> None:
        carol: Final[Member] = Member.create(first_name='Carol')
        task: Final[asyncio.Task[MemberId]] = await _cancelled_once_polled(flat.group.add_member_async(carol))

        assert (carol in flat.group.members()) == (not task.cancelled())
        assert task.result() == carol.id

    asyncio.run(cancel())


@final
class _SiblingError(Exception):
    """The failure of a task beside the one that calls the library."""


async def _waited_for[Answer](call: Coroutine[Any, Any, Answer]) -> Answer:
    """
    Await call with ``asyncio.wait_for``, whose time runs out before the library's first poll of the call.

    A time of zero would cancel the call before it starts, so the time is the smallest one above it.

    Args:
        call: The call.

    Returns:
        The call's answer.

    """
    return await asyncio.wait_for(call, timeout=math.ulp(0.0))


async def _timed[Answer](call: Coroutine[Any, Any, Answer]) -> Answer:
    """
    Await call in a block of ``asyncio.timeout``, whose time runs out before the library's first poll of the call.

    Args:
        call: The call.

    Returns:
        The call's answer.

    """
    async with asyncio.timeout(delay=0):
        return await call


async def _sibling_failed[Answer](call: Coroutine[Any, Any, Answer]) -> asyncio.Task[Answer]:
    """
    Run call in a task group whose other task fails, so the group cancels the call once the library ran its first poll.

    Args:
        call: The call.

    Returns:
        The call's task, done.

    """

    # A task group runs coroutines alone, and this one fails at its first step, before the library's first poll of the call.
    async def fail() -> None:  # ruff: ignore[unused-async]
        raise _SiblingError

    task: asyncio.Task[Answer] | None = None

    with pytest.raises(ExceptionGroup) as failed:
        async with asyncio.TaskGroup() as tasks:
            task = tasks.create_task(call)
            tasks.create_task(fail())
    assert [type(error) for error in failed.value.exceptions] == [_SiblingError]
    assert task is not None

    return task


async def _renamed(*, group: ExpenseGroup, name: str) -> str:
    """
    Rename group, which waits for good behind a lock that nothing releases, and read its name.

    Args:
        group: The group.
        name: The new name.

    Returns:
        The group's name.

    """
    async with asyncio.timeout(delay=5):
        await group.set_name_async(name)

        return await group.name_async()


def test_a_change_made_before_its_time_runs_out_returns_its_result(flat: Flat) -> None:
    """A change reported as out of time although the group holds it would be made twice by an app that tries again."""

    async def change() -> None:
        for limited in (_waited_for, _timed):
            carol = Member.create(first_name='Carol')
            assert await limited(flat.group.add_member_async(carol)) == carol.id
            assert carol in await flat.group.members_async()
            assert await _renamed(group=flat.group, name=limited.__name__) == limited.__name__

    asyncio.run(change())


def test_a_handle_granted_to_a_call_out_of_time_is_released(flat: Flat) -> None:
    """A lock taken for a call whose time ran out would keep every later call of the group waiting for good."""

    async def take() -> None:
        for limited in (_waited_for, _timed):
            for granting in (flat.group.read_async, flat.group.write_async):
                with pytest.raises(TimeoutError):
                    await limited(granting())
                assert await _renamed(group=flat.group, name=limited.__name__) == limited.__name__

    asyncio.run(take())


def test_a_reader_whose_time_runs_out_as_a_writer_leaves_holds_no_lock(flat: Flat) -> None:
    """
    A lock granted to a reader as its time runs out, and not released, would keep every later change of the group waiting for good.

    The writer releases the lock before the reader's first poll, between that poll and its cancellation, and after both.
    """

    async def read() -> None:
        for turns in range(6):
            writer = await flat.group.write_async()
            waiting = asyncio.create_task(_timed(flat.group.read_async()))

            for _ in range(turns):
                await asyncio.sleep(delay=0)

            writer.release()

            with pytest.raises(TimeoutError):
                await waiting
            assert await _renamed(group=flat.group, name=f'Flat {turns}') == f'Flat {turns}'

    asyncio.run(read())


def test_a_change_made_before_a_sibling_fails_returns_its_result(flat: Flat) -> None:
    """A change that a failed task group reported as cancelled, although the group holds it, would be made twice by an app that tries again."""

    async def change() -> None:
        carol: Final[Member] = Member.create(first_name='Carol')
        task: Final[asyncio.Task[MemberId]] = await _sibling_failed(flat.group.add_member_async(carol))

        assert task.result() == carol.id
        assert carol in await flat.group.members_async()
        assert await _renamed(group=flat.group, name='Home') == 'Home'

    asyncio.run(change())


def test_a_handle_granted_to_a_call_whose_sibling_failed_is_released(flat: Flat) -> None:
    """A lock taken for a call that a failed task group cancelled would keep every later call of the group waiting for good."""

    async def take() -> None:
        for granting in (flat.group.read_async, flat.group.write_async):
            task = await _sibling_failed(granting())
            assert task.cancelled()
            assert await _renamed(group=flat.group, name=granting.__name__) == granting.__name__

    asyncio.run(take())
