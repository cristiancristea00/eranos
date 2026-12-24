//! Tests for the direct strategy: one payment per netted pair, from the
//! member who owes to the one who is owed. Read the wrong way round, a debt
//! would send money from the creditor to the debtor.

use std::iter;

use super::*;

/// Every debt is paid by the member who owes it, whole, to the member who is
/// owed.
#[test]
fn every_debt_becomes_one_payment_from_who_owes_it() {
    assert_eq!(
        settle([Debt::new(0, 1, 700), Debt::new(2, 0, 300)].into_iter()),
        [
            Flow {
                members: Positions { from: 0, to: 1 },
                amount: 700,
            },
            Flow {
                members: Positions { from: 2, to: 0 },
                amount: 300,
            },
        ]
    );
}

/// No netted debt means no payment.
#[test]
fn no_debts_need_no_payment() {
    assert_eq!(settle(iter::empty()), []);
}
