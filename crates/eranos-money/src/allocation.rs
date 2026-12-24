//! Exact apportionment: splitting an amount by weights so the parts always
//! add up to the amount, plus the rounding helpers conversions, tips, and
//! quantities use.

use std::cmp::Ordering;

/// The most parts whose claims an allocation keeps on the stack.
const FEW_PARTS: usize = 16;

/// Splits `total` among `parts` in proportion to their weights, which
/// `weight_of` reads, and hands each part its amount through `assign`, once;
/// the amounts add up to exactly `total`.
///
/// Largest-remainder (Hamilton) method: every amount is `total × weight / Σ
/// weights` rounded towards zero, and the leftover units go one each to the
/// parts with the largest remainders, so every amount is its exact share
/// rounded down or up. Equal remainders are ordered from position `rotation %
/// count` onwards, which spreads the leftover of even splits across callers
/// that vary the rotation. Weights that are all zero count as equal, so any
/// parts carry the whole total; without parts nothing is assigned.
///
/// The parts are the caller's own, so that an amount can take the place of its
/// weight and a division of up to 16 parts allocates nothing. `assign` is
/// called once every weight has been read.
pub fn allocate<Part>(
    total: i64,
    parts: &mut [Part],
    weight_of: impl Fn(&Part) -> u64,
    assign: impl Fn(&mut Part, i64),
    rotation: u64,
) {
    let Some(first) = parts.first().map(&weight_of) else {
        return;
    };

    // A usize is at most 64 bits wide on every target Rust supports.
    let count = u64::try_from(parts.len()).unwrap_or(u64::MAX);
    let start = rotation % count;
    // Where `position` stands in the order the leftover units go round in.
    let turn = |position: u64| {
        position
            .checked_sub(start)
            .unwrap_or_else(|| position + count - start)
    };
    // Every amount is the magnitude's exact share rounded down, with the sign
    // of `total`, as a division that rounds towards zero gives it.
    let magnitude = total.unsigned_abs();
    // An amount is at most the magnitude, so it fits in i64 with the sign of
    // `total`, the most negative one's included.
    let signed = |amount: u64| {
        if 0 > total {
            0_i64.checked_sub_unsigned(amount)
        } else {
            i64::try_from(amount).ok()
        }
        .unwrap_or_default()
    };

    // Equal weights leave equal remainders, so one division gives every
    // amount, and the units left over go round from the rotation start.
    // All-zero weights say nothing about the split, so they count as equal.
    if parts.iter().all(|part| first == weight_of(part)) {
        let quotient = magnitude / count;
        let leftover = magnitude % count;

        for (position, part) in (0_u64..).zip(parts) {
            assign(
                part,
                signed(quotient + u64::from(leftover > turn(position))),
            );
        }

        return;
    }

    let mut weight_sum = 0_u128;
    let mut largest = 0_u64;

    for weight in parts.iter().map(&weight_of) {
        weight_sum += u128::from(weight);
        largest = largest.max(weight);
    }

    // Weights that add up to the magnitude are its amounts already.
    if u128::from(magnitude) == weight_sum {
        for part in parts {
            let weight = weight_of(part);
            assign(part, signed(weight));
        }

        return;
    }

    // When the largest product and the sum of the weights fit in 64 bits, as
    // they do for every everyday amount, the shares are divided in 64-bit
    // arithmetic, which needs no call into 128-bit division; both widths
    // give the same quotients and remainders.
    let narrow_sum = u64::try_from(weight_sum)
        .ok()
        .filter(|_| largest.checked_mul(magnitude).is_some());
    // Every part's exact share, rounded down, and its claim to one of the
    // units the rounding leaves over.
    let claim_of = |position: u64, weight: u64| {
        let position = turn(position);

        narrow_sum.map_or_else(
            || {
                // |total| ≤ 2^63 and weight < 2^64, so the product fits in
                // u128, and the quotient, at most the magnitude, fits back in
                // u64.
                let product = u128::from(magnitude) * u128::from(weight);

                Claim {
                    position,
                    quotient: u64::try_from(product / weight_sum).unwrap_or_default(),
                    remainder: product % weight_sum,
                }
            },
            |sum| {
                // No weight exceeds the largest, so the product fits.
                let product = magnitude * weight;

                Claim {
                    position,
                    quotient: product / sum,
                    remainder: u128::from(product % sum),
                }
            },
        )
    };
    // The claims of everyday splits stay on the stack; a longer one takes a
    // vector.
    let mut few = [Claim::default(); FEW_PARTS];
    let mut many = Vec::new();
    let claims = if FEW_PARTS < parts.len() {
        many.resize(parts.len(), Claim::default());
        many.as_mut_slice()
    } else {
        few.get_mut(..parts.len()).unwrap_or_default()
    };

    for ((position, part), slot) in (0_u64..).zip(parts.iter()).zip(claims.iter_mut()) {
        *slot = claim_of(position, weight_of(part));
    }

    let allocated: u128 = claims.iter().map(|claim| u128::from(claim.quotient)).sum();
    // Σ remainders = weight_sum × leftover, so leftover < parts.len(), and the
    // rank of the last claim to receive a unit is an index of `claims`. Every
    // claim is distinct, so the claims ranked up to that one are the same
    // whatever order the selection leaves them in. At least leftover + 1 parts
    // have a positive remainder, so a zero-weight part never receives a unit.
    let last = usize::try_from(u128::from(magnitude) - allocated)
        .ok()
        .and_then(|leftover| leftover.checked_sub(1))
        .map(|rank| *claims.select_nth_unstable(rank).1);

    for claim in claims {
        let position = claim.position + start;
        let index = position.checked_sub(count).unwrap_or(position);
        let unit = u64::from(last.is_some_and(|last| *claim <= last));
        #[expect(
            clippy::indexing_slicing,
            reason = "each claim holds the position of one part, turned by `start`, which this turns back"
        )]
        let part = &mut parts[usize::try_from(index).unwrap_or_default()];

        assign(part, signed(claim.quotient + unit));
    }
}

/// A part's exact share of the magnitude, rounded down, and its claim to a
/// unit the rounding leaves over: its remainder, and its position counted from
/// the rotation start, which makes every claim of an allocation distinct.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct Claim {
    position: u64,
    quotient: u64,
    /// The share's remainder over the sum of the weights.
    remainder: u128,
}

// Written out, so that it does not depend on the order of the fields: the
// largest remainders first, and equal ones by position, so that ties go
// round from the rotation start.
impl Ord for Claim {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .remainder
            .cmp(&self.remainder)
            .then_with(|| self.position.cmp(&other.position))
    }
}

impl PartialOrd for Claim {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// The tie rotations of an entry's allocation passes: for each, 64-bit FNV-1a
/// over the UTF-8 bytes of the entry's identifier text, then the pass number's
/// eight bytes, least significant first.
///
/// FNV-1a is fixed by its specification, so every platform and every release
/// rotates the same way, and a synced entry splits identically everywhere. It
/// takes its bytes one after the other, so the identifier is hashed once for
/// every pass of the entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rotations {
    /// The hash of the identifier, which every pass goes on from.
    entry: u64,
}

impl Rotations {
    const OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
    const PRIME: u64 = 0x0000_0100_0000_01b3;

    /// The rotations of the entry with the identifier `entry`.
    #[must_use]
    pub fn of(entry: &str) -> Self {
        Self {
            entry: Self::hash(Self::OFFSET_BASIS, entry.as_bytes()),
        }
    }

    /// The rotation of the pass number `pass`.
    #[must_use]
    pub fn pass(self, pass: u64) -> u64 {
        Self::hash(self.entry, &pass.to_le_bytes())
    }

    /// The hash that goes on from `hash` over `bytes`.
    fn hash(hash: u64, bytes: &[u8]) -> u64 {
        bytes.iter().fold(hash, |hash, &byte| {
            (hash ^ u64::from(byte)).wrapping_mul(Self::PRIME)
        })
    }
}

/// `numerator / denominator` rounded half away from zero; `denominator` must
/// be positive.
pub(crate) const fn divide_rounding_half_away(numerator: i128, denominator: i128) -> i128 {
    let quotient = numerator / denominator;
    let remainder = (numerator % denominator).unsigned_abs();

    // remainder < denominator ≤ i128::MAX, so doubling fits in u128.
    if remainder * 2 >= denominator.unsigned_abs() {
        quotient + numerator.signum()
    } else {
        quotient
    }
}

/// `amount × basis_points / 10 000`, rounded half away from zero; `None` when
/// the result does not fit in `i64`.
///
/// A basis point is a ten-thousandth, so this is
/// [`apply_ten_thousandths`] of the basis points.
#[must_use]
pub fn apply_basis_points(amount: i64, basis_points: u32) -> Option<i64> {
    apply_ten_thousandths(amount, u64::from(basis_points))
}

/// `amount × ten_thousandths / 10 000`, rounded half away from zero; `None`
/// when the result does not fit in `i64`.
///
/// It multiplies an item's unit price by its quantity, which is held in
/// ten-thousandths: 42.00 EUR times 0.35 is 14.70 EUR, and 1.00 EUR times
/// 0.335 is 0.34 EUR. A whole quantity gives the exact product.
#[must_use]
pub fn apply_ten_thousandths(amount: i64, ten_thousandths: u64) -> Option<i64> {
    // |amount| ≤ 2^63 and ten_thousandths < 2^64, so the product fits in
    // i128.
    let product = i128::from(amount) * i128::from(ten_thousandths);

    i64::try_from(divide_rounding_half_away(product, 10_000)).ok()
}

#[cfg(test)]
mod tests;
