package eranos;

import eranos.internal.Eranos;

import java.util.List;
import java.util.Objects;
import java.util.Optional;

/**
 * Something bought for the group: what it cost, who paid, and how it divides.
 *
 * <p>An expense has an identifier from the moment its builder starts: the one given to {@link
 * #builder(ExpenseId, String, Cost, Split, ExpenseSplit, CalendarDate)}, or one that {@link
 * #builder(String, Cost, Split, ExpenseSplit, CalendarDate)} generates, and keeps it through every
 * edit. Its builder starts it without a tip, {@link TipRule#NONE}, and in the built-in category,
 * {@link CategoryId#UNCATEGORISED}. To change an expense, read it from the group, edit it through
 * {@link #toBuilder}, and pass the result to {@link ExpenseGroup#replaceExpense}.
 */
public final class Expense {
    private final ExpenseId id;
    private final String name;
    private final Cost cost;
    private final Split payers;
    private final ExpenseSplit split;
    private final CalendarDate date;
    private final TipRule tip;
    private final TimeOfDay time;
    private final CategoryId category;
    private final String note;

    private Expense(final Builder builder) {
        id = builder.id;
        name = builder.name;
        cost = builder.cost;
        payers = builder.payers;
        split = builder.split;
        date = builder.date;
        tip = builder.tip;
        time = builder.time;
        category = builder.category;
        note = builder.note;
    }

    /**
     * A builder of an expense to add, of {@code cost} on {@code date}, that {@code payers} paid and
     * {@code split} shares, under an identifier generated when it is called; {@link
     * #builder(ExpenseId, String, Cost, Split, ExpenseSplit, CalendarDate)} takes one instead.
     *
     * @param name what was bought
     * @param cost what it cost
     * @param payers who paid the total, amount and tip, and how much each
     * @param split how the amount is shared
     * @param date the day it was bought
     * @return the builder
     */
    public static Builder builder(
            final String name,
            final Cost cost,
            final Split payers,
            final ExpenseSplit split,
            final CalendarDate date) {
        return builder(ExpenseId.generate(), name, cost, payers, split, date);
    }

    /**
     * A builder of an expense to add, of {@code cost} on {@code date}, that {@code payers} paid and
     * {@code split} shares, under the identifier {@code id}, such as the key an app's own store
     * gives it; {@link #builder(String, Cost, Split, ExpenseSplit, CalendarDate)} generates one
     * instead.
     *
     * @param id the identifier
     * @param name what was bought
     * @param cost what it cost
     * @param payers who paid the total, amount and tip, and how much each
     * @param split how the amount is shared
     * @param date the day it was bought
     * @return the builder
     */
    public static Builder builder(
            final ExpenseId id,
            final String name,
            final Cost cost,
            final Split payers,
            final ExpenseSplit split,
            final CalendarDate date) {
        return new Builder(id, name, cost, payers, split, date);
    }

    /**
     * A builder that starts from this expense and keeps its identifier, so the expense it builds
     * can replace this one.
     *
     * @return the builder
     */
    public Builder toBuilder() {
        return new Builder(id, name, cost, payers, split, date)
                .tip(tip)
                .time(time)
                .category(category)
                .note(note);
    }

    /**
     * The expense the generated code holds as {@code expense}.
     *
     * @param expense the generated expense
     * @return the expense
     */
    static Expense converted(final eranos.internal.Expense expense) {
        return new Builder(
                        new ExpenseId(expense.id()),
                        expense.name(),
                        Conversions.converted(expense.cost()),
                        Conversions.converted(expense.payers()),
                        Conversions.converted(expense.split()),
                        CalendarDate.converted(expense.date()))
                .tip(TipRule.converted(expense.tip()))
                .time(null == expense.time() ? null : TimeOfDay.converted(expense.time()))
                .category(new CategoryId(expense.category()))
                .note(expense.note())
                .build();
    }

    /**
     * The expense as the generated code holds it.
     *
     * @return the generated expense
     */
    eranos.internal.Expense generated() {
        return new eranos.internal.Expense(
                id.value(),
                name,
                Conversions.generated(cost),
                Conversions.generated(payers),
                Conversions.generated(split),
                date.generated(),
                tip.generated(),
                null == time ? null : time.generated(),
                category.value(),
                note);
    }

    /**
     * The identifier.
     *
     * @return the identifier
     */
    public ExpenseId id() {
        return id;
    }

    /**
     * What was bought.
     *
     * @return the name
     */
    public String name() {
        return name;
    }

    /**
     * What it cost.
     *
     * @return the cost
     */
    public Cost cost() {
        return cost;
    }

    /**
     * The total, amount and tip, in the expense's own currency: what its payers paid.
     *
     * @return the total
     * @throws EranosException.Expense as {@link #tipAmount} does, and {@link EranosException.Money}
     *     with {@link MoneyFailure.Overflow} for a total out of range
     */
    public Money total() throws EranosException {
        return Converting.call(() -> Money.converted(Eranos.expenseTotal(generated())));
    }

    /**
     * Who paid the total, amount and tip, and how much each.
     *
     * @return the payers
     */
    public Split payers() {
        return payers;
    }

    /**
     * How the amount is shared.
     *
     * @return the split
     */
    public ExpenseSplit split() {
        return split;
    }

    /**
     * The day it was bought.
     *
     * @return the date
     */
    public CalendarDate date() {
        return date;
    }

    /**
     * The tip on top of the amount.
     *
     * @return the tip: {@link TipRule#NONE} for an expense without one
     */
    public TipRule tip() {
        return tip;
    }

    /**
     * The tip, in the expense's own currency.
     *
     * @return the tip
     * @throws EranosException.Expense with {@link ExpenseFailure.CurrencyMismatch} for a fixed tip
     *     in another currency, and {@link ExpenseFailure.NegativeTip} for a fixed tip below zero
     */
    public Money tipAmount() throws EranosException {
        return Converting.call(() -> Money.converted(Eranos.expenseTipAmount(generated())));
    }

    /**
     * The time of day it was bought.
     *
     * @return the time, if the expense has one
     */
    public Optional<TimeOfDay> time() {
        return Optional.ofNullable(time);
    }

    /**
     * The category.
     *
     * @return the category: the built-in one's, {@link CategoryId#UNCATEGORISED}, until the expense
     *     is given another
     */
    public CategoryId category() {
        return category;
    }

    /**
     * A note on it.
     *
     * @return the note, if the expense has one
     */
    public Optional<String> note() {
        return Optional.ofNullable(note);
    }

    /**
     * Every member the expense involves, as a payer or a participant, in identifier order.
     *
     * @return the members
     * @throws EranosException.Id for a member whose identifier is not one, and the failures of an
     *     item that does not build
     */
    public List<MemberId> members() throws EranosException {
        return Converting.call(
                () -> Eranos.expenseMembers(generated()).stream().map(MemberId::new).toList());
    }

    @Override
    public boolean equals(final Object other) {
        return other instanceof final Expense expense
                && id.equals(expense.id)
                && name.equals(expense.name)
                && cost.equals(expense.cost)
                && payers.equals(expense.payers)
                && split.equals(expense.split)
                && date.equals(expense.date)
                && tip.equals(expense.tip)
                && Objects.equals(time, expense.time)
                && category.equals(expense.category)
                && Objects.equals(note, expense.note);
    }

    @Override
    public int hashCode() {
        return Objects.hash(id, name, cost, payers, split, date, tip, time, category, note);
    }

    @Override
    public String toString() {
        return "Expense[id="
                + id
                + ", name="
                + name
                + ", cost="
                + cost
                + ", payers="
                + payers
                + ", split="
                + split
                + ", date="
                + date
                + ", tip="
                + tip
                + ", time="
                + time
                + ", category="
                + category
                + ", note="
                + note
                + "]";
    }

    /** A builder of an expense, whose every setter replaces what was set before. */
    public static final class Builder {
        private ExpenseId id;
        private String name;
        private Cost cost;
        private Split payers;
        private ExpenseSplit split;
        private CalendarDate date;
        private TipRule tip = TipRule.NONE;
        private TimeOfDay time;
        private CategoryId category = CategoryId.UNCATEGORISED;
        private String note;

        private Builder(
                final ExpenseId id,
                final String name,
                final Cost cost,
                final Split payers,
                final ExpenseSplit split,
                final CalendarDate date) {
            id(id).name(name).cost(cost).payers(payers).split(split).date(date);
        }

        /**
         * Sets the identifier.
         *
         * @param id the identifier
         * @return this builder
         */
        public Builder id(final ExpenseId id) {
            this.id = Objects.requireNonNull(id, "id");

            return this;
        }

        /**
         * Sets what was bought.
         *
         * @param name the name
         * @return this builder
         */
        public Builder name(final String name) {
            this.name = Objects.requireNonNull(name, "name");

            return this;
        }

        /**
         * Sets what it cost.
         *
         * @param cost the cost
         * @return this builder
         */
        public Builder cost(final Cost cost) {
            this.cost = Objects.requireNonNull(cost, "cost");

            return this;
        }

        /**
         * Sets who paid the total, amount and tip, and how much each.
         *
         * @param payers the payers
         * @return this builder
         */
        public Builder payers(final Split payers) {
            this.payers = Objects.requireNonNull(payers, "payers");

            return this;
        }

        /**
         * Sets how the amount is shared.
         *
         * @param split the split
         * @return this builder
         */
        public Builder split(final ExpenseSplit split) {
            this.split = Objects.requireNonNull(split, "split");

            return this;
        }

        /**
         * Sets the day it was bought.
         *
         * @param date the date
         * @return this builder
         */
        public Builder date(final CalendarDate date) {
            this.date = Objects.requireNonNull(date, "date");

            return this;
        }

        /**
         * Sets the tip; {@link TipRule#NONE}, which the builder starts at, leaves the expense
         * without one.
         *
         * @param tip the tip
         * @return this builder
         */
        public Builder tip(final TipRule tip) {
            this.tip = Objects.requireNonNull(tip, "tip");

            return this;
        }

        /**
         * Sets the time of day it was bought; {@code null} leaves the expense without one.
         *
         * @param time the time, or {@code null}
         * @return this builder
         */
        public Builder time(final TimeOfDay time) {
            this.time = time;

            return this;
        }

        /**
         * Sets the category; {@link CategoryId#UNCATEGORISED}, which the builder starts at, leaves
         * the expense in the built-in one.
         *
         * @param category the category
         * @return this builder
         */
        public Builder category(final CategoryId category) {
            this.category = Objects.requireNonNull(category, "category");

            return this;
        }

        /**
         * Sets the note; {@code null} leaves the expense without one.
         *
         * @param note the note, or {@code null}
         * @return this builder
         */
        public Builder note(final String note) {
            this.note = note;

            return this;
        }

        /**
         * The expense; the group checks it when it is added or replaces another.
         *
         * @return the expense
         */
        public Expense build() {
            return new Expense(this);
        }
    }
}
