//! Dividing an amount among members.

use std::collections::BTreeSet;
use std::slice;

use eranos_core::MemberId;
#[cfg(feature = "serde")]
use eranos_core::serde_list;
use eranos_money::allocation::allocate;
use eranos_money::{Money, Parts, Percentage};

use crate::error::ExpenseError;

/// The most members a split compares with each other to find one it names
/// twice; a longer one takes a set.
const FEW_MEMBERS: usize = 16;

/// How an amount is divided among members: who pays for an expense, who
/// shares its cost, or who shares one item.
///
/// Every method divides exactly: the shares add up to the amount, and the
/// minor units left over from rounding go to the members with the largest
/// remainders (for an equal split, to members in an order that rotates from
/// expense to expense). A member may appear only once, and every share must
/// be positive.
///
/// # Examples
///
/// ```
/// use eranos::id::MemberId;
/// use eranos::{
///     CurrencyCode, MemberAmount, MemberParts, MemberPercentage, Money, Parts, Percentage, Split,
/// };
///
/// let (ana, bob) = (MemberId::generate(), MemberId::generate());
///
/// let even = Split::equal([ana, bob]);
/// let couple = Split::parts([
///     MemberParts::new(ana, Parts::from_whole(2)?),
///     MemberParts::new(bob, Parts::ONE),
/// ]);
/// let fixed = Split::percentages([
///     MemberPercentage::new(ana, Percentage::parse("70")?),
///     MemberPercentage::new(bob, Percentage::parse("30")?),
/// ]);
/// let exact = Split::amounts([
///     MemberAmount::new(ana, Money::parse("12.50", CurrencyCode::EUR)?),
///     MemberAmount::new(bob, Money::parse("7.50", CurrencyCode::EUR)?),
/// ]);
///
/// assert_eq!(exact.members().collect::<Vec<_>>(), [ana, bob]);
/// # let _ = (even, couple, fixed);
/// # Ok::<(), eranos::error::MoneyError>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
#[non_exhaustive]
pub enum Split {
    /// Every member pays the same.
    Equal(
        #[cfg_attr(feature = "serde", serde(deserialize_with = "serde_list::deserialise"))]
        Vec<MemberId>,
    ),
    /// Every member pays in proportion to their parts.
    Parts(
        #[cfg_attr(feature = "serde", serde(deserialize_with = "serde_list::deserialise"))]
        Vec<MemberParts>,
    ),
    /// Every member pays a percentage; the percentages add up to exactly
    /// 100 %.
    Percentages(
        #[cfg_attr(feature = "serde", serde(deserialize_with = "serde_list::deserialise"))]
        Vec<MemberPercentage>,
    ),
    /// Every member pays an exact amount; the amounts add up to exactly the
    /// amount being split.
    Amounts(
        #[cfg_attr(feature = "serde", serde(deserialize_with = "serde_list::deserialise"))]
        Vec<MemberAmount>,
    ),
}

impl Split {
    /// Divides equally among `members`.
    pub fn equal(members: impl IntoIterator<Item = MemberId>) -> Self {
        Self::Equal(members.into_iter().collect())
    }

    /// Divides in proportion to each member's parts.
    pub fn parts(shares: impl IntoIterator<Item = MemberParts>) -> Self {
        Self::Parts(shares.into_iter().collect())
    }

    /// Divides by percentage; the percentages must add up to exactly 100 %.
    pub fn percentages(shares: impl IntoIterator<Item = MemberPercentage>) -> Self {
        Self::Percentages(shares.into_iter().collect())
    }

    /// Assigns each member an exact amount; the amounts must add up to
    /// exactly the amount being split.
    pub fn amounts(shares: impl IntoIterator<Item = MemberAmount>) -> Self {
        Self::Amounts(shares.into_iter().collect())
    }

    /// The members, in the order they were listed.
    pub fn members(&self) -> impl Iterator<Item = MemberId> {
        match self {
            Self::Equal(members) => Members::Equal {
                members: members.iter(),
            },
            Self::Parts(shares) => Members::Parts {
                shares: shares.iter(),
            },
            Self::Percentages(shares) => Members::Percentages {
                shares: shares.iter(),
            },
            Self::Amounts(shares) => Members::Amounts {
                shares: shares.iter(),
            },
        }
    }

    /// The number of members.
    #[must_use]
    pub const fn len(&self) -> usize {
        match self {
            Self::Equal(members) => members.len(),
            Self::Parts(shares) => shares.len(),
            Self::Percentages(shares) => shares.len(),
            Self::Amounts(shares) => shares.len(),
        }
    }

    /// Whether the split lists no member.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        0 == self.len()
    }

    /// Checks that the split can divide `total`: at least one member, no
    /// member twice, positive shares, and percentages or amounts that add up.
    pub(crate) fn validate(&self, total: Money) -> Result<(), ExpenseError> {
        if self.is_empty() {
            return Err(ExpenseError::EmptySplit);
        }

        if let Some(member) = self.repeated_member() {
            return Err(ExpenseError::DuplicateMember { member });
        }

        match self {
            Self::Equal(_) | Self::Parts(_) => Ok(()),
            Self::Percentages(shares) => {
                if let Some(share) = shares
                    .iter()
                    .find(|share| 0 == share.percentage.basis_points())
                {
                    return Err(ExpenseError::NonPositiveShare {
                        member: share.member,
                    });
                }

                let total_basis_points = shares
                    .iter()
                    .map(|share| u64::from(share.percentage.basis_points()))
                    .sum();
                (u64::from(Percentage::HUNDRED.basis_points()) == total_basis_points)
                    .ok_or(ExpenseError::PercentagesDoNotAddUp { total_basis_points })
            }
            Self::Amounts(shares) => {
                for &MemberAmount { member, amount } in shares {
                    if amount.currency() != total.currency() {
                        return Err(ExpenseError::CurrencyMismatch {
                            expected: total.currency(),
                            found: amount.currency(),
                        });
                    }

                    if !amount.is_positive() {
                        return Err(ExpenseError::NonPositiveShare { member });
                    }
                }

                let sum: i128 = shares
                    .iter()
                    .map(|share| i128::from(share.amount.minor_units()))
                    .sum();

                if sum == i128::from(total.minor_units()) {
                    Ok(())
                } else {
                    let actual = i64::try_from(sum).map_err(|_| ExpenseError::Overflow)?;
                    Err(ExpenseError::AmountsDoNotAddUp {
                        expected: total,
                        actual: Money::from_minor_units(actual, total.currency()),
                    })
                }
            }
        }
    }

    /// The first member the split names a second time.
    fn repeated_member(&self) -> Option<MemberId> {
        // Members listed in the group's order, as an app that shows them lists
        // them, each come after the one before, so none comes twice.
        if self.members().is_sorted_by(|before, after| before < after) {
            return None;
        }

        if FEW_MEMBERS < self.len() {
            let mut seen = BTreeSet::new();

            return self.members().find(|&member| !seen.insert(member));
        }

        // Comparing each member with the ones before it needs no set.
        self.members()
            .enumerate()
            .find(|&(position, member)| {
                self.members()
                    .take(position)
                    .any(|earlier| earlier == member)
            })
            .map(|(_, member)| member)
    }

    /// Hands each member to `take` with their weight in the division, in the
    /// order they were listed. No weight is negative, and each fits in `i64`.
    pub(crate) fn weigh(&self, mut take: impl FnMut(Share)) {
        match self {
            Self::Equal(members) => {
                for &member in members {
                    take(Share { member, amount: 1 });
                }
            }
            Self::Parts(shares) => {
                for share in shares {
                    take(Share {
                        member: share.member,
                        amount: i64::from(share.parts.hundredths()),
                    });
                }
            }
            Self::Percentages(shares) => {
                for share in shares {
                    take(Share {
                        member: share.member,
                        amount: i64::from(share.percentage.basis_points()),
                    });
                }
            }
            Self::Amounts(shares) => {
                for share in shares {
                    take(Share {
                        member: share.member,
                        amount: share.amount.minor_units(),
                    });
                }
            }
        }
    }

    /// Divides `total` minor units of a validated split; one share per
    /// member, sorted by member.
    ///
    /// Members are sorted before dividing, so the result does not depend on
    /// the order they were listed in.
    pub(crate) fn divide(&self, total: i64, rotation: u64) -> Vec<Share> {
        let mut shares = Vec::with_capacity(self.len());
        self.divide_into(&mut shares, total, rotation);

        shares
    }

    /// Divides `total` as [`divide`](Self::divide) does, putting the shares in
    /// place of the contents of `shares`.
    pub(crate) fn divide_into(&self, shares: &mut Vec<Share>, total: i64, rotation: u64) {
        // Each share holds its member's weight until the division puts the
        // amount in its place.
        shares.clear();
        self.weigh(|share| shares.push(share));
        shares.sort_unstable_by_key(|share| share.member);
        reallocate(total, shares, rotation);
    }
}

/// Divides `total` among `shares` in proportion to their amounts, none of which
/// is negative, and puts each member's part of it in place of the amount.
pub(crate) fn reallocate(total: i64, shares: &mut [Share], rotation: u64) {
    allocate(
        total,
        shares,
        |share| share.amount.unsigned_abs(),
        |share, amount| share.amount = amount,
        rotation,
    );
}

/// The members of a [`Split`], in the order they were listed: one iterator
/// for every kind of split, so that listing them allocates nothing.
#[derive(Debug, Clone)]
enum Members<'split> {
    Equal {
        members: slice::Iter<'split, MemberId>,
    },
    Parts {
        shares: slice::Iter<'split, MemberParts>,
    },
    Percentages {
        shares: slice::Iter<'split, MemberPercentage>,
    },
    Amounts {
        shares: slice::Iter<'split, MemberAmount>,
    },
}

impl Iterator for Members<'_> {
    type Item = MemberId;

    fn next(&mut self) -> Option<MemberId> {
        match self {
            Self::Equal { members } => members.next().copied(),
            Self::Parts { shares } => shares.next().map(|share| share.member),
            Self::Percentages { shares } => shares.next().map(|share| share.member),
            Self::Amounts { shares } => shares.next().map(|share| share.member),
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        match self {
            Self::Equal { members } => members.size_hint(),
            Self::Parts { shares } => shares.size_hint(),
            Self::Percentages { shares } => shares.size_hint(),
            Self::Amounts { shares } => shares.size_hint(),
        }
    }
}

/// A member's share of an amount a split divides, in minor units.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Share {
    pub(crate) member: MemberId,
    pub(crate) amount: i64,
}

/// A member's parts in a [`Split::Parts`].
///
/// Serialised as the two-element array `[member, hundredths]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MemberParts {
    member: MemberId,
    parts: Parts,
}

impl MemberParts {
    /// The share of `member`: `parts` of the whole.
    #[must_use]
    pub const fn new(member: MemberId, parts: Parts) -> Self {
        Self { member, parts }
    }

    /// The member.
    #[must_use]
    pub const fn member(self) -> MemberId {
        self.member
    }

    /// The member's parts.
    #[must_use]
    pub const fn parts(self) -> Parts {
        self.parts
    }
}

/// A member's percentage in a [`Split::Percentages`].
///
/// Serialised as the two-element array `[member, basis points]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MemberPercentage {
    member: MemberId,
    percentage: Percentage,
}

impl MemberPercentage {
    /// The share of `member`: `percentage` of the whole.
    #[must_use]
    pub const fn new(member: MemberId, percentage: Percentage) -> Self {
        Self { member, percentage }
    }

    /// The member.
    #[must_use]
    pub const fn member(self) -> MemberId {
        self.member
    }

    /// The member's percentage.
    #[must_use]
    pub const fn percentage(self) -> Percentage {
        self.percentage
    }
}

/// A member's exact amount in a [`Split::Amounts`].
///
/// Serialised as the two-element array `[member, amount]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MemberAmount {
    member: MemberId,
    amount: Money,
}

impl MemberAmount {
    /// The share of `member`: exactly `amount`.
    #[must_use]
    pub const fn new(member: MemberId, amount: Money) -> Self {
        Self { member, amount }
    }

    /// The member.
    #[must_use]
    pub const fn member(self) -> MemberId {
        self.member
    }

    /// The amount the member pays.
    #[must_use]
    pub const fn amount(self) -> Money {
        self.amount
    }
}

/// The shares serialise as the `[member, value]` arrays of format 2, which a
/// derived implementation would write as objects.
#[cfg(feature = "serde")]
mod serde_impls {
    use eranos_core::MemberId;
    use eranos_money::{Money, Parts, Percentage};
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    use super::{MemberAmount, MemberParts, MemberPercentage};

    impl Serialize for MemberParts {
        fn serialize<Serialiser: Serializer>(
            &self,
            serialiser: Serialiser,
        ) -> Result<Serialiser::Ok, Serialiser::Error> {
            (self.member, self.parts).serialize(serialiser)
        }
    }

    impl<'de> Deserialize<'de> for MemberParts {
        fn deserialize<Deserialiser: Deserializer<'de>>(
            deserialiser: Deserialiser,
        ) -> Result<Self, Deserialiser::Error> {
            let (member, parts) = <(MemberId, Parts)>::deserialize(deserialiser)?;

            Ok(Self::new(member, parts))
        }
    }

    impl Serialize for MemberPercentage {
        fn serialize<Serialiser: Serializer>(
            &self,
            serialiser: Serialiser,
        ) -> Result<Serialiser::Ok, Serialiser::Error> {
            (self.member, self.percentage).serialize(serialiser)
        }
    }

    impl<'de> Deserialize<'de> for MemberPercentage {
        fn deserialize<Deserialiser: Deserializer<'de>>(
            deserialiser: Deserialiser,
        ) -> Result<Self, Deserialiser::Error> {
            let (member, percentage) = <(MemberId, Percentage)>::deserialize(deserialiser)?;

            Ok(Self::new(member, percentage))
        }
    }

    impl Serialize for MemberAmount {
        fn serialize<Serialiser: Serializer>(
            &self,
            serialiser: Serialiser,
        ) -> Result<Serialiser::Ok, Serialiser::Error> {
            (self.member, self.amount).serialize(serialiser)
        }
    }

    impl<'de> Deserialize<'de> for MemberAmount {
        fn deserialize<Deserialiser: Deserializer<'de>>(
            deserialiser: Deserialiser,
        ) -> Result<Self, Deserialiser::Error> {
            let (member, amount) = <(MemberId, Money)>::deserialize(deserialiser)?;

            Ok(Self::new(member, amount))
        }
    }
}

/// Builds a value from a [`Split`], one method per way of dividing.
pub trait FromSplit: Sized {
    /// The value for an equal division among `members`.
    fn equal(members: &[MemberId]) -> Self;

    /// The value for a number of parts per member.
    fn parts(shares: &[MemberParts]) -> Self;

    /// The value for a percentage per member.
    fn percentages(shares: &[MemberPercentage]) -> Self;

    /// The value for an exact amount per member.
    fn amounts(shares: &[MemberAmount]) -> Self;

    /// The value for `split`, from the method of its variant.
    #[must_use]
    fn from_split(split: &Split) -> Self {
        match split {
            Split::Equal(members) => Self::equal(members),
            Split::Parts(shares) => Self::parts(shares),
            Split::Percentages(shares) => Self::percentages(shares),
            Split::Amounts(shares) => Self::amounts(shares),
        }
    }
}

impl From<MemberId> for Split {
    /// The whole amount to `member`: an equal split of one.
    fn from(member: MemberId) -> Self {
        Self::equal([member])
    }
}

impl<const COUNT: usize> From<[MemberId; COUNT]> for Split {
    /// An equal split among `members`.
    fn from(members: [MemberId; COUNT]) -> Self {
        Self::equal(members)
    }
}

impl From<Vec<MemberId>> for Split {
    /// An equal split among `members`.
    fn from(members: Vec<MemberId>) -> Self {
        Self::equal(members)
    }
}

#[cfg(test)]
mod tests;
