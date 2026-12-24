package eranos.examples.quickstart;

import static eranos.examples.Report.check;
import static eranos.examples.Report.names;
import static eranos.examples.Report.printTable;
import static eranos.examples.Report.section;
import static eranos.examples.Report.title;

import eranos.Balance;
import eranos.CalendarDate;
import eranos.Cost;
import eranos.CurrencyCode;
import eranos.EranosException;
import eranos.Expense;
import eranos.ExpenseGroup;
import eranos.ExpenseSplit;
import eranos.Member;
import eranos.MemberId;
import eranos.MemberSummary;
import eranos.Money;
import eranos.Payment;
import eranos.SettlementPlan;
import eranos.SettlementStrategy;
import eranos.Split;
import eranos.Summary;
import eranos.examples.Report.Row;

import java.util.ArrayList;
import java.util.List;

/**
 * A weekend trip in a few lines: three friends, two shared expenses, the totals, and who pays whom.
 * The port of the Rust example {@code quickstart}, which prints the same report.
 */
public final class Main {
    private Main() {}

    /** An expense with who paid it and who shares it, a row of the expenses' table. */
    private record ExpenseRow(String name, String payers, String participants, Money amount)
            implements Row {
        static final List<String> HEADERS = List.of("Expense", "Paid by", "Shared by", "Amount");

        @Override
        public List<String> cells() {
            return List.of(name, payers, participants, amount.toString());
        }
    }

    /** A member's totals, a row of the members' table. */
    private record MemberRow(String name, Money paid, Money consumed, Balance balance)
            implements Row {
        static final List<String> HEADERS = List.of("Member", "Paid", "Consumed", "Balance");

        @Override
        public List<String> cells() {
            return List.of(name, paid.toString(), consumed.toString(), balance.toString());
        }
    }

    /** A payment of the plan, a row of the payments' table. */
    private record PaymentRow(String sender, String receiver, Money amount) implements Row {
        static final List<String> HEADERS = List.of("From", "To", "Amount");

        @Override
        public List<String> cells() {
            return List.of(sender, receiver, amount.toString());
        }
    }

    /**
     * Prints the report of the weekend trip.
     *
     * @param arguments none
     * @throws EranosException if the library refuses a value the example gives it
     */
    public static void main(final String[] arguments) throws EranosException {
        final CurrencyCode euro = CurrencyCode.of("EUR");

        try (ExpenseGroup group = ExpenseGroup.builder("Weekend in Sinaia", euro).build()) {
            title(group.name());
            System.out.print(
                    """
                    Three friends rent a cabin and buy groceries. The group keeps its books in %s, so
                    every total, balance, and payment below is in %s.
                    """
                            .formatted(group.currency(), group.currency()));

            section("1. Members");
            final MemberId ana = group.addMember(Member.builder("Ana").build());
            final MemberId bob = group.addMember(Member.builder("Bob").build());
            final MemberId carol = group.addMember(Member.builder("Carol").build());

            System.out.printf(
                    "%d people joined the group: %s.%n",
                    group.members().size(), names(group, List.of(ana, bob, carol)));

            section("2. Expenses");
            System.out.print(
                    """
                    Each expense records who paid and who shares it. Here everyone shares everything
                    equally.
                    """);

            final CalendarDate friday = CalendarDate.of(2026, 9, 25);
            final Split everyone = new Split.Equal(List.of(ana, bob, carol));

            group.addExpense(
                    Expense.builder(
                                    "Cabin",
                                    new Cost.Local(Money.parse("240.00", euro)),
                                    new Split.Equal(List.of(ana)),
                                    new ExpenseSplit.Whole(everyone),
                                    friday)
                            .build());
            group.addExpense(
                    Expense.builder(
                                    "Groceries",
                                    new Cost.Local(Money.parse("60.00", euro)),
                                    new Split.Equal(List.of(bob)),
                                    new ExpenseSplit.Whole(everyone),
                                    friday)
                            .build());

            final List<ExpenseRow> expenses = new ArrayList<>();

            for (final Expense expense : group.expenses()) {
                expenses.add(
                        new ExpenseRow(
                                expense.name(),
                                names(group, expense.payers().members()),
                                names(group, expense.split().participants()),
                                expense.total()));
            }

            printTable(ExpenseRow.HEADERS, expenses, 3);

            section("3. Who paid and who consumed");
            final Summary summary = group.summary();
            System.out.print(
                    """
                    The group spent %s in total. A member's share of an expense is what they consumed,
                    and their balance is what they paid minus what they consumed.
                    """
                            .formatted(summary.totalSpent()));

            final List<MemberRow> balances = new ArrayList<>();

            for (final Member member : group.members()) {
                final MemberSummary found = summary.member(member.id());
                balances.add(
                        new MemberRow(
                                member.firstName(), found.paid(), found.share(), found.balance()));
            }

            printTable(MemberRow.HEADERS, balances, 1);

            final MemberSummary anaTotals = summary.member(ana);
            System.out.printf(
                    "Ana paid %s but consumed only %s, so the others owe her the difference.%n",
                    anaTotals.paid(), anaTotals.share());

            section("4. Settling up");
            final SettlementPlan settlement = group.settlement(SettlementStrategy.MinimumTransfers);
            System.out.printf(
                    "The fewest payments that bring every balance to zero (%d in total):%n",
                    settlement.payments().size());

            final List<PaymentRow> payments = new ArrayList<>();

            for (final Payment payment : settlement.payments()) {
                payments.add(
                        new PaymentRow(
                                names(group, List.of(payment.sender())),
                                names(group, List.of(payment.receiver())),
                                payment.amount()));
            }

            printTable(PaymentRow.HEADERS, payments, 2);
            System.out.println("Once these payments are made, nobody owes anything.");

            // Everyone's share is 100.00: Ana gets back 140.00 from Bob (40.00) and Carol (100.00).
            check(Money.parse("300.00", euro).equals(summary.totalSpent()));
            check(new Balance.GetsBack(Money.parse("140.00", euro)).equals(anaTotals.balance()));
            check(2 == settlement.payments().size());
        }
    }
}
