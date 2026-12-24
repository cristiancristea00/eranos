//! Tests for exact apportionment. Every split, tip, conversion, and debt in
//! the library goes through `allocate`, so a part that does not add up here
//! is money that appears or vanishes in every group; the rotation hash is
//! pinned because synced devices must split the same entry identically, and
//! the rounding of percentages and quantities because a stored share must
//! not change.

use proptest::collection::vec;
use proptest::prelude::*;

use super::*;

/// A rational number in 128-bit arithmetic.
#[derive(Debug, Clone, Copy)]
struct Fraction {
    numerator: i128,
    denominator: i128,
}

/// The exact share `total × weight / Σ weights`.
fn exact_share(total: i64, weights: &[u64], index: usize) -> Fraction {
    Fraction {
        numerator: i128::from(total) * i128::from(weights[index]),
        denominator: weights.iter().map(|&weight| i128::from(weight)).sum(),
    }
}

/// What `weights` make of `total`, as a caller that keeps both reads it.
fn divide(total: i64, weights: &[u64], rotation: u64) -> Vec<i64> {
    struct Part {
        weight: u64,
        amount: i64,
    }

    let mut parts: Vec<Part> = weights
        .iter()
        .map(|&weight| Part { weight, amount: 0 })
        .collect();
    allocate(
        total,
        &mut parts,
        |part| part.weight,
        |part, amount| part.amount += amount,
        rotation,
    );

    parts.into_iter().map(|part| part.amount).collect()
}

/// The allocation as its definition reads, one step at a time: every part
/// rounded towards zero, then a unit each to the largest remainders, equal
/// ones in the order of the rotation.
fn by_definition(total: i64, weights: &[u64], rotation: u64) -> Vec<i64> {
    let len = weights.len();
    let equal = weights.iter().all(|&weight| 0 == weight);
    let weights: Vec<u128> = weights
        .iter()
        .map(|&weight| if equal { 1 } else { u128::from(weight) })
        .collect();
    let sum: u128 = weights.iter().sum();
    let magnitude = u128::from(total.unsigned_abs());
    let mut parts: Vec<u128> = weights
        .iter()
        .map(|weight| magnitude * weight / sum)
        .collect();

    let start = usize::try_from(rotation % u64::try_from(len).unwrap()).unwrap();
    let mut claims: Vec<usize> = (0..len).map(|turn| (start + turn) % len).collect();

    // The sort is stable, so equal remainders keep the order of the rotation.
    claims.sort_by_key(|&index| std::cmp::Reverse(magnitude * weights[index] % sum));
    let leftover = usize::try_from(magnitude - parts.iter().sum::<u128>()).unwrap();

    for &index in &claims[..leftover] {
        parts[index] += 1;
    }

    parts
        .into_iter()
        .map(|part| {
            i64::try_from(i128::try_from(part).unwrap() * i128::from(total.signum())).unwrap()
        })
        .collect()
}

/// A total and the weights to divide it by.
#[derive(Debug, Clone)]
struct Divided {
    total: i64,
    weights: Vec<u64>,
}

/// A total and weights of each kind that divides another way: any weights,
/// small ones, equal ones, and ones that add up to the total.
fn divided() -> impl Strategy<Value = Divided> {
    let any_weights = prop_oneof![
        vec(prop_oneof![Just(0), Just(u64::MAX), any::<u64>()], 1..9),
        vec(0_u64..50, 1..9),
        // More than the claims on the stack hold.
        vec(0_u64..50, FEW_PARTS + 1..2 * FEW_PARTS),
        (any::<u64>(), 1_usize..9).prop_map(|(weight, len)| [weight].repeat(len)),
    ];
    let total = prop_oneof![Just(i64::MIN), Just(i64::MAX), any::<i64>(), -500_i64..500];

    prop_oneof![
        (total, any_weights).prop_map(|(total, weights)| Divided { total, weights }),
        (vec(0_u64..1 << 59, 1..9), any::<bool>()).prop_map(|(weights, negative)| {
            let sum = i64::try_from(weights.iter().sum::<u64>()).unwrap();

            Divided {
                total: if negative { -sum } else { sum },
                weights,
            }
        }),
    ]
}

proptest! {
    /// Weights that are equal, or that add up to the total, are divided without
    /// a claim per part; a unit that went to another member there would change
    /// stored shares.
    #[test]
    fn every_way_to_divide_gives_what_the_definition_gives(
        Divided { total, weights } in divided(),
        rotation in any::<u64>(),
    ) {
        prop_assert_eq!(
            divide(total, &weights, rotation),
            by_definition(total, &weights, rotation)
        );
    }

    /// A split whose parts do not add up to the amount would create or lose
    /// money in the group's balances.
    #[test]
    fn parts_always_add_up_to_the_total(
        total in -1_000_000_000_000_i64..1_000_000_000_000,
        weights in vec(0_u64..1_000_000, 1..12),
        rotation in any::<u64>(),
    ) {
        let parts = divide(total, &weights, rotation);
        prop_assert_eq!(parts.len(), weights.len());
        prop_assert_eq!(parts.iter().map(|&part| i128::from(part)).sum::<i128>(), i128::from(total));
    }

    /// A part further than one minor unit from its exact share would charge
    /// someone for somebody else's consumption.
    #[test]
    fn every_part_is_its_exact_share_rounded_down_or_up(
        total in 0_i64..1_000_000_000_000,
        weights in vec(0_u64..1_000_000, 1..12),
        rotation in any::<u64>(),
    ) {
        prop_assume!(weights.iter().any(|&weight| 0 < weight));
        let parts = divide(total, &weights, rotation);

        for (index, &part) in parts.iter().enumerate() {
            let share = exact_share(total, &weights, index);
            let floor = share.numerator / share.denominator;

            prop_assert!(i128::from(part) == floor || i128::from(part) == floor + 1);
        }
    }

    /// A whole quantity whose line total differed from the unit price times
    /// the count would change the totals, and the stored shares, of saved
    /// itemised bills.
    #[test]
    fn a_whole_quantity_multiplies_exactly(
        amount in -1_000_000_000_000_i64..1_000_000_000_000,
        units in 1_i64..1_000_000,
    ) {
        let ten_thousandths = u64::try_from(units * 10_000).unwrap();
        prop_assert_eq!(apply_ten_thousandths(amount, ten_thousandths), Some(amount * units));
    }
}

/// Even splits must spread their leftover cents across entries instead of
/// always charging the first-listed member.
#[test]
fn an_even_split_gives_the_leftover_from_the_rotation_start() {
    // 10 among three: one part carries the extra unit.
    assert_eq!(divide(10, &[1, 1, 1], 0), vec![4, 3, 3]);
    assert_eq!(divide(10, &[1, 1, 1], 1), vec![3, 4, 3]);
    assert_eq!(divide(10, &[1, 1, 1], 2), vec![3, 3, 4]);

    // The rotation wraps around the number of parts.
    assert_eq!(divide(10, &[1, 1, 1], 3), vec![4, 3, 3]);

    // Two leftover units go to consecutive parts from the start.
    assert_eq!(divide(11, &[1, 1, 1], 2), vec![4, 3, 4]);
}

/// The largest-remainder rule decides first; only equal remainders consult
/// the rotation, or proportional splits would round against the member who
/// is closest to the next unit.
#[test]
fn the_largest_remainder_wins_before_the_rotation() {
    // 10 split 1:2 is 3.33 and 6.67: the larger remainder gets the unit.
    for rotation in 0..4 {
        assert_eq!(divide(10, &[1, 2], rotation), vec![3, 7]);
    }
}

/// The leftover unit follows the fraction, not the weight: a smaller share
/// that is closer to its next unit gets it first.
#[test]
fn the_leftover_follows_the_fraction_not_the_weight() {
    // 3 split 5:2 is 2.14 and 0.86: the second part is closer to 1.
    for rotation in 0..4 {
        assert_eq!(divide(3, &[5, 2], rotation), vec![2, 1]);
    }
}

/// The claims of a long split are kept elsewhere than those of a short one; a
/// group on a coach would be split by another rule if the two disagreed.
#[test]
fn a_split_of_more_parts_than_the_stack_holds_follows_the_same_rule() {
    // 100 split 1:2:…:17, which add up to 153. The parts rounded down add up
    // to 91, and the 9 units left go to the 9 largest remainders.
    let weights: Vec<u64> = (1..=17).collect();
    assert!(FEW_PARTS < weights.len());

    assert_eq!(
        divide(100, &weights, 0),
        [1, 1, 2, 3, 3, 4, 5, 5, 6, 7, 7, 8, 8, 9, 10, 10, 11]
    );
}

/// A zero-weight part must stay zero, or a member outside a split would pay
/// for it.
#[test]
fn a_zero_weight_never_receives_a_leftover_unit() {
    for rotation in 0..6 {
        let parts = divide(5, &[0, 1, 1], rotation);
        assert_eq!(parts[0], 0);
        assert_eq!(parts.iter().sum::<i64>(), 5);
    }
}

/// Negative totals mirror positive ones, so reversing an amount reverses
/// every part exactly.
#[test]
fn negative_totals_split_symmetrically() {
    assert_eq!(divide(-10, &[1, 1, 1], 0), vec![-4, -3, -3]);
    assert_eq!(divide(-10, &[1, 2], 0), vec![-3, -7]);
}

/// Weights that are all zero must still carry the whole total, or money
/// would vanish; they count as equal.
#[test]
fn all_zero_weights_count_as_equal() {
    // Split evenly, leftover from the rotation start.
    assert_eq!(divide(5, &[0, 0], 0), vec![3, 2]);
    assert_eq!(divide(5, &[0, 0], 1), vec![2, 3]);
    assert_eq!(divide(-5, &[0, 0], 0), vec![-3, -2]);

    // Nothing to split gives zeros, whatever the weights.
    assert_eq!(divide(0, &[0, 0], 0), vec![0, 0]);
    assert_eq!(divide(0, &[3, 1], 7), vec![0, 0]);
}

/// No weights means no parts: there is nobody to carry the total, and
/// every caller has at least one weight.
#[test]
fn no_weights_give_no_parts() {
    assert_eq!(divide(5, &[], 0), Vec::<i64>::new());
    assert_eq!(divide(0, &[], 0), Vec::<i64>::new());
}

/// The 128-bit intermediates must hold the extreme products, or large
/// amounts would wrap into garbage.
#[test]
fn extreme_totals_and_weights_do_not_overflow() {
    // The largest total with the largest weights.
    let parts = divide(i64::MAX, &[u64::MAX, u64::MAX, 1], 1);
    assert_eq!(
        parts.iter().map(|&part| i128::from(part)).sum::<i128>(),
        i128::from(i64::MAX)
    );

    // The smallest total, whose magnitude does not fit in i64.
    assert_eq!(
        divide(i64::MIN, &[1, 1], 0),
        vec![i64::MIN / 2, i64::MIN / 2]
    );

    // All of the smallest total to a single part.
    assert_eq!(divide(i64::MIN, &[0, 1], 0), vec![0, i64::MIN]);

    // A product beyond 64 bits ranks the leftover by its remainder too: of
    // 3/4 and 1/4 of i64::MAX, whose fractions are .25 and .75, the second
    // rounds up.
    assert_eq!(
        divide(i64::MAX, &[3, 1], 0),
        vec![6_917_529_027_641_081_855, 2_305_843_009_213_693_952]
    );
}

/// The rotation must be the same on every platform and release, or synced
/// devices would split the same entry differently.
#[test]
fn the_rotation_is_fnv1a_over_the_entry_and_the_pass() {
    // Reference values computed independently of this implementation.
    let nil = "00000000-0000-0000-0000-000000000000";
    assert_eq!(Rotations::of(nil).pass(0), 0x7770_b8d5_79c4_8211);
    assert_eq!(Rotations::of(nil).pass(1), 0x5875_f1cc_6ed5_37f0);
    assert_eq!(Rotations::of("ana").pass(7), 0x74cb_c470_528b_ef42);

    // The text's UTF-8 bytes: ă is two of them.
    assert_eq!(Rotations::of("Ană").pass(7), 0x8364_c87b_0255_b938);
}

/// Conversions and percentage tips round half away from zero, the EU
/// conversion rule; any other rounding would disagree with bank statements.
#[test]
fn division_rounds_half_away_from_zero() {
    // Exact halves go away from zero on both sides.
    assert_eq!(divide_rounding_half_away(5, 2), 3);
    assert_eq!(divide_rounding_half_away(-5, 2), -3);

    // Below half rounds towards zero, above half away from it.
    assert_eq!(divide_rounding_half_away(4, 3), 1);
    assert_eq!(divide_rounding_half_away(5, 3), 2);
    assert_eq!(divide_rounding_half_away(-4, 3), -1);
    assert_eq!(divide_rounding_half_away(-5, 3), -2);

    // Exact quotients are unchanged.
    assert_eq!(divide_rounding_half_away(0, 7), 0);
    assert_eq!(divide_rounding_half_away(21, 7), 3);
}

/// Percentage tips must round like the receipt: half a cent up.
#[test]
fn basis_points_round_half_away_from_zero() {
    // 12.5 % of 10.00 is exact.
    assert_eq!(apply_basis_points(1000, 1250), Some(125));

    // 12.5 % of 0.99 is 12.375 cents.
    assert_eq!(apply_basis_points(99, 1250), Some(12));

    // 15 % of 0.10 is 1.5 cents.
    assert_eq!(apply_basis_points(10, 1500), Some(2));

    // A result beyond i64 is refused instead of wrapped.
    assert_eq!(apply_basis_points(i64::MAX, 20_000), None);
}

/// A line of a fractional quantity must cost the unit price times the
/// quantity rounded as the receipt rounds it, half a cent away from zero,
/// or the line totals would not match the bill.
#[test]
fn ten_thousandths_round_half_away_from_zero() {
    // 0.35 kg at 42.00 is exact: 14.70.
    assert_eq!(apply_ten_thousandths(4_200, 3_500), Some(1_470));

    // 0.335 at 1.00 is 33.5 cents, and -0.335 at 1.00 is -33.5.
    assert_eq!(apply_ten_thousandths(100, 3_350), Some(34));
    assert_eq!(apply_ten_thousandths(-100, 3_350), Some(-34));

    // 0.452 at 12.99 is 5.87148.
    assert_eq!(apply_ten_thousandths(1_299, 4_520), Some(587));

    // A ten-thousandth of a cent rounds to nothing.
    assert_eq!(apply_ten_thousandths(1, 1), Some(0));

    // A result beyond i64 is refused instead of wrapped, at either end.
    assert_eq!(apply_ten_thousandths(i64::MAX, 20_000), None);
    assert_eq!(apply_ten_thousandths(i64::MIN, 20_000), None);
    assert_eq!(apply_ten_thousandths(i64::MAX, 10_000), Some(i64::MAX));
}
