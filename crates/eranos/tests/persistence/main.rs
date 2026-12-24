//! The serialised form of a group (feature `serde`). The apps persist and
//! sync groups in this form, so a round trip must be the identity, the JSON
//! shape is pinned (renaming a field breaks every stored group), and a
//! tampered or corrupted file must be refused rather than loaded into an
//! inconsistent group.
#![forbid(unsafe_code)]
#![cfg(feature = "serde")]
#![expect(
    clippy::unwrap_used,
    reason = "a failing test helper panics to report the failure, as clippy.toml allows inside test functions"
)]

mod refusals;
mod replay;
mod round_trips;
mod saved_group;
mod shape;

use eranos::{
    CalendarDate, Category, CurrencyCode, Discount, DiscountScope, Email, ExchangeRate, Expense,
    ExpenseGroup, ExpenseItem, Iban, Language, Member, MemberAmount, MemberId, MemberParts,
    MemberPercentage, Money, Parts, PaymentAccount, Percentage, PhoneNumber, Quantity, Split,
    TimeOfDay, TipDistribution, TipRule, Transfer, Username,
};
use serde_json::Value;

fn eur(text: &str) -> Money {
    Money::parse(text, CurrencyCode::EUR).unwrap()
}

fn day() -> CalendarDate {
    CalendarDate::new(2026, 9, 23).unwrap()
}

/// The group of `trip`, with Ana, who gives every member detail, and Carol,
/// who is archived.
struct Trip {
    group: ExpenseGroup,
    ana: MemberId,
    carol: MemberId,
}

/// A group using every serialised feature, and the two members the tests
/// look up.
fn trip() -> Trip {
    let mut group = ExpenseGroup::builder("Lisbon", CurrencyCode::EUR)
        .note("Autumn trip")
        .language(Language::parse("pt-PT").unwrap())
        .build()
        .unwrap();
    let ana = group
        .add_member(
            Member::builder("Ana")
                .last_name("Popescu")
                .email(Email::parse("ana@example.com").unwrap())
                .phone(PhoneNumber::parse("+40712345678").unwrap())
                .account(
                    PaymentAccount::new("ING", Iban::parse("RO49AAAA1B31007593840000").unwrap())
                        .unwrap(),
                )
                .account(PaymentAccount::new("Revolut", Username::new("@ana").unwrap()).unwrap())
                .build()
                .unwrap(),
        )
        .unwrap();
    let bob = group
        .add_member(Member::builder("Bob").build().unwrap())
        .unwrap();
    let carol = group
        .add_member(Member::builder("Carol").build().unwrap())
        .unwrap();
    let food = group.add_category(Category::new("Food").unwrap()).unwrap();

    let bill = Expense::builder(
        "Bill",
        eur("19.50"),
        bob,
        [
            ExpenseItem::builder("Bacalhau", eur("12.00"), [ana])
                .build()
                .unwrap(),
            // 1.5 l of wine at 6.00 a litre, 1.00 off each litre.
            ExpenseItem::builder(
                "Wine",
                eur("6.00"),
                Split::parts([
                    MemberParts::new(ana, Parts::ONE),
                    MemberParts::new(bob, Parts::parse("1.5").unwrap()),
                ]),
            )
            .quantity(Quantity::parse("1.5").unwrap())
            .discount(Discount::fixed(eur("1.00")).scoped(DiscountScope::Unit))
            .build()
            .unwrap(),
        ],
        day(),
    )
    .note("Tasca")
    .time(TimeOfDay::new(20, 30).unwrap())
    .category(food)
    .tip(
        TipRule::percentage(Percentage::parse("12.5").unwrap()).distributed(TipDistribution::Equal),
    )
    .build()
    .unwrap();

    group.add_expense(bill).unwrap();

    let tram = Expense::builder(
        "Tram",
        Money::parse("30.00", CurrencyCode::RON)
            .unwrap()
            .at(ExchangeRate::parse("0.2011").unwrap()),
        Split::amounts([
            MemberAmount::new(ana, Money::parse("20.00", CurrencyCode::RON).unwrap()),
            MemberAmount::new(carol, Money::parse("10.00", CurrencyCode::RON).unwrap()),
        ]),
        Split::percentages([
            MemberPercentage::new(ana, Percentage::parse("50").unwrap()),
            MemberPercentage::new(carol, Percentage::parse("50").unwrap()),
        ]),
        day(),
    )
    .build()
    .unwrap();
    group.add_expense(tram).unwrap();
    group
        .add_transfer(
            Transfer::builder(ana, bob, eur("5.00"), day())
                .note("Wine")
                .build()
                .unwrap(),
        )
        .unwrap();
    group.archive_member(carol).unwrap();

    Trip { group, ana, carol }
}

fn json_of(group: &ExpenseGroup) -> Value {
    serde_json::to_value(group).unwrap()
}
