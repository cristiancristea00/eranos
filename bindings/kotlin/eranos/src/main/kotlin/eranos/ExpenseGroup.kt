package eranos

import eranos.internal.CurrencyRate
import eranos.internal.NewExpenseGroup
import eranos.internal.loadExpenseGroupAsync
import kotlin.coroutines.cancellation.CancellationException

/**
 * A group of people who share expenses, safe to share between coroutines and threads.
 *
 * Every call comes in two forms. The suspending one waits for the group's lock without blocking its thread, and cancelling
 * its coroutine cancels the call; its twin, whose name ends in `Blocking`, waits by blocking the thread, for code outside a
 * coroutine:
 *
 * ```kotlin
 * val group = ExpenseGroup("Flat", CurrencyCode.of("EUR"))
 * val ana = group.addBlocking(Member("Ana")) // outside a coroutine
 * val bob = group.add(Member("Bob")) // in a coroutine
 * ```
 *
 * A call that throws [CancellationException] left the group as it was. One the library completed first returns its result,
 * which a caller such as `withTimeout` may still drop.
 *
 * Reads share the lock and run together; a change takes it alone, after the reads in progress. [close] frees the group;
 * every call after it throws [IllegalStateException].
 */
@Suppress("TooManyFunctions") // One function per call of the library, twice over: the class is its surface.
public class ExpenseGroup private constructor(
    /** The generated group this one forwards to. */
    private val handle: eranos.internal.ExpenseGroup,
) : AutoCloseable {
    /**
     * A new group with no members and no entries, called [name], whose totals are in [currency], under the identifier [id]
     * that the app gives it: its own, or one [ExpenseGroupId.generate] makes. The constructor without [id] generates one.
     *
     * @throws EranosException.ExpenseGroup with [ExpenseGroupFailure.EmptyName] for a blank name.
     * @throws EranosException.Id for an identifier that is not one.
     */
    @Throws(EranosException::class)
    public constructor(
        id: ExpenseGroupId,
        name: String,
        currency: CurrencyCode,
        note: String? = null,
        language: Language? = null,
    ) : this(
        converting {
            eranos.internal.ExpenseGroup(
                NewExpenseGroup(
                    id = id.value,
                    name = name,
                    currency = currency.code,
                    note = note,
                    language = language?.toString(),
                ),
            )
        },
    )

    /**
     * A new group with no members and no entries, called [name], whose totals are in [currency], under an identifier
     * [ExpenseGroupId.generate] makes; the constructor with an identifier takes the app's.
     *
     * @throws EranosException.ExpenseGroup with [ExpenseGroupFailure.EmptyName] for a blank name.
     */
    @Throws(EranosException::class)
    public constructor(
        name: String,
        currency: CurrencyCode,
        note: String? = null,
        language: Language? = null,
    ) : this(ExpenseGroupId.generate(), name, currency, note, language)

    /** Frees the group; every call after it throws [IllegalStateException], and closing a closed group does nothing. */
    override fun close() {
        handle.close()
    }

    /**
     * A read handle, which holds the shared lock until it is closed.
     *
     * Waits for the lock without blocking its thread; cancelling the coroutine cancels the wait. [readBlocking] blocks
     * instead.
     */
    public suspend fun read(): ExpenseGroupReader = converting { ExpenseGroupReader(granted({ it.release() }, handle::readAsync)) }

    /**
     * A read handle, which holds the shared lock until it is closed.
     *
     * Waits for the lock by blocking its thread; in a coroutine, [read] waits without blocking it.
     */
    public fun readBlocking(): ExpenseGroupReader = converting { ExpenseGroupReader(handle.read()) }

    /**
     * Runs [block] with a read handle, and closes the handle when [block] returns or throws, so that every read of [block]
     * sees the group as one state.
     *
     * Waits for the lock without blocking its thread.
     */
    public suspend inline fun <Answer> withRead(block: (ExpenseGroupReader) -> Answer): Answer = read().use(block)

    /**
     * Runs [block] with a read handle, and closes the handle when [block] returns or throws, so that every read of [block]
     * sees the group as one state.
     *
     * Waits for the lock by blocking its thread.
     */
    public inline fun <Answer> withReadBlocking(block: (ExpenseGroupReader) -> Answer): Answer = readBlocking().use(block)

    /**
     * A write handle, which holds the exclusive lock until it is closed, so that its reads and changes run with no other call
     * in between.
     *
     * Waits for the lock without blocking its thread; cancelling the coroutine cancels the wait. [writeBlocking] blocks instead.
     */
    public suspend fun write(): ExpenseGroupWriter = converting { ExpenseGroupWriter(granted({ it.release() }, handle::writeAsync)) }

    /**
     * A write handle, which holds the exclusive lock until it is closed, so that its reads and changes run with no other call
     * in between.
     *
     * Waits for the lock by blocking its thread; in a coroutine, [write] waits without blocking it. Any blocking call of the
     * group on the thread that holds the handle waits forever: close it first.
     */
    public fun writeBlocking(): ExpenseGroupWriter = converting { ExpenseGroupWriter(handle.write()) }

    /**
     * Runs [block] with a write handle, and closes the handle when [block] returns or throws, so that no other call runs
     * between the reads and changes of [block].
     *
     * Waits for the lock without blocking its thread.
     */
    public suspend inline fun <Answer> withWrite(block: (ExpenseGroupWriter) -> Answer): Answer = write().use(block)

    /**
     * Runs [block] with a write handle, and closes the handle when [block] returns or throws, so that no other call runs
     * between the reads and changes of [block].
     *
     * Waits for the lock by blocking its thread.
     */
    public inline fun <Answer> withWriteBlocking(block: (ExpenseGroupWriter) -> Answer): Answer = writeBlocking().use(block)

    // The group's own details: its identifier, name, currency, note, language, and saved form.

    /**
     * The group's identifier.
     */
    public suspend fun id(): ExpenseGroupId = converting { ExpenseGroupId(answered { handle.idAsync(it) }) }

    /**
     * The group's identifier.
     */
    public fun idBlocking(): ExpenseGroupId = converting { ExpenseGroupId(handle.id()) }

    /**
     * The group's name.
     */
    public suspend fun name(): String = converting { answered { handle.nameAsync(it) } }

    /**
     * The group's name.
     */
    public fun nameBlocking(): String = converting { handle.name() }

    /**
     * Renames the group.
     *
     * @throws EranosException.ExpenseGroup with [ExpenseGroupFailure.EmptyName] for a blank name.
     */
    @Throws(EranosException::class, CancellationException::class)
    public suspend fun rename(name: String): Unit = converting { answered { handle.setNameAsync(name, it) } }

    /**
     * Renames the group.
     *
     * @throws EranosException.ExpenseGroup with [ExpenseGroupFailure.EmptyName] for a blank name.
     */
    @Throws(EranosException::class)
    public fun renameBlocking(name: String): Unit = converting { handle.setName(name) }

    /**
     * The group currency, which every total is in.
     */
    public suspend fun currency(): CurrencyCode = converting { CurrencyCode.numbered(answered { handle.currencyAsync(it) }) }

    /**
     * The group currency, which every total is in.
     */
    public fun currencyBlocking(): CurrencyCode = converting { CurrencyCode.numbered(handle.currency()) }

    /**
     * Moves the group to [currency], converting every entry with the rate [rates] gives its currency.
     *
     * @throws EranosException.ExpenseGroup with [ExpenseGroupFailure.MissingExchangeRate] for a currency in use without a rate, and
     *   [ExpenseGroupFailure.UnexpectedExchangeRate] for a rate of the new group currency.
     */
    @Throws(EranosException::class, CancellationException::class)
    public suspend fun changeCurrency(
        currency: CurrencyCode,
        rates: Map<CurrencyCode, ExchangeRate>,
    ): Unit = converting { answered { handle.changeCurrencyAsync(currency.code, rates.generated(), it) } }

    /**
     * Moves the group to [currency], converting every entry with the rate [rates] gives its currency.
     *
     * @throws EranosException.ExpenseGroup with [ExpenseGroupFailure.MissingExchangeRate] for a currency in use without a rate, and
     *   [ExpenseGroupFailure.UnexpectedExchangeRate] for a rate of the new group currency.
     */
    @Throws(EranosException::class)
    public fun changeCurrencyBlocking(
        currency: CurrencyCode,
        rates: Map<CurrencyCode, ExchangeRate>,
    ): Unit = converting { handle.changeCurrency(currency.code, rates.generated()) }

    /**
     * The group's note.
     */
    public suspend fun note(): String? = converting { answered { handle.noteAsync(it) } }

    /**
     * The group's note.
     */
    public fun noteBlocking(): String? = converting { handle.note() }

    /**
     * Sets the group's note, trimmed; `null` or blank text clears it.
     */
    public suspend fun setNote(note: String?): Unit = converting { answered { handle.setNoteAsync(note, it) } }

    /**
     * Sets the group's note, trimmed; `null` or blank text clears it.
     */
    public fun setNoteBlocking(note: String?): Unit = converting { handle.setNote(note) }

    /**
     * The language the apps show the group in.
     */
    public suspend fun language(): Language? = converting { answered { handle.languageAsync(it) }?.let(::Language) }

    /**
     * The language the apps show the group in.
     */
    public fun languageBlocking(): Language? = converting { handle.language()?.let(::Language) }

    /**
     * Sets the language the apps show the group in, or clears it with `null`.
     */
    public suspend fun setLanguage(language: Language?): Unit = converting { answered { handle.setLanguageAsync(language?.toString(), it) } }

    /**
     * Sets the language the apps show the group in, or clears it with `null`.
     */
    public fun setLanguageBlocking(language: Language?): Unit = converting { handle.setLanguage(language?.toString()) }

    /**
     * The group in its saved form, as JSON, which [ExpenseGroup.load] reads back.
     */
    public suspend fun save(): String = converting { answered { handle.saveAsync(it) } }

    /**
     * The group in its saved form, as JSON, which [ExpenseGroup.load] reads back.
     */
    public fun saveBlocking(): String = converting { handle.save() }

    // The group's members.

    /**
     * Every member, archived ones included, in identifier order, which is creation order for generated identifiers.
     */
    public suspend fun members(): List<Member> = converting { answered { handle.membersAsync(it) }.map { it.converted() } }

    /**
     * Every member, archived ones included, in identifier order, which is creation order for generated identifiers.
     */
    public fun membersBlocking(): List<Member> = converting { handle.members().map { it.converted() } }

    /**
     * The member with the identifier [id], if the group holds them.
     *
     * @throws EranosException.Id for an identifier that is not one.
     */
    @Throws(EranosException::class, CancellationException::class)
    public suspend fun member(id: MemberId): Member? = converting { answered { handle.memberAsync(id.value, it) }?.converted() }

    /**
     * The member with the identifier [id], if the group holds them.
     *
     * @throws EranosException.Id for an identifier that is not one.
     */
    @Throws(EranosException::class)
    public fun memberBlocking(id: MemberId): Member? = converting { handle.member(id.value)?.converted() }

    /**
     * Whether the member with the identifier [id] is archived; `null` for a member the group does not hold.
     *
     * @throws EranosException.Id for an identifier that is not one.
     */
    @Throws(EranosException::class, CancellationException::class)
    public suspend fun isArchived(id: MemberId): Boolean? = converting { answered { handle.isArchivedAsync(id.value, it) } }

    /**
     * Whether the member with the identifier [id] is archived; `null` for a member the group does not hold.
     *
     * @throws EranosException.Id for an identifier that is not one.
     */
    @Throws(EranosException::class)
    public fun isArchivedBlocking(id: MemberId): Boolean? = converting { handle.isArchived(id.value) }

    /**
     * Adds [member] under their identifier and returns the identifier.
     *
     * @throws EranosException.Member with [MemberFailure.EmptyFirstName] for a blank first name.
     * @throws EranosException.PaymentAccount with [PaymentAccountFailure.EmptyName] for an account with a blank name.
     * @throws EranosException.ExpenseGroup with [ExpenseGroupFailure.DuplicateMember] for an identifier another member has.
     * @throws EranosException.Id for an identifier that is not one.
     */
    @IgnorableReturnValue
    @Throws(EranosException::class, CancellationException::class)
    public suspend fun add(member: Member): MemberId = converting { MemberId(answered { handle.addMemberAsync(member.generated, it) }) }

    /**
     * Adds [member] under their identifier and returns the identifier.
     *
     * @throws EranosException.Member with [MemberFailure.EmptyFirstName] for a blank first name.
     * @throws EranosException.PaymentAccount with [PaymentAccountFailure.EmptyName] for an account with a blank name.
     * @throws EranosException.ExpenseGroup with [ExpenseGroupFailure.DuplicateMember] for an identifier another member has.
     * @throws EranosException.Id for an identifier that is not one.
     */
    @IgnorableReturnValue
    @Throws(EranosException::class)
    public fun addBlocking(member: Member): MemberId = converting { MemberId(handle.addMember(member.generated)) }

    /**
     * Replaces the details of the member that [member] names by their identifier, and returns them as they were; an
     * archived member stays archived.
     *
     * @throws EranosException.Member as adding one does.
     * @throws EranosException.PaymentAccount as adding one does.
     * @throws EranosException.ExpenseGroup with [ExpenseGroupFailure.UnknownMember].
     * @throws EranosException.Id for an identifier that is not one.
     */
    @IgnorableReturnValue
    @Throws(EranosException::class, CancellationException::class)
    public suspend fun replace(member: Member): Member = converting { answered { handle.replaceMemberAsync(member.generated, it) }.converted() }

    /**
     * Replaces the details of the member that [member] names by their identifier, and returns them as they were; an
     * archived member stays archived.
     *
     * @throws EranosException.Member as adding one does.
     * @throws EranosException.PaymentAccount as adding one does.
     * @throws EranosException.ExpenseGroup with [ExpenseGroupFailure.UnknownMember].
     * @throws EranosException.Id for an identifier that is not one.
     */
    @IgnorableReturnValue
    @Throws(EranosException::class)
    public fun replaceBlocking(member: Member): Member = converting { handle.replaceMember(member.generated).converted() }

    /**
     * Archives the member with the identifier [id]: they keep their history and balance, and join no new expense.
     *
     * @throws EranosException.ExpenseGroup with [ExpenseGroupFailure.UnknownMember].
     * @throws EranosException.Id for an identifier that is not one.
     */
    @Throws(EranosException::class, CancellationException::class)
    public suspend fun archive(id: MemberId): Unit = converting { answered { handle.archiveMemberAsync(id.value, it) } }

    /**
     * Archives the member with the identifier [id]: they keep their history and balance, and join no new expense.
     *
     * @throws EranosException.ExpenseGroup with [ExpenseGroupFailure.UnknownMember].
     * @throws EranosException.Id for an identifier that is not one.
     */
    @Throws(EranosException::class)
    public fun archiveBlocking(id: MemberId): Unit = converting { handle.archiveMember(id.value) }

    /**
     * Makes the archived member with the identifier [id] active again.
     *
     * @throws EranosException.ExpenseGroup with [ExpenseGroupFailure.UnknownMember].
     * @throws EranosException.Id for an identifier that is not one.
     */
    @Throws(EranosException::class, CancellationException::class)
    public suspend fun unarchive(id: MemberId): Unit = converting { answered { handle.unarchiveMemberAsync(id.value, it) } }

    /**
     * Makes the archived member with the identifier [id] active again.
     *
     * @throws EranosException.ExpenseGroup with [ExpenseGroupFailure.UnknownMember].
     * @throws EranosException.Id for an identifier that is not one.
     */
    @Throws(EranosException::class)
    public fun unarchiveBlocking(id: MemberId): Unit = converting { handle.unarchiveMember(id.value) }

    /**
     * Removes the member with the identifier [id], who appears in no entry, and returns them.
     *
     * @throws EranosException.ExpenseGroup with [ExpenseGroupFailure.UnknownMember], and [ExpenseGroupFailure.MemberInUse] with the entries that
     *   still name them; archive such a member instead.
     * @throws EranosException.Id for an identifier that is not one.
     */
    @IgnorableReturnValue
    @Throws(EranosException::class, CancellationException::class)
    public suspend fun remove(id: MemberId): Member = converting { answered { handle.removeMemberAsync(id.value, it) }.converted() }

    /**
     * Removes the member with the identifier [id], who appears in no entry, and returns them.
     *
     * @throws EranosException.ExpenseGroup with [ExpenseGroupFailure.UnknownMember], and [ExpenseGroupFailure.MemberInUse] with the entries that
     *   still name them; archive such a member instead.
     * @throws EranosException.Id for an identifier that is not one.
     */
    @IgnorableReturnValue
    @Throws(EranosException::class)
    public fun removeBlocking(id: MemberId): Member = converting { handle.removeMember(id.value).converted() }

    // The group's categories.

    /**
     * Every category: the built-in one first, then the others in identifier order, which is creation order for generated
     * identifiers.
     */
    public suspend fun categories(): List<Category> = converting { answered { handle.categoriesAsync(it) }.map { it.converted() } }

    /**
     * Every category: the built-in one first, then the others in identifier order, which is creation order for generated
     * identifiers.
     */
    public fun categoriesBlocking(): List<Category> = converting { handle.categories().map { it.converted() } }

    /**
     * The category with the identifier [id], if the group holds it.
     *
     * @throws EranosException.Id for an identifier that is not one.
     */
    @Throws(EranosException::class, CancellationException::class)
    public suspend fun category(id: CategoryId): Category? = converting { answered { handle.categoryAsync(id.value, it) }?.converted() }

    /**
     * The category with the identifier [id], if the group holds it.
     *
     * @throws EranosException.Id for an identifier that is not one.
     */
    @Throws(EranosException::class)
    public fun categoryBlocking(id: CategoryId): Category? = converting { handle.category(id.value)?.converted() }

    /**
     * Adds [category] under its identifier and returns the identifier.
     *
     * @throws EranosException.Category with [CategoryFailure.EmptyName] for a blank name.
     * @throws EranosException.ExpenseGroup with [ExpenseGroupFailure.DuplicateCategory] for an identifier another category has,
     *   the built-in one's included, and [ExpenseGroupFailure.DuplicateCategoryName] for a name another category has, compared
     *   caselessly.
     * @throws EranosException.Id for an identifier that is not one.
     */
    @IgnorableReturnValue
    @Throws(EranosException::class, CancellationException::class)
    public suspend fun add(category: Category): CategoryId = converting { CategoryId(answered { handle.addCategoryAsync(category.generated, it) }) }

    /**
     * Adds [category] under its identifier and returns the identifier.
     *
     * @throws EranosException.Category with [CategoryFailure.EmptyName] for a blank name.
     * @throws EranosException.ExpenseGroup with [ExpenseGroupFailure.DuplicateCategory] for an identifier another category has,
     *   the built-in one's included, and [ExpenseGroupFailure.DuplicateCategoryName] for a name another category has, compared
     *   caselessly.
     * @throws EranosException.Id for an identifier that is not one.
     */
    @IgnorableReturnValue
    @Throws(EranosException::class)
    public fun addBlocking(category: Category): CategoryId = converting { CategoryId(handle.addCategory(category.generated)) }

    /**
     * Renames the category that [category] names by its identifier, and returns it as it was.
     *
     * @throws EranosException.Category with [CategoryFailure.EmptyName] for a blank name.
     * @throws EranosException.ExpenseGroup with [ExpenseGroupFailure.UnknownCategory], [ExpenseGroupFailure.BuiltInCategory], or
     *   [ExpenseGroupFailure.DuplicateCategoryName].
     * @throws EranosException.Id for an identifier that is not one.
     */
    @IgnorableReturnValue
    @Throws(EranosException::class, CancellationException::class)
    public suspend fun replace(category: Category): Category =
        converting { answered { handle.replaceCategoryAsync(category.generated, it) }.converted() }

    /**
     * Renames the category that [category] names by its identifier, and returns it as it was.
     *
     * @throws EranosException.Category with [CategoryFailure.EmptyName] for a blank name.
     * @throws EranosException.ExpenseGroup with [ExpenseGroupFailure.UnknownCategory], [ExpenseGroupFailure.BuiltInCategory], or
     *   [ExpenseGroupFailure.DuplicateCategoryName].
     * @throws EranosException.Id for an identifier that is not one.
     */
    @IgnorableReturnValue
    @Throws(EranosException::class)
    public fun replaceBlocking(category: Category): Category = converting { handle.replaceCategory(category.generated).converted() }

    /**
     * Removes the category with the identifier [id] and returns it; its expenses move to the built-in one.
     *
     * @throws EranosException.ExpenseGroup with [ExpenseGroupFailure.UnknownCategory] or [ExpenseGroupFailure.BuiltInCategory].
     * @throws EranosException.Id for an identifier that is not one.
     */
    @IgnorableReturnValue
    @Throws(EranosException::class, CancellationException::class)
    public suspend fun remove(id: CategoryId): Category = converting { answered { handle.removeCategoryAsync(id.value, it) }.converted() }

    /**
     * Removes the category with the identifier [id] and returns it; its expenses move to the built-in one.
     *
     * @throws EranosException.ExpenseGroup with [ExpenseGroupFailure.UnknownCategory] or [ExpenseGroupFailure.BuiltInCategory].
     * @throws EranosException.Id for an identifier that is not one.
     */
    @IgnorableReturnValue
    @Throws(EranosException::class)
    public fun removeBlocking(id: CategoryId): Category = converting { handle.removeCategory(id.value).converted() }

    // The group's expenses.

    /**
     * Every expense, in identifier order, which is creation order for generated identifiers.
     */
    public suspend fun expenses(): List<Expense> = converting { answered { handle.expensesAsync(it) }.map { it.converted() } }

    /**
     * Every expense, in identifier order, which is creation order for generated identifiers.
     */
    public fun expensesBlocking(): List<Expense> = converting { handle.expenses().map { it.converted() } }

    /**
     * The expense with the identifier [id], if the group holds it.
     *
     * @throws EranosException.Id for an identifier that is not one.
     */
    @Throws(EranosException::class, CancellationException::class)
    public suspend fun expense(id: ExpenseId): Expense? = converting { answered { handle.expenseAsync(id.value, it) }?.converted() }

    /**
     * The expense with the identifier [id], if the group holds it.
     *
     * @throws EranosException.Id for an identifier that is not one.
     */
    @Throws(EranosException::class)
    public fun expenseBlocking(id: ExpenseId): Expense? = converting { handle.expense(id.value)?.converted() }

    /**
     * How the expense with the identifier [id] divides, in the group currency, if the group holds it.
     *
     * @throws EranosException.Id for an identifier that is not one.
     */
    @Throws(EranosException::class, CancellationException::class)
    public suspend fun expenseShares(id: ExpenseId): ExpenseShares? = converting { answered { handle.expenseSharesAsync(id.value, it) }?.converted() }

    /**
     * How the expense with the identifier [id] divides, in the group currency, if the group holds it.
     *
     * @throws EranosException.Id for an identifier that is not one.
     */
    @Throws(EranosException::class)
    public fun expenseSharesBlocking(id: ExpenseId): ExpenseShares? = converting { handle.expenseShares(id.value)?.converted() }

    /**
     * Adds [expense] under its identifier and returns the identifier.
     *
     * @throws EranosException.Expense for an expense that does not build, such as one whose amounts do not add up.
     * @throws EranosException.ExpenseGroup for one that does not fit the group, such as [ExpenseGroupFailure.UnknownMember] or
     *   [ExpenseGroupFailure.ArchivedMember], and with [ExpenseGroupFailure.DuplicateExpense] for an identifier another expense
     *   has.
     * @throws EranosException.Id for an identifier that is not one.
     */
    @IgnorableReturnValue
    @Throws(EranosException::class, CancellationException::class)
    public suspend fun add(expense: Expense): ExpenseId = converting { ExpenseId(answered { handle.addExpenseAsync(expense.generated, it) }) }

    /**
     * Adds [expense] under its identifier and returns the identifier.
     *
     * @throws EranosException.Expense for an expense that does not build, such as one whose amounts do not add up.
     * @throws EranosException.ExpenseGroup for one that does not fit the group, such as [ExpenseGroupFailure.UnknownMember] or
     *   [ExpenseGroupFailure.ArchivedMember], and with [ExpenseGroupFailure.DuplicateExpense] for an identifier another expense
     *   has.
     * @throws EranosException.Id for an identifier that is not one.
     */
    @IgnorableReturnValue
    @Throws(EranosException::class)
    public fun addBlocking(expense: Expense): ExpenseId = converting { ExpenseId(handle.addExpense(expense.generated)) }

    /**
     * Replaces the expense that [expense] names by its identifier, and returns it as it was.
     *
     * @throws EranosException.Expense as adding one does.
     * @throws EranosException.ExpenseGroup with [ExpenseGroupFailure.UnknownExpense], and as adding one does.
     * @throws EranosException.Id for an identifier that is not one.
     */
    @IgnorableReturnValue
    @Throws(EranosException::class, CancellationException::class)
    public suspend fun replace(expense: Expense): Expense = converting { answered { handle.replaceExpenseAsync(expense.generated, it) }.converted() }

    /**
     * Replaces the expense that [expense] names by its identifier, and returns it as it was.
     *
     * @throws EranosException.Expense as adding one does.
     * @throws EranosException.ExpenseGroup with [ExpenseGroupFailure.UnknownExpense], and as adding one does.
     * @throws EranosException.Id for an identifier that is not one.
     */
    @IgnorableReturnValue
    @Throws(EranosException::class)
    public fun replaceBlocking(expense: Expense): Expense = converting { handle.replaceExpense(expense.generated).converted() }

    /**
     * Removes the expense with the identifier [id] and returns it.
     *
     * @throws EranosException.ExpenseGroup with [ExpenseGroupFailure.UnknownExpense].
     * @throws EranosException.Id for an identifier that is not one.
     */
    @IgnorableReturnValue
    @Throws(EranosException::class, CancellationException::class)
    public suspend fun remove(id: ExpenseId): Expense = converting { answered { handle.removeExpenseAsync(id.value, it) }.converted() }

    /**
     * Removes the expense with the identifier [id] and returns it.
     *
     * @throws EranosException.ExpenseGroup with [ExpenseGroupFailure.UnknownExpense].
     * @throws EranosException.Id for an identifier that is not one.
     */
    @IgnorableReturnValue
    @Throws(EranosException::class)
    public fun removeBlocking(id: ExpenseId): Expense = converting { handle.removeExpense(id.value).converted() }

    // The group's transfers.

    /**
     * Every transfer, in identifier order, which is creation order for generated identifiers.
     */
    public suspend fun transfers(): List<Transfer> = converting { answered { handle.transfersAsync(it) }.map { it.converted() } }

    /**
     * Every transfer, in identifier order, which is creation order for generated identifiers.
     */
    public fun transfersBlocking(): List<Transfer> = converting { handle.transfers().map { it.converted() } }

    /**
     * The transfer with the identifier [id], if the group holds it.
     *
     * @throws EranosException.Id for an identifier that is not one.
     */
    @Throws(EranosException::class, CancellationException::class)
    public suspend fun transfer(id: TransferId): Transfer? = converting { answered { handle.transferAsync(id.value, it) }?.converted() }

    /**
     * The transfer with the identifier [id], if the group holds it.
     *
     * @throws EranosException.Id for an identifier that is not one.
     */
    @Throws(EranosException::class)
    public fun transferBlocking(id: TransferId): Transfer? = converting { handle.transfer(id.value)?.converted() }

    /**
     * The amount in the group currency of the transfer with the identifier [id], if the group holds it.
     *
     * @throws EranosException.Id for an identifier that is not one.
     */
    @Throws(EranosException::class, CancellationException::class)
    public suspend fun transferAmount(id: TransferId): Money? = converting { answered { handle.transferAmountAsync(id.value, it) }?.converted() }

    /**
     * The amount in the group currency of the transfer with the identifier [id], if the group holds it.
     *
     * @throws EranosException.Id for an identifier that is not one.
     */
    @Throws(EranosException::class)
    public fun transferAmountBlocking(id: TransferId): Money? = converting { handle.transferAmount(id.value)?.converted() }

    /**
     * Adds [transfer] under its identifier and returns the identifier.
     *
     * @throws EranosException.Transfer for a transfer that does not build, such as [TransferFailure.SameMember].
     * @throws EranosException.ExpenseGroup with [ExpenseGroupFailure.UnknownMember], and [ExpenseGroupFailure.DuplicateTransfer]
     *   for an identifier another transfer has.
     * @throws EranosException.Id for an identifier that is not one.
     */
    @IgnorableReturnValue
    @Throws(EranosException::class, CancellationException::class)
    public suspend fun add(transfer: Transfer): TransferId = converting { TransferId(answered { handle.addTransferAsync(transfer.generated, it) }) }

    /**
     * Adds [transfer] under its identifier and returns the identifier.
     *
     * @throws EranosException.Transfer for a transfer that does not build, such as [TransferFailure.SameMember].
     * @throws EranosException.ExpenseGroup with [ExpenseGroupFailure.UnknownMember], and [ExpenseGroupFailure.DuplicateTransfer]
     *   for an identifier another transfer has.
     * @throws EranosException.Id for an identifier that is not one.
     */
    @IgnorableReturnValue
    @Throws(EranosException::class)
    public fun addBlocking(transfer: Transfer): TransferId = converting { TransferId(handle.addTransfer(transfer.generated)) }

    /**
     * Replaces the transfer that [transfer] names by its identifier, and returns it as it was.
     *
     * @throws EranosException.Transfer as adding one does.
     * @throws EranosException.ExpenseGroup with [ExpenseGroupFailure.UnknownTransfer], and as adding one does.
     * @throws EranosException.Id for an identifier that is not one.
     */
    @IgnorableReturnValue
    @Throws(EranosException::class, CancellationException::class)
    public suspend fun replace(transfer: Transfer): Transfer =
        converting { answered { handle.replaceTransferAsync(transfer.generated, it) }.converted() }

    /**
     * Replaces the transfer that [transfer] names by its identifier, and returns it as it was.
     *
     * @throws EranosException.Transfer as adding one does.
     * @throws EranosException.ExpenseGroup with [ExpenseGroupFailure.UnknownTransfer], and as adding one does.
     * @throws EranosException.Id for an identifier that is not one.
     */
    @IgnorableReturnValue
    @Throws(EranosException::class)
    public fun replaceBlocking(transfer: Transfer): Transfer = converting { handle.replaceTransfer(transfer.generated).converted() }

    /**
     * Removes the transfer with the identifier [id] and returns it.
     *
     * @throws EranosException.ExpenseGroup with [ExpenseGroupFailure.UnknownTransfer].
     * @throws EranosException.Id for an identifier that is not one.
     */
    @IgnorableReturnValue
    @Throws(EranosException::class, CancellationException::class)
    public suspend fun remove(id: TransferId): Transfer = converting { answered { handle.removeTransferAsync(id.value, it) }.converted() }

    /**
     * Removes the transfer with the identifier [id] and returns it.
     *
     * @throws EranosException.ExpenseGroup with [ExpenseGroupFailure.UnknownTransfer].
     * @throws EranosException.Id for an identifier that is not one.
     */
    @IgnorableReturnValue
    @Throws(EranosException::class)
    public fun removeBlocking(id: TransferId): Transfer = converting { handle.removeTransfer(id.value).converted() }

    // The group's totals and its settlements.

    /**
     * The group's totals.
     */
    public suspend fun summary(): Summary = converting { answered { handle.summaryAsync(it) }.converted() }

    /**
     * The group's totals.
     */
    public fun summaryBlocking(): Summary = converting { handle.summary().converted() }

    /**
     * The payments that settle every balance by [strategy].
     *
     * @throws EranosException.Settlement with [SettlementFailure.OutOfMemory] for an exact plan of more open balances than
     *   its table fits.
     */
    @Throws(EranosException::class, CancellationException::class)
    public suspend fun settlement(strategy: SettlementStrategy): SettlementPlan =
        converting { answered { handle.settlementAsync(strategy.generated, it) }.converted() }

    /**
     * The payments that settle every balance by [strategy].
     *
     * @throws EranosException.Settlement with [SettlementFailure.OutOfMemory] for an exact plan of more open balances than
     *   its table fits.
     */
    @Throws(EranosException::class)
    public fun settlementBlocking(strategy: SettlementStrategy): SettlementPlan = converting { handle.settlement(strategy.generated).converted() }

    /** The loading of a saved group. */
    public companion object {
        /**
         * The group saved as [json], loaded through the checks that adding its entries makes.
         *
         * Yields while it replays the entries; cancelling the coroutine cancels the load. [loadBlocking] blocks instead.
         *
         * @throws EranosException.InvalidJson for text that is not the saved form.
         * @throws EranosException.ExpenseGroup with [ExpenseGroupFailure.UnsupportedFormat] for a format this release cannot read, and
         *   the failures of entries that do not fit together.
         */
        @Throws(EranosException::class, CancellationException::class)
        public suspend fun load(json: String): ExpenseGroup = converting { ExpenseGroup(answered { loadExpenseGroupAsync(json, it) }) }

        /**
         * The group saved as [json], loaded through the checks that adding its entries makes.
         *
         * Blocks its thread until the load completes; in a coroutine, [load] yields while it replays the entries.
         *
         * @throws EranosException.InvalidJson for text that is not the saved form.
         * @throws EranosException.ExpenseGroup with [ExpenseGroupFailure.UnsupportedFormat] for a format this release cannot read, and
         *   the failures of entries that do not fit together.
         */
        @Throws(EranosException::class)
        public fun loadBlocking(json: String): ExpenseGroup = converting { ExpenseGroup(eranos.internal.ExpenseGroup.load(json)) }
    }
}

/** The rates as the generated code takes them: each currency beside its rate into the group currency. */
internal fun Map<CurrencyCode, ExchangeRate>.generated(): List<CurrencyRate> =
    map { (currency, rate) -> CurrencyRate(currency.code, rate.toString()) }
