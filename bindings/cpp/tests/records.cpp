// The test of the records and the alternatives: each compares every field.

#include "eranos.hpp"
#include "support.hpp"
#include "tests.hpp"

namespace eranos::tests {

/// A record or an alternative whose comparison left a field out would merge two entries an app holds apart.
void everyRecordAndAlternativeEqualsItsTwinAndDiffersFromAnother(Check &check) noexcept {
    auto const euro{CurrencyCode::of("EUR").value()};
    MemberId const ana{"0199a000-0000-7000-8000-000000000001"};
    MemberId const bob{"0199a000-0000-7000-8000-000000000002"};
    CategoryId const food{"0199a000-0000-7000-8000-000000000003"};
    Money const one{100, euro};
    Money const two{200, euro};
    auto const day{CalendarDate::of(2026, 9, 23).value()};

    checkValue(check, MemberParts(ana, Parts{100}), MemberParts(ana, Parts{100}), MemberParts(ana, Parts{50}), "member parts");
    checkValue(check, MemberPercentage(ana, Percentage{5'000}), MemberPercentage(ana, Percentage{5'000}), MemberPercentage(bob, Percentage{5'000}),
               "member percentages");
    checkValue(check, MemberAmount(ana, one), MemberAmount(ana, one), MemberAmount(bob, one), "member amounts");
    checkValue(check, EqualSplit{{ana}}, EqualSplit{{ana}}, EqualSplit{{ana, bob}}, "equal splits");
    checkValue(check, PartsSplit{{MemberParts(ana, Parts{100})}}, PartsSplit{{MemberParts(ana, Parts{100})}}, PartsSplit{{}}, "parts splits");
    checkValue(check, PercentagesSplit{{MemberPercentage(ana, Percentage{10'000})}}, PercentagesSplit{{MemberPercentage(ana, Percentage{10'000})}},
               PercentagesSplit{{}}, "percentage splits");
    checkValue(check, AmountsSplit{{MemberAmount(ana, one)}}, AmountsSplit{{MemberAmount(ana, one)}}, AmountsSplit{{MemberAmount(ana, two)}},
               "amounts");

    ExpenseItem const pizza{"Pizza", one, EqualSplit{{ana, bob}}};
    auto twoPizzas{pizza};
    twoPizzas.quantity = Quantity{20'000};
    checkValue(check, pizza, ExpenseItem("Pizza", one, EqualSplit{{ana, bob}}), twoPizzas, "items compare by quantity too");

    auto discountedPizza{pizza};
    discountedPizza.discount = Discount(PercentageDiscountValue{Percentage{1'000}});
    checkValue(check, pizza, ExpenseItem("Pizza", one, EqualSplit{{ana, bob}}), discountedPizza, "items compare by discount too");
    checkValue(check, PercentageDiscountValue{Percentage{1'000}}, PercentageDiscountValue{Percentage{1'000}},
               PercentageDiscountValue{Percentage{500}}, "percentage discounts");
    checkValue(check, FixedDiscountValue{one}, FixedDiscountValue{one}, FixedDiscountValue{two}, "fixed discounts");

    Discount const offTheLine{FixedDiscountValue{one}};
    auto offEachUnit{offTheLine};
    offEachUnit.scope = DiscountScope::UNIT;
    checkValue(check, offTheLine, Discount(FixedDiscountValue{one}), offEachUnit, "discounts compare by scope too");
    checkValue(check, PercentageTipValue{Percentage{1'000}}, PercentageTipValue{Percentage{1'000}}, PercentageTipValue{Percentage{500}},
               "percentage tips");
    checkValue(check, FixedTipValue{one}, FixedTipValue{one}, FixedTipValue{two}, "fixed tips");

    TipRule const tip{FixedTipValue{one}, TipDistribution::EQUAL};
    checkValue(check, tip, TipRule(FixedTipValue{one}, TipDistribution::EQUAL), TipRule(FixedTipValue{one}, TipDistribution::PROPORTIONAL), "tips");
    checkValue(check, LocalCost{one}, LocalCost{one}, LocalCost{two}, "local costs");

    auto const rate{ExchangeRate::parse("0.2").value()};
    checkValue(check, ConvertedCost{.amount = one, .rate = rate}, ConvertedCost{.amount = one, .rate = rate},
               ConvertedCost{.amount = one, .rate = ExchangeRate::parse("0.3").value()}, "converted costs");
    checkValue(check, WholeExpenseSplit{EqualSplit{{ana}}}, WholeExpenseSplit{EqualSplit{{ana}}}, WholeExpenseSplit{EqualSplit{{bob}}},
               "whole splits");
    checkValue(check, ItemisedExpenseSplit{{pizza}}, ItemisedExpenseSplit{{pizza}}, ItemisedExpenseSplit{{twoPizzas}}, "itemised splits");

    ExpenseId const dinnerId{"0199a000-0000-7000-8000-000000000004"};
    Expense const dinner{dinnerId, "Dinner", LocalCost{two}, EqualSplit{{ana}}, WholeExpenseSplit{EqualSplit{{ana, bob}}}, day};

    auto described{dinner};
    described.note = "At the corner";
    checkValue(check, dinner, Expense(dinnerId, "Dinner", LocalCost{two}, EqualSplit{{ana}}, WholeExpenseSplit{EqualSplit{{ana, bob}}}, day),
               described, "expenses compare by note too");
    checkValue(check, dinner, Expense(dinnerId, "Dinner", LocalCost{two}, EqualSplit{{ana}}, WholeExpenseSplit{EqualSplit{{ana, bob}}}, day),
               Expense("Dinner", LocalCost{two}, EqualSplit{{ana}}, WholeExpenseSplit{EqualSplit{{ana, bob}}}, day),
               "expenses compare by identifier too");

    TransferId const repaymentId{"0199a000-0000-7000-8000-000000000005"};
    Transfer const repayment{repaymentId, bob, ana, LocalCost{one}, day};

    auto noted{repayment};
    noted.note = "Cash";
    checkValue(check, repayment, Transfer(repaymentId, bob, ana, LocalCost{one}, day), noted, "transfers compare by note too");
    checkValue(check, repayment, Transfer(repaymentId, bob, ana, LocalCost{one}, day), Transfer(bob, ana, LocalCost{one}, day),
               "transfers compare by identifier too");

    auto const iban{Iban::parse("RO49AAAA1B31007593840000").value()};
    checkValue(check, IbanPaymentAccountDetails{iban}, IbanPaymentAccountDetails{iban},
               IbanPaymentAccountDetails{Iban::parse("GB82WEST12345698765432").value()}, "IBAN details");

    auto const username{Username::parse("ana.pays").value()};
    checkValue(check, UsernamePaymentAccountDetails{username}, UsernamePaymentAccountDetails{username},
               UsernamePaymentAccountDetails{Username::parse("bob.pays").value()}, "username details");
    checkValue(check, PaymentAccount("Bank", IbanPaymentAccountDetails{iban}), PaymentAccount("Bank", IbanPaymentAccountDetails{iban}),
               PaymentAccount("App", UsernamePaymentAccountDetails{username}), "accounts");

    Member const member{ana, "Ana"};
    auto withLastName{member};
    withLastName.lastName = "Pop";
    checkValue(check, member, Member(ana, "Ana"), withLastName, "members compare by last name too");
    checkValue(check, member, Member(ana, "Ana"), Member("Ana"), "members compare by identifier too");
    checkValue(check, Category(food, "Food"), Category(food, "Food"), Category(food, "Lodging"), "categories");
    checkValue(check, Category(food, "Food"), Category(food, "Food"), Category("Food"), "categories compare by identifier too");
    checkValue(check, OwesBalance{one}, OwesBalance{one}, OwesBalance{two}, "balances a member owes");
    check.that(SettledBalance{} == SettledBalance{} && !(SettledBalance{} != SettledBalance{}), "settled balances are all equal");
    checkValue(check, GetsBackBalance{one}, GetsBackBalance{one}, GetsBackBalance{two}, "balances owed to a member");

    MemberSummary const summary{ana, two, one, one, one, one, GetsBackBalance{one}};
    checkValue(check, summary, MemberSummary(ana, two, one, one, one, one, GetsBackBalance{one}),
               MemberSummary(ana, two, one, one, one, one, OwesBalance{one}), "member summaries compare by balance too");

    CategoryTotal const total{food, one};
    checkValue(check, total, CategoryTotal(food, one), CategoryTotal(food, two), "category totals");
    checkValue(check, MemberCategoryTotals(ana, {total}), MemberCategoryTotals(ana, {total}), MemberCategoryTotals(ana, {}),
               "member category totals");
    checkValue(check, Summary(two, {summary}, {total}, {}), Summary(two, {summary}, {total}, {}), Summary(two, {summary}, {}, {}), "summaries");

    MemberShare const share{ana, two, one};
    checkValue(check, share, MemberShare(ana, two, one), MemberShare(ana, one, one), "member shares");
    checkValue(check, ExpenseShares({share}, two, one), ExpenseShares({share}, two, one), ExpenseShares({share}, two, two), "expense shares");

    Payment const payment{bob, ana, one};
    checkValue(check, payment, Payment(bob, ana, one), Payment(ana, bob, one), "payments compare by direction");
    checkValue(check, SettlementPlan({payment}, SettlementStrategy::GREEDY), SettlementPlan({payment}, SettlementStrategy::GREEDY),
               SettlementPlan({payment}, SettlementStrategy::DIRECT), "settlements compare by strategy too");
    checkValue(check, CurrencyRate(euro, rate), CurrencyRate(euro, rate), CurrencyRate(CurrencyCode::of("RON").value(), rate), "currency rates");
}

} // namespace eranos::tests
