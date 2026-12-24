//! Transfers record repayments between members and move their balances.
//! These tests keep impossible transfers out (to oneself, of nothing, or of
//! a negative amount), keep optional details absent rather than blank, keep
//! a transfer's identifier, given or generated, through every edit, and keep
//! transfers edited through `to_builder` or recorded from a settlement's
//! payment identical to ones built by hand.

use eranos_ledger::{Change, Ledger, MemberPair, Posting};
use eranos_money::CurrencyCode;
use eranos_settlement::SettlementStrategy;

use super::*;

// Three members, in identifier order.

/// Ana, a member.
fn ana() -> MemberId {
    MemberId::new("ana").unwrap()
}

/// Bob, a member.
fn bob() -> MemberId {
    MemberId::new("bob").unwrap()
}

/// Carol, a member.
fn carol() -> MemberId {
    MemberId::new("carol").unwrap()
}

fn euros(minor_units: i64) -> Money {
    Money::from_minor_units(minor_units, CurrencyCode::EUR)
}

fn september_24() -> CalendarDate {
    CalendarDate::new(2026, 9, 24).unwrap()
}

/// Bob repays Ana 30.00 on 24 September 2026.
fn repayment() -> TransferBuilder {
    Transfer::builder(bob(), ana(), euros(3_000), september_24())
}

/// The repayment with every optional field set, converted at 1 EUR =
/// 4.9765 RON.
fn full_repayment() -> Transfer {
    repayment()
        .cost(euros(3_000).at(ExchangeRate::parse("4.9765").unwrap()))
        .time(TimeOfDay::new(9, 15).unwrap())
        .note("Dinner")
        .build()
        .unwrap()
}

/// A repayment would be recorded in the wrong direction, or gain details
/// nobody entered.
#[test]
fn a_transfer_keeps_its_fields_and_defaults() {
    let transfer = repayment().build().unwrap();
    // Required fields; a plain amount is a local cost, at a rate of 1.
    assert_eq!(transfer.sender(), bob());
    assert_eq!(transfer.receiver(), ana());
    assert_eq!(transfer.amount(), euros(3_000));
    assert_eq!(transfer.cost(), Cost::from(euros(3_000)));
    assert_eq!(transfer.date(), september_24());
    assert_eq!(transfer.exchange_rate(), ExchangeRate::ONE);
    // Optional fields are absent.
    assert_eq!(transfer.time(), None);
    assert_eq!(transfer.note(), None);
}

/// A member paying themselves would be recorded as a repayment that moves
/// no money.
#[test]
fn a_transfer_to_oneself_is_rejected() {
    // Same sender and recipient.
    assert_eq!(
        Transfer::builder(ana(), ana(), euros(3_000), september_24()).build(),
        Err(TransferError::SameMember)
    );
    // The members are checked before the amount.
    assert_eq!(
        Transfer::builder(ana(), ana(), euros(0), september_24()).build(),
        Err(TransferError::SameMember)
    );
}

/// A repayment of nothing, or a negative one that reverses the debt, would
/// be accepted.
#[test]
fn a_non_positive_amount_is_rejected() {
    // Zero and negative amounts.
    for amount in [euros(0), euros(-3_000)] {
        assert_eq!(
            repayment().cost(amount).build(),
            Err(TransferError::NonPositiveAmount)
        );
    }
    // The smallest positive amount.
    assert!(repayment().cost(euros(1)).build().is_ok());
}

/// A note left blank would be stored as an empty string and shown as an
/// empty line.
#[test]
fn the_note_is_trimmed_and_blank_clears_it() {
    // Surrounding whitespace.
    let transfer = repayment().note("  Dinner \n").build().unwrap();
    assert_eq!(transfer.note(), Some("Dinner"));
    // Blank text is no note.
    let blank_note_transfer = repayment().note("   ").build().unwrap();
    assert_eq!(blank_note_transfer.note(), None);
    // Blank text clears a note set before.
    let cleared_note_transfer = full_repayment().to_builder().note("").build().unwrap();
    assert_eq!(cleared_note_transfer.note(), None);
}

/// An app could remove a note only by passing blank text, or a note set
/// before the clear, or after it, would end up otherwise than the last call
/// says.
#[test]
fn clearing_the_note_removes_it_and_the_last_call_wins() {
    let cleared = full_repayment().to_builder().clear_note().build().unwrap();
    assert_eq!(cleared.note(), None);
    let set_after = repayment().clear_note().note("Dinner").build().unwrap();
    assert_eq!(set_after.note(), Some("Dinner"));
    let cleared_after = repayment().note("Dinner").clear_note().build().unwrap();
    assert_eq!(cleared_after.note(), None);
}

/// A time could not be added, or not removed once added.
#[test]
fn the_time_is_set_and_cleared_with_none() {
    // Set.
    let transfer = full_repayment();
    assert_eq!(transfer.time(), Some(TimeOfDay::new(9, 15).unwrap()));
    // Cleared.
    let untimed_transfer = transfer.to_builder().time(None).build().unwrap();
    assert_eq!(untimed_transfer.time(), None);
}

/// Correcting a repayment's amount would keep a rate the new cost does not
/// have, or drop the rate of a corrected conversion.
#[test]
fn a_replaced_cost_brings_its_own_rate() {
    let transfer = full_repayment();
    let rate = ExchangeRate::parse("4.9765").unwrap();
    assert_eq!(transfer.cost(), euros(3_000).at(rate));
    assert_eq!(transfer.exchange_rate(), rate);
    // A plain amount makes the cost local.
    let local_transfer = transfer.to_builder().cost(euros(1_000)).build().unwrap();
    assert_eq!(local_transfer.cost(), Cost::from(euros(1_000)));
    // A corrected conversion keeps its rate.
    let corrected_transfer = transfer
        .to_builder()
        .cost(transfer.cost().with_amount(euros(1_000)))
        .build()
        .unwrap();
    assert_eq!(corrected_transfer.cost(), euros(1_000).at(rate));
}

/// Editing a repayment would silently drop fields that were not edited.
#[test]
fn to_builder_rebuilds_an_equal_transfer() {
    // Every optional field set.
    let transfer = full_repayment();
    assert_eq!(transfer.to_builder().build().unwrap(), transfer);
    // No optional field set.
    let minimal_transfer = repayment().build().unwrap();
    assert_eq!(
        minimal_transfer.to_builder().build().unwrap(),
        minimal_transfer
    );
}

/// Editing a repayment's members, amount, or date would be lost or skip
/// validation.
#[test]
fn builder_setters_replace_each_field() {
    // Members, amount, and date replaced.
    let september_25 = CalendarDate::new(2026, 9, 25).unwrap();
    let transfer = full_repayment()
        .to_builder()
        .sender(carol())
        .receiver(bob())
        .cost(euros(1_000))
        .date(september_25)
        .build()
        .unwrap();
    assert_eq!(transfer.sender(), carol());
    assert_eq!(transfer.receiver(), bob());
    assert_eq!(transfer.amount(), euros(1_000));
    assert_eq!(transfer.date(), september_25);
    // The other fields are kept.
    assert_eq!(transfer.note(), Some("Dinner"));
    // Replaced fields are validated again.
    assert_eq!(
        full_repayment().to_builder().receiver(bob()).build(),
        Err(TransferError::SameMember)
    );
}

/// Repayments proposed by the settlement planner would differ from the same
/// repayments entered by hand, two recordings of one payment would be one
/// entry, or a recorded payment could not take an identifier or a note.
#[test]
fn a_payment_becomes_the_transfer_that_records_it() {
    // A transfer from Ana to Bob leaves Bob owing her 30.00, which the
    // settlement has him pay back.
    let sent = Posting::Transfer {
        members: MemberPair {
            from: ana(),
            to: bob(),
        },
        amount: 3_000,
    };
    let mut ledger = Ledger::new(CurrencyCode::EUR);
    ledger.apply(&Change::Add(sent)).unwrap();
    let settlement = eranos_settlement::settle(SettlementStrategy::Greedy, &ledger).unwrap();
    let payment = &settlement.payments()[0];
    // Same fields, no optional details, and an identifier of its own.
    let transfer = Transfer::builder_from_payment(payment, september_24())
        .build()
        .unwrap();
    assert_eq!(transfer, repayment().id(transfer.id()).build().unwrap());
    assert_ne!(
        Transfer::builder_from_payment(payment, september_24())
            .build()
            .unwrap()
            .id(),
        transfer.id()
    );
    // An identifier given and the optional fields are set as on any
    // transfer.
    let id = TransferId::new("settled-1").unwrap();
    let noted = Transfer::builder_from_payment_with_id(id, payment, september_24())
        .note("Dinner")
        .build()
        .unwrap();
    assert_eq!(noted, repayment().id(id).note("Dinner").build().unwrap());
}

/// A transfer in the group currency would be counted at another amount, or
/// a foreign one without its rate.
#[test]
fn a_transfer_converts_into_the_group_currency() {
    // In the group currency, the amount is taken as is.
    assert_eq!(
        resolve_transfer(&repayment().build().unwrap(), CurrencyCode::EUR),
        Ok(3_000)
    );
    // In a foreign currency, the rate converts it.
    let cash = repayment()
        .cost(
            Money::from_minor_units(10_000, CurrencyCode::RON)
                .at(ExchangeRate::parse("0.2011").unwrap()),
        )
        .build()
        .unwrap();
    assert_eq!(resolve_transfer(&cash, CurrencyCode::EUR), Ok(2_011));
}

/// A currency change converts each transfer at its new rate before the
/// transfer takes it, so converting at a rate must give what the transfer at
/// that rate gives.
#[test]
fn converting_at_a_rate_converts_the_transfer_at_that_rate() {
    let rate = ExchangeRate::parse("0.2011").unwrap();
    let local = repayment()
        .cost(Money::from_minor_units(10_000, CurrencyCode::RON))
        .build()
        .unwrap();
    let mut converted = local.clone();
    rerate(&mut converted, Some(rate));
    assert_eq!(
        resolve_transfer_at(&local, Some(rate), CurrencyCode::EUR),
        resolve_transfer(&converted, CurrencyCode::EUR)
    );
    assert_eq!(
        resolve_transfer_at(&converted, None, CurrencyCode::RON),
        resolve_transfer(&local, CurrencyCode::RON)
    );
}

/// Two transfers would share an identifier, or an edited transfer would
/// become another entry.
#[test]
fn a_transfer_keeps_its_identifier_through_edits() {
    let transfer = full_repayment();
    assert_ne!(full_repayment().id(), transfer.id());
    let edited = transfer.to_builder().note("Lunch").build().unwrap();
    assert_eq!(edited.id(), transfer.id());
}

/// A transfer from an app's own store would get another identifier than its
/// key, lose it in an edit, or keep it when an edit gives another.
#[test]
fn a_transfer_takes_the_identifier_it_is_given() {
    let id = TransferId::new("zz").unwrap();
    let transfer = Transfer::builder_with_id(id, bob(), ana(), euros(3_000), september_24())
        .build()
        .unwrap();
    assert_eq!(transfer.id(), id);
    // An edit keeps it.
    let edited = transfer.to_builder().note("Lunch").build().unwrap();
    assert_eq!(edited.id(), id);
    // The last call wins, and nothing else changes.
    let other = TransferId::new("!a").unwrap();
    let moved = transfer.to_builder().id(other).build().unwrap();
    assert_eq!(moved.id(), other);
    assert_eq!(moved.to_builder().id(id).build().unwrap(), transfer);
}

/// The exchange rate fixed when a group changes currency would not be
/// stored, could not be removed, or would change something else.
#[test]
fn a_rate_is_replaced_or_cleared_in_place() {
    let rate = ExchangeRate::parse("0.2011").unwrap();
    // Replaced, and only the cost changes.
    let transfer = full_repayment();
    let mut converted = transfer.clone();
    rerate(&mut converted, Some(rate));
    assert_eq!(converted.cost(), euros(3_000).at(rate));
    assert_eq!(
        converted,
        transfer
            .to_builder()
            .cost(euros(3_000).at(rate))
            .build()
            .unwrap()
    );
    // Cleared.
    let mut local = converted;
    rerate(&mut local, None);
    assert_eq!(local.cost(), Cost::from(euros(3_000)));
}

/// Saved repayments would fail to load, or an impossible one would load.
#[cfg(feature = "serde")]
#[test]
fn transfers_round_trip_through_serde() {
    // Every optional field set.
    let transfer = full_repayment();
    let json = serde_json::to_string(&transfer).unwrap();
    assert_eq!(serde_json::from_str::<Transfer>(&json).unwrap(), transfer);
    assert!(json.contains(r#""exchange_rate":"4.9765""#));
    // No optional field set and a local cost; absent fields are left out.
    let minimal_transfer = repayment().build().unwrap();
    let minimal_json = serde_json::to_string(&minimal_transfer).unwrap();
    for field in ["exchange_rate", "time", "note"] {
        assert!(!minimal_json.contains(field), "{field}");
    }
    assert_eq!(
        serde_json::from_str::<Transfer>(&minimal_json).unwrap(),
        minimal_transfer
    );
    // Loading validates like the builder.
    let to_oneself = minimal_json.replace(&ana().to_string(), &bob().to_string());
    assert_ne!(to_oneself, minimal_json);
    assert!(serde_json::from_str::<Transfer>(&to_oneself).is_err());
    // A record that is not a transfer's shape is refused before its checks.
    assert!(serde_json::from_str::<Transfer>(r#"{"note":"Dinner"}"#).is_err());
}
