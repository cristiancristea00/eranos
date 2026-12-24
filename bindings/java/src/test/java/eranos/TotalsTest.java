// The totals. A summary, a balance, a share, or a settlement that converted with an amount changed
// or dropped would show an app other totals than the group holds; one that printed on its own
// would show it other words than the library's.

package eranos;

import static org.junit.jupiter.api.Assertions.assertEquals;

import org.junit.jupiter.api.Test;

import java.util.List;
import java.util.Optional;

/** The summary, the balances, the shares of an expense, and the settlements. */
final class TotalsTest {
    /** A summary that converted with a total changed or dropped would show other totals. */
    @Test
    void theSummaryHoldsTheGroupsTotals() throws EranosException {
        final Flat flat = new Flat();
        final Summary summary = flat.group.summary();

        assertEquals(flat.euros(3_000), summary.totalSpent());
        assertEquals(
                List.of(
                        new MemberSummary(
                                flat.ana,
                                flat.euros(3_000),
                                flat.euros(1_500),
                                flat.euros(0),
                                flat.euros(1_000),
                                flat.euros(500),
                                new Balance.GetsBack(flat.euros(500))),
                        new MemberSummary(
                                flat.bob,
                                flat.euros(0),
                                flat.euros(1_500),
                                flat.euros(1_000),
                                flat.euros(0),
                                flat.euros(-500),
                                new Balance.Owes(flat.euros(500)))),
                summary.members());
        assertEquals(
                List.of(flat.food),
                summary.categoryTotals().stream().map(CategoryTotal::category).toList());
        assertEquals(
                List.of(flat.euros(3_000)),
                summary.categoryTotals().stream().map(CategoryTotal::total).toList());

        final MemberCategoryTotals anaTotals = summary.memberCategoryTotals().get(0);
        assertEquals(flat.ana, anaTotals.member());
        assertEquals(
                List.of(flat.euros(1_500)),
                anaTotals.totals().stream().map(CategoryTotal::total).toList());
        assertEquals(summary, flat.group.summary());
        assertEquals(summary.members().get(0), summary.member(flat.ana));

        final MemberId stranger = new MemberId("nobody");
        final Money zero = flat.euros(0);

        assertEquals(
                new MemberSummary(stranger, zero, zero, zero, zero, zero, new Balance.Settled()),
                summary.member(stranger));
        assertEquals(flat.euros(3_000), summary.categoryTotal(flat.food));
        assertEquals(zero, summary.categoryTotal(CategoryId.UNCATEGORISED));
        assertEquals(flat.euros(1_500), summary.memberCategoryTotal(flat.ana, flat.food));
        assertEquals(zero, summary.memberCategoryTotal(flat.ana, CategoryId.UNCATEGORISED));
        assertEquals(zero, summary.memberCategoryTotal(stranger, flat.food));
    }

    /**
     * A balance that printed on its own, or converted to another kind, would tell a member they owe
     * what they are owed.
     */
    @Test
    void aBalancePrintsAsTheLibraryWritesIt() throws EranosException {
        final Flat flat = new Flat();
        final Balance owes = new Balance.Owes(flat.euros(1_200));
        final Balance getsBack = new Balance.GetsBack(flat.euros(1_200));

        assertEquals("owes 12.00 EUR", owes.toString());
        assertEquals("settled", new Balance.Settled().toString());
        assertEquals("gets back 12.00 EUR", getsBack.toString());

        for (final Balance balance : List.of(owes, new Balance.Settled(), getsBack)) {
            assertEquals(balance, Conversions.converted(Conversions.generated(balance)));
        }
    }

    /**
     * An expense's shares or a settlement that converted with an amount changed would tell members
     * to pay what they do not owe.
     */
    @Test
    void sharesAndSettlementsHoldTheGroupsAmounts() throws EranosException {
        final Flat flat = new Flat();
        assertEquals(
                Optional.of(
                        new ExpenseShares(
                                List.of(
                                        new MemberShare(
                                                flat.ana, flat.euros(3_000), flat.euros(1_500)),
                                        new MemberShare(
                                                flat.bob, flat.euros(0), flat.euros(1_500))),
                                flat.euros(3_000),
                                flat.euros(0))),
                flat.group.expenseShares(flat.dinner));
        assertEquals(
                List.of(
                        SettlementStrategy.Adaptive,
                        SettlementStrategy.MinimumTransfers,
                        SettlementStrategy.Greedy,
                        SettlementStrategy.Direct),
                List.of(SettlementStrategy.values()));

        for (final SettlementStrategy strategy : SettlementStrategy.values()) {
            // Two balances are within the adaptive strategy's limit, so its plan is the minimum
            // one's, and the settlement names that strategy.
            final SettlementStrategy computedBy =
                    SettlementStrategy.Adaptive == strategy
                            ? SettlementStrategy.MinimumTransfers
                            : strategy;
            assertEquals(
                    new SettlementPlan(
                            List.of(new Payment(flat.bob, flat.ana, flat.euros(500))), computedBy),
                    flat.group.settlement(strategy));
            assertEquals(strategy, SettlementStrategy.converted(strategy.generated()));
        }

        final Payment payment = flat.group.settlement(SettlementStrategy.Greedy).payments().get(0);
        final Transfer repayment = Transfer.builder(payment, flat.day).note("Settled").build();

        assertEquals(
                Transfer.builder(
                                repayment.id(),
                                flat.bob,
                                flat.ana,
                                new Cost.Local(flat.euros(500)),
                                flat.day)
                        .note("Settled")
                        .build(),
                repayment);
        assertEquals(
                repayment,
                Transfer.builder(repayment.id(), payment, flat.day).note("Settled").build());
    }
}
