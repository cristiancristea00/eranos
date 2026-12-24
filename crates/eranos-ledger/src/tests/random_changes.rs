//! Random sequences of changes to a ledger, held to a simple model that sums
//! the entries again. The other tests pin one change each; this property
//! finds the sequence after which the totals differ from the entries.

use std::mem;

use proptest::collection::vec;
use proptest::prelude::*;

use super::*;

/// An entry of the randomised test: an expense, whose shares are all equal,
/// or a transfer.
#[derive(Debug, Clone)]
enum RandomEntry {
    Expense {
        payer: u8,
        participants: Vec<u8>,
        each: i64,
        category: u8,
    },
    Transfer {
        from: u8,
        to: u8,
        amount: i64,
    },
}

impl RandomEntry {
    /// Expenses and transfers among eight members and four categories.
    fn any() -> impl Strategy<Value = Self> {
        prop_oneof![
            3 => (0..8_u8, vec(0..8_u8, 1..6), 0..50_i64, 0..4_u8).prop_map(
                |(payer, mut participants, each, category)| {
                    participants.sort_unstable();
                    participants.dedup();
                    Self::Expense { payer, participants, each, category }
                }
            ),
            1 => (0..8_u8, 1..8_u8, 0..50_i64).prop_map(|(from, step, amount)| {
                Self::Transfer { from, to: (from + step) % 8, amount }
            }),
        ]
    }

    /// The expense, resolved, and its category; `None` for a transfer.
    fn resolved(&self) -> Option<Resolved> {
        let Self::Expense {
            payer,
            participants,
            each,
            category: filed_under,
        } = self
        else {
            return None;
        };
        let shares: Vec<Share> = participants
            .iter()
            .map(|&number| share(member(number), *each))
            .collect();
        let total = each * i64::try_from(shares.len()).unwrap();

        Some(Resolved {
            expense: expense(total, member(*payer), &shares),
            category: category(*filed_under),
        })
    }

    /// What the entry adds, `resolved` being its own.
    fn posting<'entry>(&self, resolved: Option<&'entry Resolved>) -> Posting<'entry> {
        match self {
            Self::Expense { .. } => {
                let resolved = resolved.unwrap();
                filed(&resolved.expense, resolved.category)
            }
            Self::Transfer { from, to, amount } => {
                transfer(pair(member(*from), member(*to)), *amount)
            }
        }
    }
}

/// A random expense, resolved, and its category.
#[derive(Debug)]
struct Resolved {
    expense: ResolvedExpense,
    category: CategoryId,
}

/// One step of the randomised test, on an entry chosen by its position among
/// those the ledger holds.
#[derive(Debug, Clone)]
enum Step {
    Add(RandomEntry),
    Remove(usize),
    Replace { position: usize, entry: RandomEntry },
    MoveCategory { from: u8, to: u8 },
}

impl Step {
    fn any() -> impl Strategy<Value = Self> {
        prop_oneof![
            4 => RandomEntry::any().prop_map(Self::Add),
            3 => any::<usize>().prop_map(Self::Remove),
            2 => (any::<usize>(), RandomEntry::any())
                .prop_map(|(position, entry)| Self::Replace { position, entry }),
            1 => (0..4_u8, 0..4_u8).prop_map(|(from, to)| Self::MoveCategory { from, to }),
        ]
    }
}

/// The totals of a group as a sum over its entries gives them, in maps keyed
/// by identifier: the simple model of the ledger.
#[derive(Debug, Default, PartialEq, Eq)]
struct Model {
    total_spent: i64,
    paid: BTreeMap<MemberId, i64>,
    share: BTreeMap<MemberId, i64>,
    sent: BTreeMap<MemberId, i64>,
    received: BTreeMap<MemberId, i64>,
    categories: BTreeMap<CategoryKey, i64>,
    member_categories: BTreeMap<MemberId, BTreeMap<CategoryKey, i64>>,
    /// What `from` owes `to`, netted, above zero.
    debts: BTreeMap<MemberPair, i64>,
}

impl Model {
    /// The totals of `entries`.
    fn of(entries: &[RandomEntry]) -> Self {
        let mut model = Self::default();

        for entry in entries {
            let resolved = entry.resolved();

            match entry.posting(resolved.as_ref()) {
                Posting::Expense { resolved, category } => {
                    let category = CategoryKey::new(category);
                    let total = resolved.shares.total.minor_units();

                    model.total_spent += total;
                    *model.categories.entry(category).or_default() += total;

                    for share in &resolved.shares.members {
                        let consumed = share.share;
                        *model.paid.entry(share.member).or_default() += share.paid;
                        *model.share.entry(share.member).or_default() += consumed;
                        *model
                            .member_categories
                            .entry(share.member)
                            .or_default()
                            .entry(category)
                            .or_default() += consumed;
                    }

                    for debt in resolved.debts() {
                        *model.debts.entry(debt.members).or_default() += debt.amount;
                    }
                }
                Posting::Transfer { members, amount } => {
                    *model.sent.entry(members.from).or_default() += amount;
                    *model.received.entry(members.to).or_default() += amount;
                    *model
                        .debts
                        .entry(pair(members.to, members.from))
                        .or_default() += amount;
                }
            }
        }

        let gross = mem::take(&mut model.debts);

        for (&members, &amount) in &gross {
            let net = amount
                - gross
                    .get(&pair(members.to, members.from))
                    .copied()
                    .unwrap_or(0);

            if 0 < net {
                model.debts.insert(members, net);
            }
        }

        for totals in [
            &mut model.paid,
            &mut model.share,
            &mut model.sent,
            &mut model.received,
        ] {
            totals.retain(|_, total| 0 != *total);
        }

        model.categories.retain(|_, total| 0 != *total);

        for categories in model.member_categories.values_mut() {
            categories.retain(|_, total| 0 != *total);
        }

        model
            .member_categories
            .retain(|_, categories| !categories.is_empty());

        model
    }

    /// The totals `ledger` shows.
    fn shown(ledger: &Ledger) -> Self {
        let summary = ledger.summary();
        let column = |read: fn(&MemberSummary) -> Money| {
            summary
                .members()
                .map(|totals| (totals.member(), read(&totals).minor_units()))
                .filter(|&(_, total)| 0 != total)
                .collect()
        };
        let by_category = |totals: &mut dyn Iterator<Item = CategoryTotal>| {
            totals
                .map(|total| {
                    (
                        CategoryKey::new(total.category()),
                        total.total().minor_units(),
                    )
                })
                .collect::<BTreeMap<_, _>>()
        };

        Self {
            total_spent: summary.total_spent().minor_units(),
            paid: column(MemberSummary::paid),
            share: column(MemberSummary::share),
            sent: column(MemberSummary::sent),
            received: column(MemberSummary::received),
            categories: by_category(&mut summary.category_totals()),
            member_categories: summary
                .members()
                .map(|totals| {
                    let member = totals.member();

                    (
                        member,
                        by_category(&mut summary.member_category_totals(member)),
                    )
                })
                .filter(|(_, categories)| !categories.is_empty())
                .collect(),
            debts: netted(ledger)
                .into_iter()
                .map(|debt| (debt.members, debt.amount))
                .collect(),
        }
    }
}

proptest! {
    /// Any sequence of changes would leave totals that differ from a sum
    /// over the entries that remain: a slot given to another member while a
    /// debt or a category's row still names it, or a row that outlives its
    /// last entry. The members and the categories come and go often, since
    /// there are few of them and a third of the steps remove an entry.
    #[test]
    fn a_ledger_equals_the_sum_over_its_entries(steps in vec(Step::any(), 1..60)) {
        let mut ledger = Ledger::new(CurrencyCode::EUR);
        let mut entries: Vec<RandomEntry> = Vec::new();

        for step in steps {
            match step {
                Step::Add(entry) => {
                    let resolved = entry.resolved();
                    ledger.apply(&Change::Add(entry.posting(resolved.as_ref()))).unwrap();
                    entries.push(entry);
                }
                Step::Remove(position) if !entries.is_empty() => {
                    let entry = entries.remove(position % entries.len());
                    let resolved = entry.resolved();

                    ledger.apply(&Change::Remove(entry.posting(resolved.as_ref()))).unwrap();
                }
                Step::Replace { position, entry } if !entries.is_empty() => {
                    let position = position % entries.len();
                    let previous = mem::replace(&mut entries[position], entry);
                    let (resolved, next) = (previous.resolved(), entries[position].resolved());

                    ledger.apply(&Change::Replace {
                        previous: previous.posting(resolved.as_ref()),
                        replacement: entries[position].posting(next.as_ref()),
                    }).unwrap();
                }
                Step::Remove(_) | Step::Replace { .. } => {}
                Step::MoveCategory { from, to } => {
                    ledger.move_category(category(from), category(to));

                    for entry in &mut entries {
                        if let RandomEntry::Expense { category, .. } = entry && from == *category {
                            *category = to;
                        }
                    }
                }
            }

            prop_assert_eq!(Model::shown(&ledger), Model::of(&entries));
        }

        // The same entries, summed in one tally, give an equal ledger, whose
        // slots differ.
        let mut tally = Tally::new(CurrencyCode::EUR);

        for entry in entries.iter().rev() {
            tally.add(entry.posting(entry.resolved().as_ref()));
        }

        prop_assert_eq!(tally.into_ledger().unwrap(), ledger);
    }
}
