package eranos;

import eranos.internal.CurrencyRate;
import eranos.internal.Eranos;
import eranos.internal.NewExpenseGroup;

import java.util.List;
import java.util.Map;
import java.util.Objects;
import java.util.Optional;
import java.util.concurrent.CompletableFuture;

/**
 * A group of people who share expenses, safe to share between threads.
 *
 * <p>Every call comes in two forms. The one named for the call waits for the group's lock by
 * blocking its thread; its twin, whose name ends in {@code Async}, waits without blocking a thread
 * and returns a {@link CompletableFuture}. Cancelling the future asks the library to cancel the
 * call, and the future then reports the library's answer: it is cancelled when the call left the
 * group as it was, and holds the result of a call that completed first, so {@code cancel} returns
 * false and the future stays pending until then. A future that a timeout completes leaves open
 * whether the change was made:
 *
 * <pre>{@code
 * final ExpenseGroup group = ExpenseGroup.builder("Flat", CurrencyCode.of("EUR")).build();
 * final MemberId ana = group.addMember(Member.builder("Ana").build());
 * final CompletableFuture<MemberId> bob = group.addMemberAsync(Member.builder("Bob").build());
 * }</pre>
 *
 * <p>Reads share the lock and run together; a change takes it alone, after the reads in progress.
 * {@link #close} frees the group; every call after it throws {@link IllegalStateException}.
 */
public final class ExpenseGroup implements AutoCloseable {
    /** The generated group this one forwards to. */
    private final eranos.internal.ExpenseGroup handle;

    private ExpenseGroup(final eranos.internal.ExpenseGroup handle) {
        this.handle = handle;
    }

    /**
     * A builder of a new group with no members and no entries, called {@code name}, whose totals
     * are in {@code currency}, under an identifier generated when it is called; {@link
     * #builder(ExpenseGroupId, String, CurrencyCode)} takes one instead.
     *
     * @param name the name
     * @param currency the group currency
     * @return the builder
     */
    public static Builder builder(final String name, final CurrencyCode currency) {
        return builder(ExpenseGroupId.generate(), name, currency);
    }

    /**
     * A builder of a new group with no members and no entries, called {@code name}, whose totals
     * are in {@code currency}, under the identifier {@code id}, such as the key an app's own store
     * gives it; {@link #builder(String, CurrencyCode)} generates one instead.
     *
     * @param id the identifier
     * @param name the name
     * @param currency the group currency
     * @return the builder
     */
    public static Builder builder(
            final ExpenseGroupId id, final String name, final CurrencyCode currency) {
        return new Builder(id, name, currency);
    }

    /**
     * The group saved as {@code json}, loaded through the checks that adding its entries makes.
     *
     * <p>Blocks its thread until the load completes; {@link #loadAsync} yields while it replays the
     * entries.
     *
     * @param json the saved group
     * @return the group
     * @throws EranosException.InvalidJson for text that is not the saved form
     * @throws EranosException.ExpenseGroup with {@link ExpenseGroupFailure.UnsupportedFormat} for a
     *     format this release cannot read, and the failures of entries that do not fit together
     */
    public static ExpenseGroup load(final String json) throws EranosException {
        return new ExpenseGroup(Converting.call(() -> eranos.internal.ExpenseGroup.load(json)));
    }

    /**
     * The group saved as {@code json}, loaded through the checks that adding its entries makes.
     *
     * <p>Yields while it replays the entries; cancelling the future cancels the load. The future
     * fails as {@link #load} throws.
     *
     * @param json the saved group
     * @return a future of the group
     */
    public static CompletableFuture<ExpenseGroup> loadAsync(final String json) {
        return Converting.answered(
                cancellation -> Eranos.loadExpenseGroupAsync(json, cancellation),
                ExpenseGroup::new);
    }

    /**
     * Frees the group; every call after it throws {@link IllegalStateException}, and closing a
     * closed group does nothing.
     */
    @Override
    public void close() {
        handle.close();
    }

    /**
     * A read handle, which holds the shared lock until it is closed.
     *
     * <p>Waits for the lock by blocking its thread; {@link #readAsync} waits without blocking it.
     *
     * @return the read handle
     */
    public ExpenseGroupReader read() {
        return new ExpenseGroupReader(Converting.callUnfailing(handle::read));
    }

    /**
     * A read handle, which holds the shared lock until it is closed.
     *
     * <p>Waits for the lock without blocking a thread; cancelling the future cancels the wait.
     *
     * @return a future of the read handle
     */
    public CompletableFuture<ExpenseGroupReader> readAsync() {
        return Converting.granted(
                handle::readAsync, ExpenseGroupReader::new, ExpenseGroupReader::close);
    }

    /**
     * A write handle, which holds the exclusive lock until it is closed, so that its reads and
     * changes run with no other call in between.
     *
     * <p>Waits for the lock by blocking its thread; {@link #writeAsync} waits without blocking it.
     * Any blocking call of the group on the thread that holds the handle waits forever: close it
     * first.
     *
     * @return the write handle
     */
    public ExpenseGroupWriter write() {
        return new ExpenseGroupWriter(Converting.callUnfailing(handle::write));
    }

    /**
     * A write handle, which holds the exclusive lock until it is closed, so that its reads and
     * changes run with no other call in between.
     *
     * <p>Waits for the lock without blocking a thread; cancelling the future cancels the wait.
     *
     * @return a future of the write handle
     */
    public CompletableFuture<ExpenseGroupWriter> writeAsync() {
        return Converting.granted(
                handle::writeAsync, ExpenseGroupWriter::new, ExpenseGroupWriter::close);
    }

    // The group's own details: its identifier, name, currency, note, language, and saved
    // form.

    /**
     * The group's identifier.
     *
     * @return the identifier
     */
    public ExpenseGroupId id() {
        return new ExpenseGroupId(handle.id());
    }

    /**
     * The group's identifier.
     *
     * @return a future of the identifier
     */
    public CompletableFuture<ExpenseGroupId> idAsync() {
        return Converting.answered(handle::idAsync, value -> new ExpenseGroupId(value));
    }

    /**
     * The group's name.
     *
     * @return the text
     */
    public String name() {
        return handle.name();
    }

    /**
     * The group's name.
     *
     * @return a future of the text
     */
    public CompletableFuture<String> nameAsync() {
        return Converting.answered(handle::nameAsync, value -> value);
    }

    /**
     * Renames the group.
     *
     * @param name the new name
     * @throws EranosException.ExpenseGroup with {@link ExpenseGroupFailure.EmptyName} for a blank
     *     name
     */
    public void setName(final String name) throws EranosException {
        Converting.run(() -> handle.setName(name));
    }

    /**
     * Renames the group.
     *
     * <p>The future fails with {@link EranosException.ExpenseGroup} with {@link
     * ExpenseGroupFailure.EmptyName} for a blank name.
     *
     * @param name the new name
     * @return a future of the call's end
     */
    public CompletableFuture<Void> setNameAsync(final String name) {
        return Converting.answered(
                cancellation -> handle.setNameAsync(name, cancellation), _ -> null);
    }

    /**
     * The group currency, which every total is in.
     *
     * @return the currency
     */
    public CurrencyCode currency() {
        return CurrencyCode.converted(handle.currency());
    }

    /**
     * The group currency, which every total is in.
     *
     * @return a future of the currency
     */
    public CompletableFuture<CurrencyCode> currencyAsync() {
        return Converting.answered(handle::currencyAsync, value -> CurrencyCode.converted(value));
    }

    /**
     * Moves the group to {@code currency}, converting every entry with the rate {@code rates} gives
     * its currency.
     *
     * @param currency the new group currency
     * @param rates the rate into the new group currency of every other currency the entries use
     * @throws EranosException.ExpenseGroup with {@link ExpenseGroupFailure.MissingExchangeRate} for
     *     a currency in use without a rate, and {@link ExpenseGroupFailure.UnexpectedExchangeRate}
     *     for a rate of the new group currency
     */
    public void changeCurrency(
            final CurrencyCode currency, final Map<CurrencyCode, ExchangeRate> rates)
            throws EranosException {
        Converting.run(() -> handle.changeCurrency(currency.code(), rates(rates)));
    }

    /**
     * Moves the group to {@code currency}, converting every entry with the rate {@code rates} gives
     * its currency.
     *
     * <p>The future fails with {@link EranosException.ExpenseGroup} with {@link
     * ExpenseGroupFailure.MissingExchangeRate} for a currency in use without a rate, and {@link
     * ExpenseGroupFailure.UnexpectedExchangeRate} for a rate of the new group currency.
     *
     * @param currency the new group currency
     * @param rates the rate into the new group currency of every other currency the entries use
     * @return a future of the call's end
     */
    public CompletableFuture<Void> changeCurrencyAsync(
            final CurrencyCode currency, final Map<CurrencyCode, ExchangeRate> rates) {
        return Converting.answered(
                cancellation ->
                        handle.changeCurrencyAsync(currency.code(), rates(rates), cancellation),
                _ -> null);
    }

    /**
     * The group's note, if it has one.
     *
     * @return the note, if the group has one
     */
    public Optional<String> note() {
        return Optional.ofNullable(handle.note());
    }

    /**
     * The group's note, if it has one.
     *
     * @return a future of the note, if the group has one
     */
    public CompletableFuture<Optional<String>> noteAsync() {
        return Converting.answered(handle::noteAsync, value -> Optional.ofNullable(value));
    }

    /**
     * Sets the group's note, trimmed; blank text clears it, as {@link #clearNote} does.
     *
     * @param note the new note
     */
    public void setNote(final String note) {
        Objects.requireNonNull(note, "note");
        handle.setNote(note);
    }

    /**
     * Sets the group's note, trimmed; blank text clears it, as {@link #clearNoteAsync} does.
     *
     * @param note the new note
     * @return a future of the call's end
     */
    public CompletableFuture<Void> setNoteAsync(final String note) {
        Objects.requireNonNull(note, "note");

        return Converting.answered(
                cancellation -> handle.setNoteAsync(note, cancellation), _ -> null);
    }

    /** Clears the group's note, which {@link #setNote} sets. */
    public void clearNote() {
        handle.setNote(null);
    }

    /**
     * Clears the group's note, which {@link #setNoteAsync} sets.
     *
     * @return a future of the call's end
     */
    public CompletableFuture<Void> clearNoteAsync() {
        return Converting.answered(
                cancellation -> handle.setNoteAsync(null, cancellation), _ -> null);
    }

    /**
     * The language the apps show the group in, if it has one.
     *
     * @return the language, if the group has one
     */
    public Optional<Language> language() {
        return Optional.ofNullable(handle.language()).map(Language::known);
    }

    /**
     * The language the apps show the group in, if it has one.
     *
     * @return a future of the language, if the group has one
     */
    public CompletableFuture<Optional<Language>> languageAsync() {
        return Converting.answered(
                handle::languageAsync, value -> Optional.ofNullable(value).map(Language::known));
    }

    /**
     * Sets the language the apps show the group in.
     *
     * @param language the new language
     */
    public void setLanguage(final Language language) {
        Converting.runUnfailing(() -> handle.setLanguage(language.toString()));
    }

    /**
     * Sets the language the apps show the group in.
     *
     * @param language the new language
     * @return a future of the call's end
     */
    public CompletableFuture<Void> setLanguageAsync(final Language language) {
        return Converting.answered(
                cancellation -> handle.setLanguageAsync(language.toString(), cancellation),
                _ -> null);
    }

    /** Clears the language the apps show the group in. */
    public void clearLanguage() {
        Converting.runUnfailing(() -> handle.setLanguage(null));
    }

    /**
     * Clears the language the apps show the group in.
     *
     * @return a future of the call's end
     */
    public CompletableFuture<Void> clearLanguageAsync() {
        return Converting.answered(
                cancellation -> handle.setLanguageAsync(null, cancellation), _ -> null);
    }

    /**
     * The group in its saved form, as JSON, which {@link ExpenseGroup#load} reads back.
     *
     * @return the text
     */
    public String save() {
        return handle.save();
    }

    /**
     * The group in its saved form, as JSON, which {@link ExpenseGroup#load} reads back.
     *
     * @return a future of the text
     */
    public CompletableFuture<String> saveAsync() {
        return Converting.answered(handle::saveAsync, value -> value);
    }

    // The group's members.

    /**
     * Every member, archived ones included, in identifier order, which is creation order for
     * generated identifiers.
     *
     * @return the members
     */
    public List<Member> members() {
        return handle.members().stream().map(Member::converted).toList();
    }

    /**
     * Every member, archived ones included, in identifier order, which is creation order for
     * generated identifiers.
     *
     * @return a future of the members
     */
    public CompletableFuture<List<Member>> membersAsync() {
        return Converting.answered(
                handle::membersAsync, value -> value.stream().map(Member::converted).toList());
    }

    /**
     * The member with the identifier {@code id}, if the group holds them.
     *
     * @param id the identifier
     * @return the member, if the group holds them
     * @throws EranosException.Id for an identifier that is not one
     */
    public Optional<Member> member(final MemberId id) throws EranosException {
        return Converting.call(
                () -> Optional.ofNullable(handle.member(id.value())).map(Member::converted));
    }

    /**
     * The member with the identifier {@code id}, if the group holds them.
     *
     * <p>The future fails with {@link EranosException.Id} for an identifier that is not one.
     *
     * @param id the identifier
     * @return a future of the member, if the group holds them
     */
    public CompletableFuture<Optional<Member>> memberAsync(final MemberId id) {
        return Converting.answered(
                cancellation -> handle.memberAsync(id.value(), cancellation),
                value -> Optional.ofNullable(value).map(Member::converted));
    }

    /**
     * Whether the member with the identifier {@code id} is archived; empty for a member the group
     * does not hold.
     *
     * @param id the identifier
     * @return whether the member is archived, if the group holds them
     * @throws EranosException.Id for an identifier that is not one
     */
    public Optional<Boolean> isArchived(final MemberId id) throws EranosException {
        return Converting.call(() -> Optional.ofNullable(handle.isArchived(id.value())));
    }

    /**
     * Whether the member with the identifier {@code id} is archived; empty for a member the group
     * does not hold.
     *
     * <p>The future fails with {@link EranosException.Id} for an identifier that is not one.
     *
     * @param id the identifier
     * @return a future of whether the member is archived, if the group holds them
     */
    public CompletableFuture<Optional<Boolean>> isArchivedAsync(final MemberId id) {
        return Converting.answered(
                cancellation -> handle.isArchivedAsync(id.value(), cancellation),
                value -> Optional.ofNullable(value));
    }

    /**
     * Adds {@code member} under their identifier, and returns the identifier.
     *
     * @param member the member
     * @return the member's identifier
     * @throws EranosException.Member with {@link MemberFailure.EmptyFirstName} for a blank first
     *     name
     * @throws EranosException.PaymentAccount with {@link PaymentAccountFailure.EmptyName} for an
     *     account with a blank name
     * @throws EranosException.ExpenseGroup with {@link ExpenseGroupFailure.DuplicateMember} for an
     *     identifier the group holds
     * @throws EranosException.Id for an identifier that is not one
     */
    public MemberId addMember(final Member member) throws EranosException {
        return Converting.call(() -> new MemberId(handle.addMember(member.generated())));
    }

    /**
     * Adds {@code member} under their identifier, and returns the identifier.
     *
     * <p>The future fails with {@link EranosException.Member} with {@link
     * MemberFailure.EmptyFirstName} for a blank first name; {@link EranosException.PaymentAccount}
     * with {@link PaymentAccountFailure.EmptyName} for an account with a blank name; {@link
     * EranosException.ExpenseGroup} with {@link ExpenseGroupFailure.DuplicateMember} for an
     * identifier the group holds; {@link EranosException.Id} for an identifier that is not one.
     *
     * @param member the member
     * @return a future of the member's identifier
     */
    public CompletableFuture<MemberId> addMemberAsync(final Member member) {
        return Converting.answered(
                cancellation -> handle.addMemberAsync(member.generated(), cancellation),
                value -> new MemberId(value));
    }

    /**
     * Replaces the details of the member that {@code member} names by their identifier, and returns
     * them as they were; an archived member stays archived.
     *
     * @param member the member
     * @return the member as they were
     * @throws EranosException.Member as adding one does
     * @throws EranosException.PaymentAccount as adding one does
     * @throws EranosException.ExpenseGroup with {@link ExpenseGroupFailure.UnknownMember} for an
     *     identifier the group does not hold
     * @throws EranosException.Id for an identifier that is not one
     */
    public Member replaceMember(final Member member) throws EranosException {
        return Converting.call(() -> Member.converted(handle.replaceMember(member.generated())));
    }

    /**
     * Replaces the details of the member that {@code member} names by their identifier, and returns
     * them as they were; an archived member stays archived.
     *
     * <p>The future fails with {@link EranosException.Member} as adding one does; {@link
     * EranosException.PaymentAccount} as adding one does; {@link EranosException.ExpenseGroup} with
     * {@link ExpenseGroupFailure.UnknownMember} for an identifier the group does not hold; {@link
     * EranosException.Id} for an identifier that is not one.
     *
     * @param member the member
     * @return a future of the member as they were
     */
    public CompletableFuture<Member> replaceMemberAsync(final Member member) {
        return Converting.answered(
                cancellation -> handle.replaceMemberAsync(member.generated(), cancellation),
                value -> Member.converted(value));
    }

    /**
     * Archives the member with the identifier {@code id}: they keep their history and balance, and
     * join no new expense.
     *
     * @param id the identifier
     * @throws EranosException.ExpenseGroup with {@link ExpenseGroupFailure.UnknownMember}
     * @throws EranosException.Id for an identifier that is not one
     */
    public void archiveMember(final MemberId id) throws EranosException {
        Converting.run(() -> handle.archiveMember(id.value()));
    }

    /**
     * Archives the member with the identifier {@code id}: they keep their history and balance, and
     * join no new expense.
     *
     * <p>The future fails with {@link EranosException.ExpenseGroup} with {@link
     * ExpenseGroupFailure.UnknownMember}; {@link EranosException.Id} for an identifier that is not
     * one.
     *
     * @param id the identifier
     * @return a future of the call's end
     */
    public CompletableFuture<Void> archiveMemberAsync(final MemberId id) {
        return Converting.answered(
                cancellation -> handle.archiveMemberAsync(id.value(), cancellation), _ -> null);
    }

    /**
     * Makes the archived member with the identifier {@code id} active again.
     *
     * @param id the identifier
     * @throws EranosException.ExpenseGroup with {@link ExpenseGroupFailure.UnknownMember}
     * @throws EranosException.Id for an identifier that is not one
     */
    public void unarchiveMember(final MemberId id) throws EranosException {
        Converting.run(() -> handle.unarchiveMember(id.value()));
    }

    /**
     * Makes the archived member with the identifier {@code id} active again.
     *
     * <p>The future fails with {@link EranosException.ExpenseGroup} with {@link
     * ExpenseGroupFailure.UnknownMember}; {@link EranosException.Id} for an identifier that is not
     * one.
     *
     * @param id the identifier
     * @return a future of the call's end
     */
    public CompletableFuture<Void> unarchiveMemberAsync(final MemberId id) {
        return Converting.answered(
                cancellation -> handle.unarchiveMemberAsync(id.value(), cancellation), _ -> null);
    }

    /**
     * Removes the member with the identifier {@code id}, who appears in no entry, and returns them.
     *
     * @param id the identifier
     * @return the member as they were
     * @throws EranosException.ExpenseGroup with {@link ExpenseGroupFailure.UnknownMember}, and
     *     {@link ExpenseGroupFailure.MemberInUse} with the entries that still name them; archive
     *     such a member instead
     * @throws EranosException.Id for an identifier that is not one
     */
    public Member removeMember(final MemberId id) throws EranosException {
        return Converting.call(() -> Member.converted(handle.removeMember(id.value())));
    }

    /**
     * Removes the member with the identifier {@code id}, who appears in no entry, and returns them.
     *
     * <p>The future fails with {@link EranosException.ExpenseGroup} with {@link
     * ExpenseGroupFailure.UnknownMember}, and {@link ExpenseGroupFailure.MemberInUse} with the
     * entries that still name them; archive such a member instead; {@link EranosException.Id} for
     * an identifier that is not one.
     *
     * @param id the identifier
     * @return a future of the member as they were
     */
    public CompletableFuture<Member> removeMemberAsync(final MemberId id) {
        return Converting.answered(
                cancellation -> handle.removeMemberAsync(id.value(), cancellation),
                value -> Member.converted(value));
    }

    // The group's categories.

    /**
     * Every category: the built-in one first, then the others in identifier order, which is
     * creation order for generated identifiers.
     *
     * @return the categories
     */
    public List<Category> categories() {
        return handle.categories().stream().map(Category::converted).toList();
    }

    /**
     * Every category: the built-in one first, then the others in identifier order, which is
     * creation order for generated identifiers.
     *
     * @return a future of the categories
     */
    public CompletableFuture<List<Category>> categoriesAsync() {
        return Converting.answered(
                handle::categoriesAsync, value -> value.stream().map(Category::converted).toList());
    }

    /**
     * The category with the identifier {@code id}, if the group holds it.
     *
     * @param id the identifier
     * @return the category, if the group holds it
     * @throws EranosException.Id for an identifier that is not one
     */
    public Optional<Category> category(final CategoryId id) throws EranosException {
        return Converting.call(
                () -> Optional.ofNullable(handle.category(id.value())).map(Category::converted));
    }

    /**
     * The category with the identifier {@code id}, if the group holds it.
     *
     * <p>The future fails with {@link EranosException.Id} for an identifier that is not one.
     *
     * @param id the identifier
     * @return a future of the category, if the group holds it
     */
    public CompletableFuture<Optional<Category>> categoryAsync(final CategoryId id) {
        return Converting.answered(
                cancellation -> handle.categoryAsync(id.value(), cancellation),
                value -> Optional.ofNullable(value).map(Category::converted));
    }

    /**
     * Adds {@code category} under its identifier, and returns the identifier.
     *
     * @param category the category
     * @return the category's identifier
     * @throws EranosException.Category with {@link CategoryFailure.EmptyName} for a blank name
     * @throws EranosException.ExpenseGroup with {@link ExpenseGroupFailure.DuplicateCategory} for
     *     an identifier the group holds, and {@link ExpenseGroupFailure.DuplicateCategoryName} for
     *     a name another category has, compared caselessly
     * @throws EranosException.Id for an identifier that is not one
     */
    public CategoryId addCategory(final Category category) throws EranosException {
        return Converting.call(() -> new CategoryId(handle.addCategory(category.generated())));
    }

    /**
     * Adds {@code category} under its identifier, and returns the identifier.
     *
     * <p>The future fails with {@link EranosException.Category} with {@link
     * CategoryFailure.EmptyName} for a blank name; {@link EranosException.ExpenseGroup} with {@link
     * ExpenseGroupFailure.DuplicateCategory} for an identifier the group holds, and {@link
     * ExpenseGroupFailure.DuplicateCategoryName} for a name another category has, compared
     * caselessly; {@link EranosException.Id} for an identifier that is not one.
     *
     * @param category the category
     * @return a future of the category's identifier
     */
    public CompletableFuture<CategoryId> addCategoryAsync(final Category category) {
        return Converting.answered(
                cancellation -> handle.addCategoryAsync(category.generated(), cancellation),
                value -> new CategoryId(value));
    }

    /**
     * Renames the category that {@code category} names by its identifier, and returns it as it was.
     *
     * @param category the category
     * @return the category as it was
     * @throws EranosException.Category with {@link CategoryFailure.EmptyName} for a blank name
     * @throws EranosException.ExpenseGroup with {@link ExpenseGroupFailure.UnknownCategory} for an
     *     identifier the group does not hold, {@link ExpenseGroupFailure.BuiltInCategory}, or
     *     {@link ExpenseGroupFailure.DuplicateCategoryName}
     * @throws EranosException.Id for an identifier that is not one
     */
    public Category replaceCategory(final Category category) throws EranosException {
        return Converting.call(
                () -> Category.converted(handle.replaceCategory(category.generated())));
    }

    /**
     * Renames the category that {@code category} names by its identifier, and returns it as it was.
     *
     * <p>The future fails with {@link EranosException.Category} with {@link
     * CategoryFailure.EmptyName} for a blank name; {@link EranosException.ExpenseGroup} with {@link
     * ExpenseGroupFailure.UnknownCategory} for an identifier the group does not hold, {@link
     * ExpenseGroupFailure.BuiltInCategory}, or {@link ExpenseGroupFailure.DuplicateCategoryName};
     * {@link EranosException.Id} for an identifier that is not one.
     *
     * @param category the category
     * @return a future of the category as it was
     */
    public CompletableFuture<Category> replaceCategoryAsync(final Category category) {
        return Converting.answered(
                cancellation -> handle.replaceCategoryAsync(category.generated(), cancellation),
                value -> Category.converted(value));
    }

    /**
     * Removes the category with the identifier {@code id} and returns it; its expenses move to the
     * built-in one.
     *
     * @param id the identifier
     * @return the category as it was
     * @throws EranosException.ExpenseGroup with {@link ExpenseGroupFailure.UnknownCategory} or
     *     {@link ExpenseGroupFailure.BuiltInCategory}
     * @throws EranosException.Id for an identifier that is not one
     */
    public Category removeCategory(final CategoryId id) throws EranosException {
        return Converting.call(() -> Category.converted(handle.removeCategory(id.value())));
    }

    /**
     * Removes the category with the identifier {@code id} and returns it; its expenses move to the
     * built-in one.
     *
     * <p>The future fails with {@link EranosException.ExpenseGroup} with {@link
     * ExpenseGroupFailure.UnknownCategory} or {@link ExpenseGroupFailure.BuiltInCategory}; {@link
     * EranosException.Id} for an identifier that is not one.
     *
     * @param id the identifier
     * @return a future of the category as it was
     */
    public CompletableFuture<Category> removeCategoryAsync(final CategoryId id) {
        return Converting.answered(
                cancellation -> handle.removeCategoryAsync(id.value(), cancellation),
                value -> Category.converted(value));
    }

    // The group's expenses.

    /**
     * Every expense, in identifier order, which is creation order for generated identifiers.
     *
     * @return the expenses
     */
    public List<Expense> expenses() {
        return handle.expenses().stream().map(Expense::converted).toList();
    }

    /**
     * Every expense, in identifier order, which is creation order for generated identifiers.
     *
     * @return a future of the expenses
     */
    public CompletableFuture<List<Expense>> expensesAsync() {
        return Converting.answered(
                handle::expensesAsync, value -> value.stream().map(Expense::converted).toList());
    }

    /**
     * The expense with the identifier {@code id}, if the group holds it.
     *
     * @param id the identifier
     * @return the expense, if the group holds it
     * @throws EranosException.Id for an identifier that is not one
     */
    public Optional<Expense> expense(final ExpenseId id) throws EranosException {
        return Converting.call(
                () -> Optional.ofNullable(handle.expense(id.value())).map(Expense::converted));
    }

    /**
     * The expense with the identifier {@code id}, if the group holds it.
     *
     * <p>The future fails with {@link EranosException.Id} for an identifier that is not one.
     *
     * @param id the identifier
     * @return a future of the expense, if the group holds it
     */
    public CompletableFuture<Optional<Expense>> expenseAsync(final ExpenseId id) {
        return Converting.answered(
                cancellation -> handle.expenseAsync(id.value(), cancellation),
                value -> Optional.ofNullable(value).map(Expense::converted));
    }

    /**
     * How the expense with the identifier {@code id} divides, in the group currency, if the group
     * holds it.
     *
     * @param id the identifier
     * @return the shares, if the group holds the expense
     * @throws EranosException.Id for an identifier that is not one
     */
    public Optional<ExpenseShares> expenseShares(final ExpenseId id) throws EranosException {
        return Converting.call(
                () ->
                        Optional.ofNullable(handle.expenseShares(id.value()))
                                .map(ExpenseShares::converted));
    }

    /**
     * How the expense with the identifier {@code id} divides, in the group currency, if the group
     * holds it.
     *
     * <p>The future fails with {@link EranosException.Id} for an identifier that is not one.
     *
     * @param id the identifier
     * @return a future of the shares, if the group holds the expense
     */
    public CompletableFuture<Optional<ExpenseShares>> expenseSharesAsync(final ExpenseId id) {
        return Converting.answered(
                cancellation -> handle.expenseSharesAsync(id.value(), cancellation),
                value -> Optional.ofNullable(value).map(ExpenseShares::converted));
    }

    /**
     * Adds {@code expense} under its identifier, and returns the identifier.
     *
     * @param expense the expense
     * @return the expense's identifier
     * @throws EranosException.Expense for an expense that does not build, such as one whose amounts
     *     do not add up
     * @throws EranosException.ExpenseGroup for one that does not fit the group, such as {@link
     *     ExpenseGroupFailure.DuplicateExpense} for an identifier the group holds, {@link
     *     ExpenseGroupFailure.UnknownMember}, or {@link ExpenseGroupFailure.ArchivedMember}
     * @throws EranosException.Id for an identifier that is not one
     */
    public ExpenseId addExpense(final Expense expense) throws EranosException {
        return Converting.call(() -> new ExpenseId(handle.addExpense(expense.generated())));
    }

    /**
     * Adds {@code expense} under its identifier, and returns the identifier.
     *
     * <p>The future fails with {@link EranosException.Expense} for an expense that does not build,
     * such as one whose amounts do not add up; {@link EranosException.ExpenseGroup} for one that
     * does not fit the group, such as {@link ExpenseGroupFailure.DuplicateExpense} for an
     * identifier the group holds, {@link ExpenseGroupFailure.UnknownMember}, or {@link
     * ExpenseGroupFailure.ArchivedMember}; {@link EranosException.Id} for an identifier that is not
     * one.
     *
     * @param expense the expense
     * @return a future of the expense's identifier
     */
    public CompletableFuture<ExpenseId> addExpenseAsync(final Expense expense) {
        return Converting.answered(
                cancellation -> handle.addExpenseAsync(expense.generated(), cancellation),
                value -> new ExpenseId(value));
    }

    /**
     * Replaces the expense that {@code expense} names by its identifier, and returns it as it was.
     *
     * @param expense the expense
     * @return the expense as it was
     * @throws EranosException.Expense as adding one does
     * @throws EranosException.ExpenseGroup with {@link ExpenseGroupFailure.UnknownExpense} for an
     *     identifier the group does not hold, and as adding one does
     * @throws EranosException.Id for an identifier that is not one
     */
    public Expense replaceExpense(final Expense expense) throws EranosException {
        return Converting.call(() -> Expense.converted(handle.replaceExpense(expense.generated())));
    }

    /**
     * Replaces the expense that {@code expense} names by its identifier, and returns it as it was.
     *
     * <p>The future fails with {@link EranosException.Expense} as adding one does; {@link
     * EranosException.ExpenseGroup} with {@link ExpenseGroupFailure.UnknownExpense} for an
     * identifier the group does not hold, and as adding one does; {@link EranosException.Id} for an
     * identifier that is not one.
     *
     * @param expense the expense
     * @return a future of the expense as it was
     */
    public CompletableFuture<Expense> replaceExpenseAsync(final Expense expense) {
        return Converting.answered(
                cancellation -> handle.replaceExpenseAsync(expense.generated(), cancellation),
                value -> Expense.converted(value));
    }

    /**
     * Removes the expense with the identifier {@code id} and returns it.
     *
     * @param id the identifier
     * @return the expense as it was
     * @throws EranosException.ExpenseGroup with {@link ExpenseGroupFailure.UnknownExpense}
     * @throws EranosException.Id for an identifier that is not one
     */
    public Expense removeExpense(final ExpenseId id) throws EranosException {
        return Converting.call(() -> Expense.converted(handle.removeExpense(id.value())));
    }

    /**
     * Removes the expense with the identifier {@code id} and returns it.
     *
     * <p>The future fails with {@link EranosException.ExpenseGroup} with {@link
     * ExpenseGroupFailure.UnknownExpense}; {@link EranosException.Id} for an identifier that is not
     * one.
     *
     * @param id the identifier
     * @return a future of the expense as it was
     */
    public CompletableFuture<Expense> removeExpenseAsync(final ExpenseId id) {
        return Converting.answered(
                cancellation -> handle.removeExpenseAsync(id.value(), cancellation),
                value -> Expense.converted(value));
    }

    // The group's transfers.

    /**
     * Every transfer, in identifier order, which is creation order for generated identifiers.
     *
     * @return the transfers
     */
    public List<Transfer> transfers() {
        return handle.transfers().stream().map(Transfer::converted).toList();
    }

    /**
     * Every transfer, in identifier order, which is creation order for generated identifiers.
     *
     * @return a future of the transfers
     */
    public CompletableFuture<List<Transfer>> transfersAsync() {
        return Converting.answered(
                handle::transfersAsync, value -> value.stream().map(Transfer::converted).toList());
    }

    /**
     * The transfer with the identifier {@code id}, if the group holds it.
     *
     * @param id the identifier
     * @return the transfer, if the group holds it
     * @throws EranosException.Id for an identifier that is not one
     */
    public Optional<Transfer> transfer(final TransferId id) throws EranosException {
        return Converting.call(
                () -> Optional.ofNullable(handle.transfer(id.value())).map(Transfer::converted));
    }

    /**
     * The transfer with the identifier {@code id}, if the group holds it.
     *
     * <p>The future fails with {@link EranosException.Id} for an identifier that is not one.
     *
     * @param id the identifier
     * @return a future of the transfer, if the group holds it
     */
    public CompletableFuture<Optional<Transfer>> transferAsync(final TransferId id) {
        return Converting.answered(
                cancellation -> handle.transferAsync(id.value(), cancellation),
                value -> Optional.ofNullable(value).map(Transfer::converted));
    }

    /**
     * The amount in the group currency of the transfer with the identifier {@code id}, if the group
     * holds it.
     *
     * @param id the identifier
     * @return the amount, if the group holds the transfer
     * @throws EranosException.Id for an identifier that is not one
     */
    public Optional<Money> transferAmount(final TransferId id) throws EranosException {
        return Converting.call(
                () -> Optional.ofNullable(handle.transferAmount(id.value())).map(Money::converted));
    }

    /**
     * The amount in the group currency of the transfer with the identifier {@code id}, if the group
     * holds it.
     *
     * <p>The future fails with {@link EranosException.Id} for an identifier that is not one.
     *
     * @param id the identifier
     * @return a future of the amount, if the group holds the transfer
     */
    public CompletableFuture<Optional<Money>> transferAmountAsync(final TransferId id) {
        return Converting.answered(
                cancellation -> handle.transferAmountAsync(id.value(), cancellation),
                value -> Optional.ofNullable(value).map(Money::converted));
    }

    /**
     * Adds {@code transfer} under its identifier, and returns the identifier.
     *
     * @param transfer the transfer
     * @return the transfer's identifier
     * @throws EranosException.Transfer for a transfer that does not build, such as {@link
     *     TransferFailure.SameMember}
     * @throws EranosException.ExpenseGroup with {@link ExpenseGroupFailure.DuplicateTransfer} for
     *     an identifier the group holds, and {@link ExpenseGroupFailure.UnknownMember}
     * @throws EranosException.Id for an identifier that is not one
     */
    public TransferId addTransfer(final Transfer transfer) throws EranosException {
        return Converting.call(() -> new TransferId(handle.addTransfer(transfer.generated())));
    }

    /**
     * Adds {@code transfer} under its identifier, and returns the identifier.
     *
     * <p>The future fails with {@link EranosException.Transfer} for a transfer that does not build,
     * such as {@link TransferFailure.SameMember}; {@link EranosException.ExpenseGroup} with {@link
     * ExpenseGroupFailure.DuplicateTransfer} for an identifier the group holds, and {@link
     * ExpenseGroupFailure.UnknownMember}; {@link EranosException.Id} for an identifier that is not
     * one.
     *
     * @param transfer the transfer
     * @return a future of the transfer's identifier
     */
    public CompletableFuture<TransferId> addTransferAsync(final Transfer transfer) {
        return Converting.answered(
                cancellation -> handle.addTransferAsync(transfer.generated(), cancellation),
                value -> new TransferId(value));
    }

    /**
     * Replaces the transfer that {@code transfer} names by its identifier, and returns it as it
     * was.
     *
     * @param transfer the transfer
     * @return the transfer as it was
     * @throws EranosException.Transfer as adding one does
     * @throws EranosException.ExpenseGroup with {@link ExpenseGroupFailure.UnknownTransfer} for an
     *     identifier the group does not hold, and as adding one does
     * @throws EranosException.Id for an identifier that is not one
     */
    public Transfer replaceTransfer(final Transfer transfer) throws EranosException {
        return Converting.call(
                () -> Transfer.converted(handle.replaceTransfer(transfer.generated())));
    }

    /**
     * Replaces the transfer that {@code transfer} names by its identifier, and returns it as it
     * was.
     *
     * <p>The future fails with {@link EranosException.Transfer} as adding one does; {@link
     * EranosException.ExpenseGroup} with {@link ExpenseGroupFailure.UnknownTransfer} for an
     * identifier the group does not hold, and as adding one does; {@link EranosException.Id} for an
     * identifier that is not one.
     *
     * @param transfer the transfer
     * @return a future of the transfer as it was
     */
    public CompletableFuture<Transfer> replaceTransferAsync(final Transfer transfer) {
        return Converting.answered(
                cancellation -> handle.replaceTransferAsync(transfer.generated(), cancellation),
                value -> Transfer.converted(value));
    }

    /**
     * Removes the transfer with the identifier {@code id} and returns it.
     *
     * @param id the identifier
     * @return the transfer as it was
     * @throws EranosException.ExpenseGroup with {@link ExpenseGroupFailure.UnknownTransfer}
     * @throws EranosException.Id for an identifier that is not one
     */
    public Transfer removeTransfer(final TransferId id) throws EranosException {
        return Converting.call(() -> Transfer.converted(handle.removeTransfer(id.value())));
    }

    /**
     * Removes the transfer with the identifier {@code id} and returns it.
     *
     * <p>The future fails with {@link EranosException.ExpenseGroup} with {@link
     * ExpenseGroupFailure.UnknownTransfer}; {@link EranosException.Id} for an identifier that is
     * not one.
     *
     * @param id the identifier
     * @return a future of the transfer as it was
     */
    public CompletableFuture<Transfer> removeTransferAsync(final TransferId id) {
        return Converting.answered(
                cancellation -> handle.removeTransferAsync(id.value(), cancellation),
                value -> Transfer.converted(value));
    }

    // The group's totals and its settlements.

    /**
     * The group's totals.
     *
     * @return the totals
     */
    public Summary summary() {
        return Summary.converted(handle.summary());
    }

    /**
     * The group's totals.
     *
     * @return a future of the totals
     */
    public CompletableFuture<Summary> summaryAsync() {
        return Converting.answered(handle::summaryAsync, value -> Summary.converted(value));
    }

    /**
     * The payments that settle every balance by {@code strategy}.
     *
     * @param strategy the strategy
     * @return the payments
     * @throws EranosException.Settlement with {@link SettlementFailure.OutOfMemory} for an exact
     *     plan of more open balances than its table fits
     */
    public SettlementPlan settlement(final SettlementStrategy strategy) throws EranosException {
        return Converting.call(
                () -> SettlementPlan.converted(handle.settlement(strategy.generated())));
    }

    /**
     * The payments that settle every balance by {@code strategy}.
     *
     * <p>The future fails with {@link EranosException.Settlement} with {@link
     * SettlementFailure.OutOfMemory} for an exact plan of more open balances than its table fits.
     *
     * @param strategy the strategy
     * @return a future of the payments
     */
    public CompletableFuture<SettlementPlan> settlementAsync(final SettlementStrategy strategy) {
        return Converting.answered(
                cancellation -> handle.settlementAsync(strategy.generated(), cancellation),
                value -> SettlementPlan.converted(value));
    }

    /**
     * The rates as the generated code takes them: each currency beside its rate into the group
     * currency.
     *
     * @param rates the rates
     * @return the generated rates
     */
    static List<CurrencyRate> rates(final Map<CurrencyCode, ExchangeRate> rates) {
        return rates.entrySet().stream()
                .map(rate -> new CurrencyRate(rate.getKey().code(), rate.getValue().toString()))
                .toList();
    }

    /** A builder of a new group, whose every setter replaces what was set before. */
    public static final class Builder {
        private ExpenseGroupId id;
        private final String name;
        private final CurrencyCode currency;
        private String note;
        private Language language;

        private Builder(final ExpenseGroupId id, final String name, final CurrencyCode currency) {
            this.id = Objects.requireNonNull(id, "id");
            this.name = Objects.requireNonNull(name, "name");
            this.currency = Objects.requireNonNull(currency, "currency");
        }

        /**
         * Sets the identifier.
         *
         * @param id the identifier
         * @return this builder
         */
        public Builder id(final ExpenseGroupId id) {
            this.id = Objects.requireNonNull(id, "id");

            return this;
        }

        /**
         * Sets the note; {@code null} leaves the group without one.
         *
         * @param note the note, or {@code null}
         * @return this builder
         */
        public Builder note(final String note) {
            this.note = note;

            return this;
        }

        /**
         * Sets the language the apps show the group in; {@code null} leaves the group without one.
         *
         * @param language the language, or {@code null}
         * @return this builder
         */
        public Builder language(final Language language) {
            this.language = language;

            return this;
        }

        /**
         * The group.
         *
         * @return the group
         * @throws EranosException.ExpenseGroup with {@link ExpenseGroupFailure.EmptyName} for a
         *     blank name
         * @throws EranosException.Id for an identifier that is not one
         */
        public ExpenseGroup build() throws EranosException {
            final NewExpenseGroup group =
                    new NewExpenseGroup(
                            id.value(),
                            name,
                            currency.code(),
                            note,
                            null == language ? null : language.toString());

            return new ExpenseGroup(Converting.call(() -> new eranos.internal.ExpenseGroup(group)));
        }
    }
}
