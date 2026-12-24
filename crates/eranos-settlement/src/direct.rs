//! Pairwise debts, netted but not simplified.

use eranos_ledger::Debt;

use super::{Flow, Positions};

/// One payment per pair of members with a netted debt, from the one who owes
/// to the one who is owed.
pub(super) fn settle(debts: impl Iterator<Item = Debt>) -> Vec<Flow> {
    debts
        .map(|debt| Flow {
            members: Positions {
                from: debt.from(),
                to: debt.to(),
            },
            amount: debt.amount(),
        })
        .collect()
}

#[cfg(test)]
mod tests;
