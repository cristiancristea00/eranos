// The group, in both forms of every call, and its read handle. A call that answered another way than the group holds, a change
// that did not take effect, or a suspending form that differed from its blocking twin would show an app one group from a
// coroutine and another from a plain thread.

package eranos

import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.CoroutineStart
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.async
import kotlinx.coroutines.cancelAndJoin
import kotlinx.coroutines.delay
import kotlinx.coroutines.job
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.withContext
import kotlinx.coroutines.withTimeout
import kotlinx.coroutines.withTimeoutOrNull
import kotlinx.coroutines.yield
import org.junit.jupiter.api.Assertions.assertEquals
import org.junit.jupiter.api.Assertions.assertNotEquals
import org.junit.jupiter.api.Assertions.assertNull
import org.junit.jupiter.api.Assertions.assertTimeoutPreemptively
import org.junit.jupiter.api.Assertions.assertTrue
import org.junit.jupiter.api.Test
import kotlin.time.Duration.Companion.milliseconds
import kotlin.time.Duration.Companion.seconds
import kotlin.time.toJavaDuration

/** Every call of the group, blocking and suspending, and every read of its read handle. */
class ExpenseGroupTest {
    /**
     * A read that answered another way than the group holds would show an app entries, totals, or plans the group does not
     * have.
     */
    @Test
    fun everyBlockingReadAnswersWhatTheGroupHolds() {
        val flat = Flat()
        val group = flat.group

        assertTrue(group.idBlocking().value.isNotEmpty())
        assertEquals("Flat", group.nameBlocking())
        assertEquals(flat.euro, group.currencyBlocking())
        assertEquals("Rent", group.noteBlocking())
        assertEquals("pt-PT", group.languageBlocking().toString())

        val members = group.membersBlocking()
        assertEquals(listOf("Ana", "Bob"), members.map { it.firstName })
        assertEquals(members[0], group.memberBlocking(flat.ana))
        assertEquals(false, group.isArchivedBlocking(flat.ana))

        val categories = group.categoriesBlocking()
        assertEquals(listOf("Uncategorised", "Food"), categories.map { it.name })
        assertEquals(categories[1], group.categoryBlocking(flat.food))

        val expenses = group.expensesBlocking()
        assertEquals(listOf("Dinner"), expenses.map { it.name })
        assertEquals(expenses[0], group.expenseBlocking(flat.dinner))
        assertEquals(flat.euros(3_000), present(group.expenseSharesBlocking(flat.dinner)).total)

        val transfers = group.transfersBlocking()
        assertEquals(1, transfers.size)
        assertEquals(transfers[0], group.transferBlocking(flat.repayment))
        assertEquals(flat.euros(1_000), group.transferAmountBlocking(flat.repayment))
        assertEquals(flat.euros(3_000), group.summaryBlocking().totalSpent)
        assertEquals(listOf(flat.euros(500)), group.settlementBlocking(SettlementStrategy.Greedy).payments.map { it.amount })

        val json = group.saveBlocking()
        assertEquals(json, ExpenseGroup.loadBlocking(json).saveBlocking())
    }

    /**
     * A suspending read that answered another way than its blocking twin would show an app one group from a coroutine and
     * another from a thread.
     */
    @Test
    fun everySuspendingReadAnswersAsItsBlockingTwin() =
        runTest {
            val flat = Flat()
            val group = flat.group

            assertEquals(group.idBlocking(), group.id())
            assertEquals(group.nameBlocking(), group.name())
            assertEquals(group.currencyBlocking(), group.currency())
            assertEquals(group.noteBlocking(), group.note())
            assertEquals(group.languageBlocking(), group.language())
            assertEquals(group.membersBlocking(), group.members())
            assertEquals(group.memberBlocking(flat.bob), group.member(flat.bob))
            assertEquals(group.isArchivedBlocking(flat.bob), group.isArchived(flat.bob))
            assertEquals(group.categoriesBlocking(), group.categories())
            assertEquals(group.categoryBlocking(flat.food), group.category(flat.food))
            assertEquals(group.expensesBlocking(), group.expenses())
            assertEquals(group.expenseBlocking(flat.dinner), group.expense(flat.dinner))
            assertEquals(group.expenseSharesBlocking(flat.dinner), group.expenseShares(flat.dinner))
            assertEquals(group.transfersBlocking(), group.transfers())
            assertEquals(group.transferBlocking(flat.repayment), group.transfer(flat.repayment))
            assertEquals(group.transferAmountBlocking(flat.repayment), group.transferAmount(flat.repayment))
            assertEquals(group.summaryBlocking(), group.summary())

            for (strategy in SettlementStrategy.entries) {
                assertEquals(group.settlementBlocking(strategy), group.settlement(strategy))
            }

            val json = group.save()
            assertEquals(group.saveBlocking(), json)
            assertEquals(json, ExpenseGroup.load(json).save())
        }

    /**
     * A lookup of an identifier the group does not hold that found an entry, or read such a member as archived or active,
     * would show an app an entry or a member of another group.
     */
    @Test
    fun aLookupOfAnIdentifierTheGroupDoesNotHoldFindsNothing() =
        runTest {
            val flat = Flat()
            val stranger = Flat()
            val group = flat.group

            assertNull(group.memberBlocking(stranger.ana))
            assertNull(group.isArchivedBlocking(stranger.ana))
            assertNull(group.categoryBlocking(stranger.food))
            assertNull(group.expenseBlocking(stranger.dinner))
            assertNull(group.expenseSharesBlocking(stranger.dinner))
            assertNull(group.transferBlocking(stranger.repayment))
            assertNull(group.transferAmountBlocking(stranger.repayment))
            assertNull(group.member(stranger.ana))
            assertNull(group.isArchived(stranger.ana))
            assertNull(group.category(stranger.food))
            assertNull(group.expense(stranger.dinner))
            assertNull(group.expenseShares(stranger.dinner))
            assertNull(group.transfer(stranger.repayment))
            assertNull(group.transferAmount(stranger.repayment))

            group.withReadBlocking { reader ->
                assertNull(reader.member(stranger.ana))
                assertNull(reader.isArchived(stranger.ana))
                assertNull(reader.category(stranger.food))
                assertNull(reader.expense(stranger.dinner))
                assertNull(reader.expenseShares(stranger.dinner))
                assertNull(reader.transfer(stranger.repayment))
                assertNull(reader.transferAmount(stranger.repayment))
            }
            group.withWriteBlocking { writer ->
                assertNull(writer.member(stranger.ana))
                assertNull(writer.isArchived(stranger.ana))
                assertNull(writer.category(stranger.food))
                assertNull(writer.expense(stranger.dinner))
                assertNull(writer.expenseShares(stranger.dinner))
                assertNull(writer.transfer(stranger.repayment))
                assertNull(writer.transferAmount(stranger.repayment))
            }
            assertNull(ExpenseGroup("Trip", flat.euro).withRead { it.language() })
        }

    /**
     * A blocking change that did not take effect, or took another, would leave the group other than the app changed it, and a
     * member it removed that still read as archived or active would show an app a member the group no longer holds.
     */
    @Test
    fun everyBlockingChangeTakesEffect() {
        val flat = Flat()
        val group = flat.group
        val newcomer = Member("Carol")
        val carol = group.addBlocking(newcomer)

        assertEquals(newcomer, group.memberBlocking(carol))

        val renamed = present(group.memberBlocking(carol)).copy(lastName = "Popa")
        assertEquals("Carol", group.replaceBlocking(renamed).firstName)
        assertEquals("Popa", present(group.memberBlocking(carol)).lastName)

        group.archiveBlocking(carol)
        assertEquals(true, group.isArchivedBlocking(carol))

        group.unarchiveBlocking(carol)
        assertEquals(false, group.isArchivedBlocking(carol))
        assertEquals(renamed, group.removeBlocking(carol))
        assertNull(group.isArchivedBlocking(carol))

        val inUse = assertThrows<EranosException.ExpenseGroup> { group.removeBlocking(flat.ana) }
        assertEquals(ExpenseGroupFailure.MemberInUse(flat.ana, listOf(flat.dinner), listOf(flat.repayment)), inUse.failure)

        val travel = group.addBlocking(Category("Travel"))
        val stored = present(group.categoryBlocking(travel))

        assertEquals("Travel", group.replaceBlocking(stored.copy(name = "Trips")).name)
        assertEquals("Trips", group.removeBlocking(travel).name)

        val lunch = group.addBlocking(flat.expense("Lunch", flat.bob, listOf(flat.ana, flat.bob)))
        val stored2 = present(group.expenseBlocking(lunch))

        assertEquals("Lunch", group.replaceBlocking(stored2.copy(name = "Brunch")).name)
        assertEquals("Brunch", group.removeBlocking(lunch).name)

        val cash = group.addBlocking(Transfer(flat.ana, flat.bob, Cost.Local(flat.euros(100)), flat.day))
        val stored3 = present(group.transferBlocking(cash))

        assertEquals(null, group.replaceBlocking(stored3.copy(note = "Cash")).note)
        assertEquals("Cash", group.removeBlocking(cash).note)

        group.renameBlocking("Home")

        val lei = CurrencyCode.of("RON")
        group.changeCurrencyBlocking(lei, mapOf(flat.euro to ExchangeRate.parse("5")))
        group.setNoteBlocking(null)
        group.setLanguageBlocking(null)
        assertEquals("Home", group.nameBlocking())
        assertEquals(lei, group.currencyBlocking())
        assertEquals(Money(15_000, lei), group.summaryBlocking().totalSpent)
        assertNull(group.noteBlocking())
        assertNull(group.languageBlocking())

        group.setLanguageBlocking(Language.parse("ro"))
        assertEquals(Language.parse("ro"), group.languageBlocking())
    }

    /**
     * A suspending change that took effect another way than its blocking twin would change the group differently from a
     * coroutine, and a member it removed that still read as archived or active would show an app a member the group no
     * longer holds.
     */
    @Test
    fun everySuspendingChangeTakesEffectAsItsBlockingTwinDoes() =
        runTest {
            val flat = Flat()
            val group = flat.group
            val carol = group.add(Member("Carol"))
            val stored = present(group.member(carol))

            assertEquals(stored, group.replace(stored.copy(lastName = "Popa")))

            group.archive(carol)
            assertEquals(true, group.isArchived(carol))

            group.unarchive(carol)
            assertEquals(false, group.isArchived(carol))
            assertEquals("Popa", group.remove(carol).lastName)
            assertNull(group.isArchived(carol))

            val travel = group.add(Category("Travel"))
            assertEquals("Travel", group.replace(present(group.category(travel)).copy(name = "Trips")).name)
            assertEquals("Trips", group.remove(travel).name)

            val lunch = group.add(flat.expense("Lunch", flat.bob, listOf(flat.ana)))
            assertEquals("Lunch", group.replace(present(group.expense(lunch)).copy(name = "Brunch")).name)
            assertEquals("Brunch", group.remove(lunch).name)

            val cash = group.add(Transfer(flat.ana, flat.bob, Cost.Local(flat.euros(100)), flat.day))
            assertNull(group.replace(present(group.transfer(cash)).copy(note = "Cash")).note)
            assertEquals("Cash", group.remove(cash).note)

            group.rename("Home")

            val lei = CurrencyCode.of("RON")
            group.changeCurrency(lei, mapOf(flat.euro to ExchangeRate.parse("5")))
            group.setNote("Shared flat")
            group.setLanguage(Language.parse("ro"))
            assertEquals("Home", group.name())
            assertEquals(lei, group.currency())
            assertEquals("Shared flat", group.note())
            assertEquals("ro", group.language().toString())

            group.setLanguage(null)
            assertNull(group.language())
        }

    /**
     * A note given as `null` or as blank text, to a new group or to either form of the setter, that the group kept, or
     * text it kept with the whitespace around it, would show an app a note nobody gave the group.
     */
    @Test
    fun aNoteIsTrimmedAndNullOrBlankTextClearsIt() =
        runTest {
            val flat = Flat()
            val group = flat.group

            group.setNoteBlocking(" Shared flat\n")
            assertEquals("Shared flat", group.noteBlocking())

            group.setNoteBlocking(null)
            assertNull(group.noteBlocking())

            group.setNoteBlocking("Bills")
            group.setNoteBlocking(" ")
            assertNull(group.noteBlocking())

            group.setNote(" Bills\t")
            assertEquals("Bills", group.note())

            group.setNote(null)
            assertNull(group.note())

            group.setNote("Rent")
            group.setNote("\n")
            assertNull(group.note())
            assertNull(ExpenseGroup("Trip", flat.euro, " ").note())
            assertEquals("Rent", ExpenseGroup("Trip", flat.euro, " Rent ").note())
        }

    /**
     * A new group that dropped what it starts with, its identifier included, started from an identifier the rules refuse, or
     * a saved one that loaded from text that is not the saved form, would start an app from another group.
     */
    @Test
    fun aGroupStartsWithWhatItIsGivenAndLoadsOnlyItsSavedForm() =
        runTest {
            val euro = CurrencyCode.of("EUR")
            val plain = ExpenseGroup("Trip", euro)

            assertNull(plain.note())
            assertNull(plain.language())

            val named = ExpenseGroup(ExpenseGroupId.parse("flat-12"), "Flat", euro, "Rent", Language.parse("ro"))
            assertEquals(ExpenseGroupId("flat-12"), named.id())
            assertEquals("Rent", named.note())
            assertEquals(ExpenseGroupId("flat-12"), ExpenseGroup.load(named.save()).id())
            assertNotEquals(named.id(), plain.id())

            val refused = assertThrows<EranosException.Id> { ExpenseGroup(ExpenseGroupId("flat\n12"), "Flat", euro) }
            assertEquals(IdFailure.ControlCharacter, refused.failure)

            val blank = assertThrows<EranosException.ExpenseGroup> { ExpenseGroup(" ", euro) }
            assertEquals(ExpenseGroupFailure.EmptyName, blank.failure)
            assertEquals("the group name must not be empty", blank.message)

            val json = assertThrows<EranosException.InvalidJson> { ExpenseGroup.loadBlocking("{") }
            assertEquals(1L, json.line)
            assertEquals(1L, json.column)
            assertEquals("the saved group ends early, at line 1, column 1", json.message)
            assertThrows<EranosException.InvalidJson> { ExpenseGroup.load("{") }
        }

    /**
     * A read handle that answered another way than the group, kept reading after it was closed, or kept the lock would show
     * a report of a group that has changed since.
     */
    @Test
    fun aReadHandleReadsAsTheGroupDoesUntilItIsClosed() {
        val flat = Flat()
        val group = flat.group

        group.archiveBlocking(flat.bob)

        val reader = group.readBlocking()
        assertEquals(group.idBlocking(), reader.id())
        assertEquals("Flat", reader.name())
        assertEquals(flat.euro, reader.currency())
        assertEquals("Rent", reader.note())
        assertEquals("pt-PT", reader.language().toString())
        assertEquals(group.saveBlocking(), reader.save())
        assertEquals(group.membersBlocking(), reader.members())
        assertEquals(group.memberBlocking(flat.ana), reader.member(flat.ana))
        assertEquals(false, reader.isArchived(flat.ana))
        assertEquals(true, reader.isArchived(flat.bob))
        assertEquals(group.categoriesBlocking(), reader.categories())
        assertEquals(group.categoryBlocking(flat.food), reader.category(flat.food))
        assertEquals(group.expensesBlocking(), reader.expenses())
        assertEquals(group.expenseBlocking(flat.dinner), reader.expense(flat.dinner))
        assertEquals(group.expenseSharesBlocking(flat.dinner), reader.expenseShares(flat.dinner))
        assertEquals(group.transfersBlocking(), reader.transfers())
        assertEquals(group.transferBlocking(flat.repayment), reader.transfer(flat.repayment))
        assertEquals(flat.euros(1_000), reader.transferAmount(flat.repayment))
        assertEquals(group.summaryBlocking(), reader.summary())
        assertEquals(group.settlementBlocking(SettlementStrategy.Greedy), reader.settlement(SettlementStrategy.Greedy))

        reader.close()
        reader.close()

        val released = assertThrows<IllegalStateException> { reader.name() }
        assertEquals("the handle was released", released.message)

        group.renameBlocking("Home")
        assertEquals("Home", group.withReadBlocking { it.name() })
    }

    /**
     * A suspending read handle that answered another way than the blocking one, or held the lock after its block returned,
     * would stop every later change.
     */
    @Test
    fun aSuspendingReadHandleReleasesTheLockWhenItsBlockReturns() =
        runTest {
            val flat = Flat()
            val group = flat.group

            group.read().use { assertEquals("Flat", it.name()) }
            assertEquals("Flat", group.withRead { it.name() })

            group.rename("Home")
            assertEquals("Home", group.name())
        }

    /**
     * A write handle that answered another way than the group, or let another call in, would show an app a report of two
     * states of one group.
     */
    @Test
    fun aWriteHandleReadsAsTheGroupDoesUntilItIsClosed() {
        val flat = Flat()
        val group = flat.group

        group.archiveBlocking(flat.bob)

        val id = group.idBlocking()
        val language = group.languageBlocking()
        val saved = group.saveBlocking()
        val members = group.membersBlocking()
        val categories = group.categoriesBlocking()
        val expenses = group.expensesBlocking()
        val shares = group.expenseSharesBlocking(flat.dinner)
        val transfers = group.transfersBlocking()
        val summary = group.summaryBlocking()
        val settlement = group.settlementBlocking(SettlementStrategy.Greedy)
        val writer = group.writeBlocking()

        assertEquals(id, writer.id())
        assertEquals("Flat", writer.name())
        assertEquals(flat.euro, writer.currency())
        assertEquals("Rent", writer.note())
        assertEquals(language, writer.language())
        assertEquals(saved, writer.save())
        assertEquals(members, writer.members())
        assertEquals(members.first(), writer.member(flat.ana))
        assertEquals(false, writer.isArchived(flat.ana))
        assertEquals(true, writer.isArchived(flat.bob))
        assertEquals(categories, writer.categories())
        assertEquals(categories.last(), writer.category(flat.food))
        assertEquals(expenses, writer.expenses())
        assertEquals(expenses.first(), writer.expense(flat.dinner))
        assertEquals(shares, writer.expenseShares(flat.dinner))
        assertEquals(transfers, writer.transfers())
        assertEquals(transfers.first(), writer.transfer(flat.repayment))
        assertEquals(flat.euros(1_000), writer.transferAmount(flat.repayment))
        assertEquals(summary, writer.summary())
        assertEquals(settlement, writer.settlement(SettlementStrategy.Greedy))

        writer.close()
        writer.close()

        val released = assertThrows<IllegalStateException> { writer.name() }
        assertEquals("the handle was released", released.message)
    }

    /**
     * A write handle whose change did not take effect, or that kept running after it was closed, would change a group whose
     * lock the app no longer holds.
     */
    @Test
    fun aWriteHandleChangesTheGroupUntilItIsClosed() {
        val flat = Flat()
        val group = flat.group
        val writer = group.writeBlocking()

        writer.rename("Home")
        writer.setNote(null)
        writer.setLanguage(null)
        assertEquals("Home", writer.name())
        assertNull(writer.note())
        assertNull(writer.language())

        writer.setLanguage(Language.parse("ro"))
        assertEquals(Language.parse("ro"), writer.language())

        val food = checkNotNull(writer.category(flat.food))
        assertEquals(food, writer.replace(food))

        val dinner = checkNotNull(writer.expense(flat.dinner))
        assertEquals(dinner, writer.replace(dinner))
        assertEquals(dinner, writer.remove(flat.dinner))
        assertEquals(flat.dinner, writer.add(dinner))

        val repayment = checkNotNull(writer.transfer(flat.repayment))
        assertEquals(repayment, writer.replace(repayment))
        assertEquals(repayment, writer.remove(flat.repayment))
        assertEquals(flat.repayment, writer.add(repayment))

        val carol = writer.add(Member("Carol"))
        val popa = checkNotNull(writer.member(carol))

        assertEquals(popa, writer.replace(popa))

        writer.archive(carol)
        assertEquals(true, writer.isArchived(carol))

        writer.unarchive(carol)
        assertEquals(popa, writer.remove(carol))
        assertEquals(food, writer.remove(flat.food))
        assertEquals(flat.food, writer.add(food))

        val lei = CurrencyCode.of("RON")
        writer.changeCurrency(lei, mapOf(flat.euro to ExchangeRate.parse("5")))
        assertEquals(lei, writer.currency())

        writer.close()
        assertThrows<IllegalStateException> { writer.rename("Flat") }
        assertEquals("Home", group.nameBlocking())

        group.withWriteBlocking { it.rename("Flat") }
        assertEquals("Flat", group.nameBlocking())
    }

    /**
     * A suspending write handle that answered another way than the blocking one, or held the lock after its block returned,
     * would stop every later call.
     */
    @Test
    fun aSuspendingWriteHandleReleasesTheLockWhenItsBlockReturns() =
        runTest {
            val flat = Flat()
            val group = flat.group

            group.write().use { it.rename("Home") }
            assertEquals("Home", group.withWrite { it.name() })

            group.rename("Flat")
            assertEquals("Flat", group.name())
        }

    /**
     * A cancelled coroutine whose call still ran would change the group after the app gave the change up; one whose call was
     * never cancelled would keep waiting for a lock it no longer needs, and a waiting call that never resumed would hang.
     */
    @Test
    fun cancellingACoroutineCancelsItsCallAndLeavesTheGroupAsItWas() =
        runTest {
            val flat = Flat()
            val group = flat.group
            val reader = group.readBlocking()
            val adding = launch { group.add(Member("Carol")) }

            yield()
            assertTrue(adding.isActive)

            adding.cancelAndJoin()
            reader.close()
            assertEquals(2, group.members().size)

            val waiting = group.readBlocking()
            val renaming = async { group.rename("Home") }

            yield()
            assertTrue(renaming.isActive)

            waiting.close()
            renaming.await()
            assertEquals("Home", group.name())
        }

    /**
     * A lock taken for a call whose coroutine was cancelled would keep every later call of the group waiting for good, whether
     * the call was cancelled before it started or while the library granted the lock.
     */
    @Test
    fun aHandleGrantedToACancelledCallIsReleased() =
        runTest {
            val group = Flat().group

            for (take in listOf<suspend () -> AutoCloseable>(group::write, group::read)) {
                launch(start = CoroutineStart.UNDISPATCHED) {
                    coroutineContext.job.cancel()
                    val _ = take()
                }.join()

                repeat(ROUNDS) {
                    val writer = inTime { group.write() }
                    val taking = launch(start = CoroutineStart.UNDISPATCHED) { val _ = take() }

                    writer.close()
                    taking.cancelAndJoin()
                }
            }

            inTime { group.rename("Home") }
            assertEquals("Home", group.nameBlocking())
        }

    /**
     * `withTimeout` drops what its block returns once the time is up, so a handle granted at that moment would hold the lock
     * until it is collected, and every later call of the group would wait for good.
     */
    @Test
    fun aTimeoutLeavesNoLockBehind() =
        runTest {
            val group = Flat().group

            repeat(ROUNDS) {
                val writer = inTime { group.write() }
                val taking =
                    launch(Dispatchers.Default) {
                        withTimeoutOrNull(1.milliseconds) { group.write() }?.close()
                    }

                withContext(Dispatchers.Default) { delay(1.milliseconds) }
                writer.close()
                taking.join()
            }

            inTime { group.rename("Home") }
            assertEquals("Home", group.nameBlocking())
        }

    /**
     * A change reported as cancelled although the group holds it would be made twice by an app that tries again, and one
     * reported as made although the group lacks it would be lost.
     */
    @Test
    fun aCancelledCallReturnsWhatItChanged() =
        runTest {
            val group = Flat().group
            val early = Member("Bob")
            var changed: MemberId? = null

            launch(start = CoroutineStart.UNDISPATCHED) {
                coroutineContext.job.cancel()
                changed = group.add(early)
            }.join()
            assertEquals(changed, group.memberBlocking(early.id)?.id)

            repeat(ROUNDS) {
                val member = Member("Carol")
                var added: MemberId? = null
                val reader = group.readBlocking()
                val adding = launch(start = CoroutineStart.UNDISPATCHED) { added = group.add(member) }

                reader.close()
                adding.cancelAndJoin()
                assertEquals(added, group.memberBlocking(member.id)?.id)
            }
        }

    /**
     * A coroutine that resumes on the thread that releases the lock, as one on Android's main thread does, would wait for a
     * lock that thread holds while it wakes the call, and hang the app.
     */
    @Test
    fun aCallThatResumesOnTheReleasingThreadDoesNotHangIt() {
        val group = Flat().group

        assertTimeoutPreemptively(LIMIT.toJavaDuration()) {
            val writer = group.writeBlocking()
            // Started outside a coroutine, so that the release below, too, resumes it on this thread at once.
            val renaming = CoroutineScope(Dispatchers.Unconfined).async { group.rename("Home") }

            writer.close()
            runBlocking { renaming.await() }
        }

        assertEquals("Home", group.nameBlocking())
    }

    /**
     * A closed group that still answered would read memory the library freed; one that could not be closed would hold it
     * until collected.
     */
    @Test
    fun aClosedGroupAnswersNoMore() {
        val group = ExpenseGroup("Trip", CurrencyCode.of("EUR"))
        group.close()
        group.close()
        assertThrows<IllegalStateException> { group.nameBlocking() }
    }

    /** Runs [call] against the clock, not the test's virtual time, so that a call that waits for good fails the test. */
    private suspend fun <Answer> inTime(call: suspend () -> Answer): Answer = withContext(Dispatchers.Default) { withTimeout(LIMIT) { call() } }

    private companion object {
        /** How long a call that waits for good is given, far above what any call takes. */
        val LIMIT = 10.seconds

        /** How often a cancellation races with the library's answer, so that each of the two comes first in some round. */
        const val ROUNDS = 200
    }
}
