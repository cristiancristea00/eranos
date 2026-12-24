"""Check the asynchronous form of every call, the read handle, and the cancellation of a call through its task."""

import asyncio
import copy
from collections.abc import Coroutine
from typing import Any, Final

import pytest

from conftest import Flat
from eranos import (
    Category,
    CurrencyCode,
    CurrencyRate,
    ExchangeRate,
    ExpenseGroup,
    ExpenseGroupError,
    InvalidJsonError,
    Language,
    LocalCost,
    Member,
    MemberId,
    SettlementStrategy,
    Transfer,
)


def test_every_asynchronous_read_returns_what_its_synchronous_form_returns(flat: Flat) -> None:
    """An asynchronous read that returned otherwise than its synchronous form would give an app two answers to one question."""

    async def reads() -> None:
        group = flat.group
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
        assert await group.settlement_async(SettlementStrategy.GREEDY) == group.settlement(SettlementStrategy.GREEDY)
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
        group = flat.group
        lunch = await group.add_expense_async(flat.expense('Lunch', flat.bob, (flat.ana,)))
        added = group.expense(lunch)
        assert added is not None
        brunch = copy.replace(added, name='Brunch')
        assert await group.replace_expense_async(brunch) == added
        assert await group.remove_expense_async(lunch) == brunch
        cash = await group.add_transfer_async(Transfer.create(sender=flat.ana, receiver=flat.bob, cost=LocalCost(flat.euros(100)), date=flat.day))
        sent = group.transfer(cash)
        assert sent is not None
        coins = copy.replace(sent, note='Coins')
        assert await group.replace_transfer_async(coins) == sent
        assert await group.remove_transfer_async(cash) == coins
        carla = await group.add_member_async(Member.create(first_name='Carla'))
        joined = group.member(carla)
        assert joined is not None
        maria = copy.replace(joined, first_name='Carla Maria')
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
        drinks = await group.add_category_async(Category.create(name='Drinks'))
        coffee = Category(id=drinks, name='Coffee')
        assert await group.replace_category_async(coffee) == Category(id=drinks, name='Drinks')
        assert await group.remove_category_async(drinks) == coffee

    asyncio.run(changes())


def test_every_asynchronous_change_of_the_details_does_what_its_synchronous_form_does(flat: Flat) -> None:
    """An asynchronous change of the group's details that did otherwise than its synchronous form would show an app another group."""

    async def changes() -> None:
        group = flat.group
        await group.set_name_async('Home')
        await group.set_note_async('Bills')
        await group.set_language_async(Language('ro-RO'))
        assert group.name() == 'Home'
        assert group.note() == 'Bills'
        assert group.language() == Language('ro-RO')
        await group.set_note_async(None)
        await group.set_language_async(None)
        assert group.note() is None
        assert group.language() is None
        await group.set_note_async(' Rent\n')
        assert group.note() == 'Rent'
        await group.set_note_async(' ')
        assert group.note() is None
        await group.change_currency_async(CurrencyCode('RON'), [CurrencyRate(flat.euro, ExchangeRate('5'))])
        assert group.currency() == CurrencyCode('RON')
        with await ExpenseGroup.load_async(group.save()) as loaded:
            assert loaded.save() == group.save()

    asyncio.run(changes())


def test_an_asynchronous_call_reports_the_error_its_synchronous_form_raises(flat: Flat) -> None:
    """An asynchronous call that swallowed its failure would leave an app waiting for a change that never happened."""
    nobody = MemberId('0199a000-0000-7000-8000-00000000ffff')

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
    group = flat.group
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
        assert reader.settlement(SettlementStrategy.DIRECT) == group.settlement(SettlementStrategy.DIRECT)
        assert reader.transfers() == group.transfers()
        assert reader.transfer(flat.repayment) == group.transfer(flat.repayment)
        assert reader.transfer_amount(flat.repayment) == flat.euros(1000)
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
    group = flat.group
    group.archive_member(flat.bob)
    group_id = group.id()
    saved = group.save()
    categories = group.categories()
    expenses = group.expenses()
    shares = group.expense_shares(flat.dinner)
    summary = group.summary()
    members = group.members()
    settlement = group.settlement(SettlementStrategy.DIRECT)
    transfers = group.transfers()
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
        assert writer.settlement(SettlementStrategy.DIRECT) == settlement
        assert writer.transfers() == transfers
        assert writer.transfer(flat.repayment) == transfers[0]
        assert writer.transfer_amount(flat.repayment) == flat.euros(1000)
    with pytest.raises(RuntimeError, match='released'):
        writer.name()


def test_a_writer_changes_the_group_until_it_is_released(flat: Flat) -> None:
    """
    A write handle whose change did not take effect, or ran after its release, would change a group the app no longer holds the lock of.

    One held after its block would stop every later call.
    """
    group = flat.group
    with group.write() as writer:
        writer.set_name('Home')
        writer.set_note(None)
        writer.set_language(None)
        assert (writer.name(), writer.note(), writer.language()) == ('Home', None, None)
        food = writer.category(flat.food)
        assert food is not None
        assert writer.replace_category(food) == food
        dinner = writer.expense(flat.dinner)
        assert dinner is not None
        assert writer.replace_expense(dinner) == dinner
        assert writer.remove_expense(flat.dinner) == dinner
        assert writer.add_expense(dinner) == flat.dinner
        repayment = writer.transfer(flat.repayment)
        assert repayment is not None
        assert writer.replace_transfer(repayment) == repayment
        assert writer.remove_transfer(flat.repayment) == repayment
        assert writer.add_transfer(repayment) == flat.repayment
        carol = writer.add_member(Member.create(first_name='Carol'))
        popa = writer.member(carol)
        assert popa is not None
        assert writer.replace_member(popa) == popa
        writer.archive_member(carol)
        assert writer.is_archived(carol) is True
        writer.unarchive_member(carol)
        assert writer.remove_member(carol) == popa
        assert writer.remove_category(flat.food) == food
        assert writer.add_category(food) == flat.food
        lei = CurrencyCode('RON')
        writer.change_currency(lei, [CurrencyRate(flat.euro, ExchangeRate('5'))])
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
        reader = await flat.group.read_async()
        changing = asyncio.create_task(
            flat.group.change_currency_async(CurrencyCode('RON'), [CurrencyRate(flat.euro, ExchangeRate('5'))]), eager_start=True
        )
        await asyncio.sleep(0)
        assert not changing.done()
        changing.cancel()
        with pytest.raises(asyncio.CancelledError):
            await changing
        reader.release()

    asyncio.run(change())
    assert flat.group.currency() == flat.euro


async def cancelled_once_polled[Answer](call: Coroutine[Any, Any, Answer]) -> asyncio.Task[Answer]:
    """
    Cancel call once the library ran its first poll, which completes a call on a group no other call holds.

    Args:
        call: The call.

    Returns:
        The call's task, done.

    """
    task: Final[asyncio.Task[Answer]] = asyncio.create_task(call)
    await asyncio.sleep(0)
    task.cancel()
    await asyncio.wait([task])

    return task


def test_a_handle_granted_to_a_cancelled_call_is_released(flat: Flat) -> None:
    """A lock taken for a call whose task was cancelled would keep every later call of the group waiting for good."""

    async def cancel() -> str:
        for take in (flat.group.write_async, flat.group.read_async):
            task = await cancelled_once_polled(take())
            assert task.cancelled()

        async with asyncio.timeout(5):
            await flat.group.set_name_async('Home')

            return await flat.group.name_async()

    assert asyncio.run(cancel()) == 'Home'


def test_a_change_made_before_its_cancellation_returns_its_result(flat: Flat) -> None:
    """A change reported as cancelled although the group holds it would be made twice by an app that tries again."""

    async def cancel() -> None:
        carol: Final[Member] = Member.create(first_name='Carol')
        task: Final[asyncio.Task[MemberId]] = await cancelled_once_polled(flat.group.add_member_async(carol))
        assert (carol in flat.group.members()) == (not task.cancelled())
        assert task.result() == carol.id

    asyncio.run(cancel())
