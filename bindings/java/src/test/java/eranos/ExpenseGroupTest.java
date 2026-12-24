// The group, in both forms of every call, and its read handle. A call that answered another way
// than the group holds, a change that did not take effect, or an asynchronous form that differed
// from its blocking twin would show an app one group from a future and another from a thread.

package eranos;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertInstanceOf;
import static org.junit.jupiter.api.Assertions.assertNotEquals;
import static org.junit.jupiter.api.Assertions.assertThrows;

import org.junit.jupiter.api.Test;

import java.util.List;
import java.util.Map;
import java.util.Optional;
import java.util.concurrent.CancellationException;
import java.util.concurrent.CompletableFuture;
import java.util.concurrent.CompletionException;
import java.util.concurrent.ExecutionException;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.TimeoutException;

/** Every call of the group, blocking and asynchronous, and every read of its read handle. */
final class ExpenseGroupTest {
    /** How long a call that waits for good is given, far above what any call takes. */
    private static final long LIMIT_SECONDS = 10;

    /**
     * How often a cancellation races with the library's answer, so that each of the two comes first
     * in some round.
     */
    private static final int ROUNDS = 200;

    /**
     * A read that answered another way than the group holds would show an app entries, totals, or
     * plans the group does not have.
     */
    @Test
    void everyBlockingReadAnswersWhatTheGroupHolds() throws EranosException {
        final Flat flat = new Flat();
        final ExpenseGroup group = flat.group;

        assertFalse(group.id().value().isEmpty());

        final List<Category> categories = group.categories();
        assertEquals(
                List.of("Uncategorised", "Food"), categories.stream().map(Category::name).toList());
        assertEquals(CategoryId.UNCATEGORISED, categories.get(0).id());
        assertEquals(Optional.of(categories.get(1)), group.category(flat.food));
        assertEquals(flat.euro, group.currency());

        final List<Expense> expenses = group.expenses();
        assertEquals(List.of("Dinner"), expenses.stream().map(Expense::name).toList());
        assertEquals(Optional.of(expenses.get(0)), group.expense(flat.dinner));
        assertEquals(flat.euros(3_000), group.expenseShares(flat.dinner).orElseThrow().total());
        assertEquals(flat.euros(3_000), group.summary().totalSpent());

        final List<Member> members = group.members();
        assertEquals(List.of("Ana", "Bob"), members.stream().map(Member::firstName).toList());
        assertEquals(Optional.of(members.get(0)), group.member(flat.ana));
        assertEquals(Optional.of(false), group.isArchived(flat.ana));
        assertEquals("Flat", group.name());
        assertEquals(Optional.of("Rent"), group.note());
        assertEquals(Optional.of(Language.parse("pt-PT")), group.language());
        assertEquals(
                List.of(flat.euros(500)),
                group.settlement(SettlementStrategy.Greedy).payments().stream()
                        .map(Payment::amount)
                        .toList());

        final List<Transfer> transfers = group.transfers();
        assertEquals(1, transfers.size());
        assertEquals(Optional.of(transfers.get(0)), group.transfer(flat.repayment));
        assertEquals(Optional.of(flat.euros(1_000)), group.transferAmount(flat.repayment));

        final String json = group.save();
        assertEquals(json, ExpenseGroup.load(json).save());

        final EranosException.Id invalid =
                assertThrows(EranosException.Id.class, () -> group.member(new MemberId(" nobody")));
        assertEquals(new IdFailure.SurroundingWhitespace(), invalid.failure());
        assertEquals("an identifier cannot start or end with whitespace", invalid.getMessage());
    }

    /**
     * An asynchronous read that answered another way than its blocking twin would show an app one
     * group from a future and another from a thread.
     */
    @Test
    void everyAsyncReadAnswersAsItsBlockingTwin() throws EranosException {
        final Flat flat = new Flat();
        final ExpenseGroup group = flat.group;

        assertEquals(group.id(), group.idAsync().join());
        assertEquals(group.categories(), group.categoriesAsync().join());
        assertEquals(group.category(flat.food), group.categoryAsync(flat.food).join());
        assertEquals(group.currency(), group.currencyAsync().join());
        assertEquals(group.expenses(), group.expensesAsync().join());
        assertEquals(group.expense(flat.dinner), group.expenseAsync(flat.dinner).join());
        assertEquals(
                group.expenseShares(flat.dinner), group.expenseSharesAsync(flat.dinner).join());
        assertEquals(group.summary(), group.summaryAsync().join());
        assertEquals(group.members(), group.membersAsync().join());
        assertEquals(group.member(flat.bob), group.memberAsync(flat.bob).join());
        assertEquals(group.isArchived(flat.bob), group.isArchivedAsync(flat.bob).join());
        assertEquals(group.name(), group.nameAsync().join());
        assertEquals(group.note(), group.noteAsync().join());
        assertEquals(group.language(), group.languageAsync().join());

        for (final SettlementStrategy strategy : SettlementStrategy.values()) {
            assertEquals(group.settlement(strategy), group.settlementAsync(strategy).join());
        }

        assertEquals(group.transfers(), group.transfersAsync().join());
        assertEquals(group.transfer(flat.repayment), group.transferAsync(flat.repayment).join());
        assertEquals(
                group.transferAmount(flat.repayment),
                group.transferAmountAsync(flat.repayment).join());

        final String json = group.saveAsync().join();
        assertEquals(group.save(), json);
        assertEquals(json, ExpenseGroup.loadAsync(json).join().save());
    }

    /**
     * A lookup of an identifier the group does not hold that found an entry, or read a member it
     * does not hold as archived or active, would show an app an entry of another group.
     */
    @Test
    void aLookupOfAnIdentifierTheGroupDoesNotHoldFindsNothing() throws EranosException {
        final Flat flat = new Flat();
        final Flat stranger = new Flat();
        final ExpenseGroup group = flat.group;
        final List<Optional<?>> lookups =
                List.of(
                        group.member(stranger.ana),
                        group.isArchived(stranger.ana),
                        group.category(stranger.food),
                        group.expense(stranger.dinner),
                        group.expenseShares(stranger.dinner),
                        group.transfer(stranger.repayment),
                        group.transferAmount(stranger.repayment),
                        group.memberAsync(stranger.ana).join(),
                        group.isArchivedAsync(stranger.ana).join(),
                        group.categoryAsync(stranger.food).join(),
                        group.expenseAsync(stranger.dinner).join(),
                        group.expenseSharesAsync(stranger.dinner).join(),
                        group.transferAsync(stranger.repayment).join(),
                        group.transferAmountAsync(stranger.repayment).join());

        for (final Optional<?> lookup : lookups) {
            assertEquals(Optional.empty(), lookup);
        }

        try (ExpenseGroupReader reader = group.read()) {
            for (final Optional<?> lookup :
                    List.of(
                            reader.member(stranger.ana),
                            reader.isArchived(stranger.ana),
                            reader.category(stranger.food),
                            reader.expense(stranger.dinner),
                            reader.expenseShares(stranger.dinner),
                            reader.transfer(stranger.repayment),
                            reader.transferAmount(stranger.repayment))) {
                assertEquals(Optional.empty(), lookup);
            }
        }

        try (ExpenseGroupReader reader = ExpenseGroup.builder("Trip", flat.euro).build().read()) {
            assertEquals(Optional.empty(), reader.language());
        }
    }

    /**
     * A blocking change that did not take effect, or took another, would leave the group other than
     * the app changed it, and a member it removed would still read as archived or active.
     */
    @Test
    void everyBlockingChangeTakesEffect() throws EranosException {
        final Flat flat = new Flat();
        final ExpenseGroup group = flat.group;
        final MemberId carol = group.addMember(Member.builder("Carol").build());
        final Member renamed =
                group.member(carol).orElseThrow().toBuilder().lastName("Popa").build();

        assertEquals("Carol", group.replaceMember(renamed).firstName());
        assertEquals(Optional.of("Popa"), group.member(carol).orElseThrow().lastName());

        group.archiveMember(carol);
        assertEquals(Optional.of(true), group.isArchived(carol));

        group.unarchiveMember(carol);
        assertEquals(Optional.of(false), group.isArchived(carol));
        assertEquals(renamed, group.removeMember(carol));
        assertEquals(Optional.empty(), group.isArchived(carol));

        final EranosException.ExpenseGroup inUse =
                assertThrows(
                        EranosException.ExpenseGroup.class, () -> group.removeMember(flat.ana));
        assertEquals(
                new ExpenseGroupFailure.MemberInUse(
                        flat.ana, List.of(flat.dinner), List.of(flat.repayment)),
                inUse.failure());

        final CategoryId travel = group.addCategory(new Category("Travel"));
        assertEquals(
                "Travel",
                group.replaceCategory(group.category(travel).orElseThrow().renamed("Trips"))
                        .name());
        assertEquals("Trips", group.removeCategory(travel).name());

        final ExpenseId lunch =
                group.addExpense(flat.expense("Lunch", flat.bob, List.of(flat.ana, flat.bob)));
        assertEquals(
                "Lunch",
                group.replaceExpense(
                                group.expense(lunch).orElseThrow().toBuilder()
                                        .name("Brunch")
                                        .build())
                        .name());
        assertEquals("Brunch", group.removeExpense(lunch).name());

        final TransferId cash =
                group.addTransfer(
                        Transfer.builder(
                                        flat.ana,
                                        flat.bob,
                                        new Cost.Local(flat.euros(100)),
                                        flat.day)
                                .build());
        assertEquals(
                Optional.empty(),
                group.replaceTransfer(
                                group.transfer(cash).orElseThrow().toBuilder().note("Cash").build())
                        .note());
        assertEquals(Optional.of("Cash"), group.removeTransfer(cash).note());

        group.setName("Home");
        group.clearNote();
        group.clearLanguage();
        assertEquals("Home", group.name());
        assertEquals(Optional.empty(), group.note());
        assertEquals(Optional.empty(), group.language());

        group.setNote("Shared flat");
        group.setLanguage(Language.parse("ro"));
        assertEquals(Optional.of("Shared flat"), group.note());
        assertEquals(Optional.of(Language.parse("ro")), group.language());

        final CurrencyCode lei = CurrencyCode.of("RON");
        group.changeCurrency(lei, Map.of(flat.euro, ExchangeRate.parse("5")));
        assertEquals(lei, group.currency());
        assertEquals(new Money(15_000, lei), group.summary().totalSpent());
    }

    /**
     * An asynchronous change that took effect another way than its blocking twin would change the
     * group differently from a future, and a member it removed would still read as archived or
     * active.
     */
    @Test
    void everyAsyncChangeTakesEffectAsItsBlockingTwinDoes() throws EranosException {
        final Flat flat = new Flat();
        final ExpenseGroup group = flat.group;
        final MemberId carol = group.addMemberAsync(Member.builder("Carol").build()).join();
        final Member stored = group.member(carol).orElseThrow();

        assertEquals(
                stored,
                group.replaceMemberAsync(stored.toBuilder().lastName("Popa").build()).join());

        group.archiveMemberAsync(carol).join();
        assertEquals(Optional.of(true), group.isArchivedAsync(carol).join());

        group.unarchiveMemberAsync(carol).join();
        assertEquals(Optional.of(false), group.isArchivedAsync(carol).join());
        assertEquals(Optional.of("Popa"), group.removeMemberAsync(carol).join().lastName());
        assertEquals(Optional.empty(), group.isArchivedAsync(carol).join());

        final CategoryId travel = group.addCategoryAsync(new Category("Travel")).join();
        assertEquals(
                "Travel",
                group.replaceCategoryAsync(group.category(travel).orElseThrow().renamed("Trips"))
                        .join()
                        .name());
        assertEquals("Trips", group.removeCategoryAsync(travel).join().name());

        final ExpenseId lunch =
                group.addExpenseAsync(flat.expense("Lunch", flat.bob, List.of(flat.ana))).join();
        assertEquals(
                "Lunch",
                group.replaceExpenseAsync(
                                group.expense(lunch).orElseThrow().toBuilder()
                                        .name("Brunch")
                                        .build())
                        .join()
                        .name());
        assertEquals("Brunch", group.removeExpenseAsync(lunch).join().name());

        final TransferId cash =
                group.addTransferAsync(
                                Transfer.builder(
                                                flat.ana,
                                                flat.bob,
                                                new Cost.Local(flat.euros(100)),
                                                flat.day)
                                        .build())
                        .join();
        assertEquals(
                Optional.empty(),
                group.replaceTransferAsync(
                                group.transfer(cash).orElseThrow().toBuilder().note("Cash").build())
                        .join()
                        .note());
        assertEquals(Optional.of("Cash"), group.removeTransferAsync(cash).join().note());

        group.setNameAsync("Home").join();
        group.setNoteAsync("Shared flat").join();
        group.setLanguageAsync(Language.parse("ro")).join();
        assertEquals("Home", group.name());
        assertEquals(Optional.of("Shared flat"), group.note());

        group.clearNoteAsync().join();
        group.clearLanguageAsync().join();
        assertEquals(Optional.empty(), group.note());
        assertEquals(Optional.empty(), group.language());

        final CurrencyCode lei = CurrencyCode.of("RON");
        group.changeCurrencyAsync(lei, Map.of(flat.euro, ExchangeRate.parse("5"))).join();
        assertEquals(lei, group.currency());

        final CompletionException refused =
                assertThrows(
                        CompletionException.class, () -> group.removeMemberAsync(flat.ana).join());
        assertInstanceOf(EranosException.ExpenseGroup.class, refused.getCause());
    }

    /**
     * A note that kept stray whitespace or that blank text left set, in either form or on a new
     * group, would show an app a note nobody gave; a setter that took {@code null} would clear the
     * note where the app meant to set one.
     */
    @Test
    void aNoteIsTrimmedAndBlankTextClearsIt() throws EranosException {
        final ExpenseGroup group = new Flat().group;
        group.setNote(" Shared flat\n");
        assertEquals(Optional.of("Shared flat"), group.note());

        group.setNote(" ");
        assertEquals(Optional.empty(), group.note());

        group.setNoteAsync(" Bills\n").join();
        assertEquals(Optional.of("Bills"), group.note());

        group.setNoteAsync("\t").join();
        assertEquals(Optional.empty(), group.note());
        assertThrows(NullPointerException.class, () -> group.setNote(null));
        assertThrows(NullPointerException.class, () -> group.setNoteAsync(null).join());

        final ExpenseGroup blank =
                ExpenseGroup.builder("Trip", CurrencyCode.of("EUR")).note(" ").build();
        assertEquals(Optional.empty(), blank.note());
    }

    /**
     * A new group that dropped what it starts with, the identifier the app gave it included, two
     * new groups under one generated identifier, or a saved one that loaded from text that is not
     * the saved form, would start an app from another group.
     */
    @Test
    void aGroupStartsWithWhatItIsGivenAndLoadsOnlyItsSavedForm() throws EranosException {
        final CurrencyCode euro = CurrencyCode.of("EUR");
        final ExpenseGroup plain = ExpenseGroup.builder("Trip", euro).build();

        assertEquals(Optional.empty(), plain.note());
        assertEquals(Optional.empty(), plain.language());
        assertNotEquals(plain.id(), ExpenseGroup.builder("Trip", euro).build().id());

        final ExpenseGroupId lisbon = ExpenseGroupId.parse("lisbon-2026");
        assertEquals(lisbon, ExpenseGroup.builder(lisbon, "Trip", euro).build().id());

        final EranosException.Id refused =
                assertThrows(
                        EranosException.Id.class,
                        () ->
                                ExpenseGroup.builder("Trip", euro)
                                        .id(new ExpenseGroupId(" x"))
                                        .build());
        assertEquals(new IdFailure.SurroundingWhitespace(), refused.failure());

        final EranosException.ExpenseGroup blank =
                assertThrows(
                        EranosException.ExpenseGroup.class,
                        () -> ExpenseGroup.builder(" ", euro).build());
        assertEquals(new ExpenseGroupFailure.EmptyName(), blank.failure());
        assertEquals("the group name must not be empty", blank.getMessage());

        final EranosException.InvalidJson json =
                assertThrows(EranosException.InvalidJson.class, () -> ExpenseGroup.load("{"));
        assertEquals(1L, json.column());
        assertEquals(1L, json.line());
        assertEquals("the saved group ends early, at line 1, column 1", json.getMessage());

        final CompletionException loading =
                assertThrows(CompletionException.class, () -> ExpenseGroup.loadAsync("{").join());
        assertInstanceOf(EranosException.InvalidJson.class, loading.getCause());
    }

    /**
     * A layer that ordered identifiers itself, by UTF-16 code units as {@link String#compareTo}
     * does, would list text above U+FFFF before text just below it: another order than the
     * library's, and than the other languages'.
     */
    @Test
    void entriesComeInTheLibrarysIdentifierOrder() throws EranosException {
        final ExpenseGroup group = ExpenseGroup.builder("Trip", CurrencyCode.of("EUR")).build();
        // U+1F600 is four bytes of UTF-8 from 0xF0, and two UTF-16 units from 0xD83D; U+FF61 is
        // three bytes from 0xEF, and one unit.
        final MemberId above =
                group.addMember(Member.builder(new MemberId("\uD83D\uDE00"), "Ana").build());
        final MemberId below =
                group.addMember(Member.builder(new MemberId("\uFF61"), "Bob").build());

        assertEquals(List.of(below, above), group.members().stream().map(Member::id).toList());
    }

    /**
     * A read handle that answered another way than the group, kept reading after it was closed, or
     * kept the lock would show a report of a group that has changed since.
     */
    @Test
    void aReadHandleReadsAsTheGroupDoesUntilItIsClosed() throws EranosException {
        final Flat flat = new Flat();
        final ExpenseGroup group = flat.group;

        group.archiveMember(flat.bob);

        final ExpenseGroupReader reader = group.read();
        assertEquals(group.id(), reader.id());
        assertEquals(group.categories(), reader.categories());
        assertEquals(group.category(flat.food), reader.category(flat.food));
        assertEquals(flat.euro, reader.currency());
        assertEquals(group.expenses(), reader.expenses());
        assertEquals(group.expense(flat.dinner), reader.expense(flat.dinner));
        assertEquals(group.expenseShares(flat.dinner), reader.expenseShares(flat.dinner));
        assertEquals(group.summary(), reader.summary());
        assertEquals(group.members(), reader.members());
        assertEquals(group.member(flat.ana), reader.member(flat.ana));
        assertEquals(Optional.of(false), reader.isArchived(flat.ana));
        assertEquals(Optional.of(true), reader.isArchived(flat.bob));
        assertEquals("Flat", reader.name());
        assertEquals(Optional.of("Rent"), reader.note());
        assertEquals(group.language(), reader.language());
        assertEquals(
                group.settlement(SettlementStrategy.Greedy),
                reader.settlement(SettlementStrategy.Greedy));
        assertEquals(group.transfers(), reader.transfers());
        assertEquals(group.transfer(flat.repayment), reader.transfer(flat.repayment));
        assertEquals(Optional.of(flat.euros(1_000)), reader.transferAmount(flat.repayment));
        assertEquals(group.save(), reader.save());

        reader.close();
        reader.close();

        final IllegalStateException released =
                assertThrows(IllegalStateException.class, reader::name);
        assertEquals("the handle was released", released.getMessage());

        try (ExpenseGroupReader async = group.readAsync().join()) {
            assertEquals("Flat", async.name());
        }

        group.setName("Home");
        assertEquals("Home", group.name());
    }

    /**
     * A write handle that answered another way than the group, let another call in, or kept running
     * after it was closed would show an app a report and a change of two states of one group.
     */
    @Test
    void aWriteHandleReadsAndChangesTheGroupUntilItIsClosed() throws EranosException {
        final Flat flat = new Flat();
        final ExpenseGroup group = flat.group;

        group.archiveMember(flat.bob);

        final ExpenseGroupId id = group.id();
        final List<Category> categories = group.categories();
        final List<Expense> expenses = group.expenses();
        final Optional<ExpenseShares> shares = group.expenseShares(flat.dinner);
        final Summary summary = group.summary();
        final List<Member> members = group.members();
        final Optional<Language> language = group.language();
        final SettlementPlan settlement = group.settlement(SettlementStrategy.Greedy);
        final List<Transfer> transfers = group.transfers();
        final String saved = group.save();
        final ExpenseGroupWriter writer = group.write();

        assertEquals(id, writer.id());
        assertEquals(categories, writer.categories());
        assertEquals(Optional.of(categories.getLast()), writer.category(flat.food));
        assertEquals(flat.euro, writer.currency());
        assertEquals(expenses, writer.expenses());
        assertEquals(Optional.of(expenses.getFirst()), writer.expense(flat.dinner));
        assertEquals(shares, writer.expenseShares(flat.dinner));
        assertEquals(summary, writer.summary());
        assertEquals(members, writer.members());
        assertEquals(Optional.of(members.getFirst()), writer.member(flat.ana));
        assertEquals(Optional.of(false), writer.isArchived(flat.ana));
        assertEquals(Optional.of(true), writer.isArchived(flat.bob));
        assertEquals("Flat", writer.name());
        assertEquals(Optional.of("Rent"), writer.note());
        assertEquals(language, writer.language());
        assertEquals(settlement, writer.settlement(SettlementStrategy.Greedy));
        assertEquals(transfers, writer.transfers());
        assertEquals(Optional.of(transfers.getFirst()), writer.transfer(flat.repayment));
        assertEquals(Optional.of(flat.euros(1_000)), writer.transferAmount(flat.repayment));
        assertEquals(saved, writer.save());

        writer.unarchiveMember(flat.bob);
        writer.setName("Home");
        writer.setNote("Lease");
        writer.clearNote();
        writer.setLanguage(language.orElseThrow());
        writer.clearLanguage();
        assertEquals("Home", writer.name());
        assertEquals(Optional.empty(), writer.note());
        assertEquals(Optional.empty(), writer.language());

        final Category food = categories.getLast();
        assertEquals(food, writer.replaceCategory(food));

        final Expense dinner = expenses.getFirst();
        assertEquals(dinner, writer.replaceExpense(dinner));
        assertEquals(dinner, writer.removeExpense(flat.dinner));
        assertEquals(flat.dinner, writer.addExpense(dinner));

        final Transfer repayment = transfers.getFirst();
        assertEquals(repayment, writer.replaceTransfer(repayment));
        assertEquals(repayment, writer.removeTransfer(flat.repayment));
        assertEquals(flat.repayment, writer.addTransfer(repayment));

        final MemberId carol = writer.addMember(Member.builder("Carol").build());
        final Member popa = writer.member(carol).orElseThrow();

        assertEquals(popa, writer.replaceMember(popa));

        writer.archiveMember(carol);
        assertEquals(Optional.of(true), writer.isArchived(carol));

        writer.unarchiveMember(carol);
        assertEquals(popa, writer.removeMember(carol));
        assertEquals(food, writer.removeCategory(flat.food));
        assertEquals(flat.food, writer.addCategory(food));

        final CurrencyCode lei = CurrencyCode.of("RON");
        writer.changeCurrency(lei, Map.of(flat.euro, ExchangeRate.parse("5")));
        assertEquals(lei, writer.currency());

        writer.close();
        writer.close();

        final IllegalStateException released =
                assertThrows(IllegalStateException.class, writer::name);
        assertEquals("the handle was released", released.getMessage());
        assertThrows(IllegalStateException.class, () -> writer.setName("Flat"));
        assertEquals("Home", group.name());

        try (ExpenseGroupWriter async = group.writeAsync().join()) {
            async.setName("Flat");
        }

        assertEquals("Flat", group.name());
    }

    /**
     * A cancelled future whose call still ran would change the group after the app gave the change
     * up; one whose call was never cancelled would keep waiting for a lock it no longer needs, and
     * a waiting call that never resumed would hang.
     */
    @Test
    void cancellingAFutureCancelsItsCallAndLeavesTheGroupAsItWas() throws EranosException {
        final Flat flat = new Flat();
        final ExpenseGroup group = flat.group;
        final ExpenseGroupReader reader = group.read();
        final CompletableFuture<MemberId> adding =
                group.addMemberAsync(Member.builder("Carol").build());

        adding.cancel(true);
        assertThrows(CancellationException.class, adding::join);

        final CompletableFuture<Void> renaming = group.setNameAsync("Home");
        reader.close();
        renaming.join();
        assertEquals("Home", group.name());
        assertEquals(2, group.members().size());
    }

    /**
     * A lock granted to a future that was cancelled, or that timed out, would keep every later call
     * of the group waiting until the handle is collected.
     */
    @Test
    void aHandleGrantedToAFinishedFutureIsReleased() throws Exception {
        final ExpenseGroup group = new Flat().group;
        final ExpenseGroupReader reader = group.read();
        final CompletableFuture<ExpenseGroupWriter> late =
                group.writeAsync().orTimeout(1, TimeUnit.MILLISECONDS);

        assertInstanceOf(
                TimeoutException.class,
                assertThrows(ExecutionException.class, late::get).getCause());

        reader.close();

        for (int round = 0; ROUNDS > round; round++) {
            final CompletableFuture<ExpenseGroupWriter> writing = group.writeAsync();
            final CompletableFuture<ExpenseGroupReader> reading = group.readAsync();

            assertEquals(writing.cancel(true), writing.isCancelled());
            assertEquals(reading.cancel(true), reading.isCancelled());

            closeGranted(writing);
            closeGranted(reading);
        }

        group.setNameAsync("Home").get(LIMIT_SECONDS, TimeUnit.SECONDS);
        assertEquals("Home", group.name());
    }

    /**
     * A change reported as cancelled although the group holds it would be made twice by an app that
     * tries again, and one reported as made although the group lacks it would be lost.
     */
    @Test
    void aCancelledFutureReturnsWhatItsCallChanged() throws EranosException {
        final ExpenseGroup group = new Flat().group;

        for (int round = 0; ROUNDS > round; round++) {
            final Member member = Member.builder("Carol").build();
            final ExpenseGroupReader reader = group.read();
            final CompletableFuture<MemberId> adding = group.addMemberAsync(member);

            reader.close();
            adding.cancel(true);

            final Optional<MemberId> added =
                    adding.handle((id, _) -> Optional.ofNullable(id)).join();
            assertEquals(added, group.member(member.id()).map(Member::id));
        }
    }

    /** Closes the handle of {@code future} when its call was granted the lock before the cancel. */
    private static void closeGranted(final CompletableFuture<? extends AutoCloseable> future)
            throws Exception {
        if (!future.isCancelled()) {
            future.get(LIMIT_SECONDS, TimeUnit.SECONDS).close();
        }
    }

    /**
     * A closed group that still answered would read memory the library freed; one that could not be
     * closed would hold it until collected.
     */
    @Test
    void aClosedGroupAnswersNoMore() throws EranosException {
        final ExpenseGroup group = ExpenseGroup.builder("Trip", CurrencyCode.of("EUR")).build();
        group.close();
        group.close();
        assertThrows(IllegalStateException.class, group::name);
    }
}
