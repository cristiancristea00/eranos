//! The length of a domain label in ASCII form: Punycode (RFC 3492) behind the
//! prefix `xn--` for a label outside ASCII. The label is only measured, never
//! encoded, so nothing is allocated.

/// The digits of the encoding, `a` to `z` and `0` to `9`.
const BASE: u32 = 36;
/// The smallest and the largest threshold of a digit.
const MIN_THRESHOLD: u32 = 1;
const MAX_THRESHOLD: u32 = 26;
/// What the bias, which sets the thresholds, adapts with.
const SKEW: u32 = 38;
const DAMP: u32 = 700;
const INITIAL_BIAS: u32 = 72;
/// The first code point outside ASCII.
const FIRST_ENCODED: u32 = 128;
/// The length of the prefix `xn--`.
const PREFIX_LENGTH: usize = 4;

/// The octets of `label` in ASCII form, as it is written: neither its case
/// nor its composition is changed first.
pub(crate) fn ascii_length(label: &str) -> usize {
    if label.is_ascii() {
        return label.len();
    }

    let ascii = label.chars().filter(char::is_ascii).count();
    // The ASCII characters come first, and a hyphen after them.
    let mut length = PREFIX_LENGTH + ascii + usize::from(0 < ascii);
    let mut handled = u32::try_from(ascii).unwrap_or(u32::MAX);
    let mut first = true;
    let mut bias = INITIAL_BIAS;
    let mut code_point = FIRST_ENCODED;
    let mut delta = 0_u32;

    // Each pass writes the characters of the next code point that the label
    // holds. The sums saturate only for a label far longer than any address.
    while let Some(next) = label
        .chars()
        .map(u32::from)
        .filter(|&character| code_point <= character)
        .min()
    {
        delta = delta.saturating_add((next - code_point).saturating_mul(handled.saturating_add(1)));

        for character in label.chars().map(u32::from) {
            if character < next {
                delta = delta.saturating_add(1);
            } else if character == next {
                length += digits(delta, bias);
                handled = handled.saturating_add(1);
                bias = adapted(delta, handled, first);
                first = false;
                delta = 0;
            }
        }

        delta = delta.saturating_add(1);
        code_point = next + 1;
    }

    length
}

/// How many digits write `delta` under `bias` (RFC 3492 § 6.3).
fn digits(delta: u32, bias: u32) -> usize {
    let mut rest = delta;
    let mut position = BASE;
    let mut count = 1;

    loop {
        let threshold = position
            .saturating_sub(bias)
            .clamp(MIN_THRESHOLD, MAX_THRESHOLD);

        if rest < threshold {
            return count;
        }

        rest = (rest - threshold) / (BASE - threshold);
        position += BASE;
        count += 1;
    }
}

/// The bias after `delta` was written as the character that made `handled`
/// ones, the `first` outside ASCII or a later one (RFC 3492 § 6.1).
const fn adapted(delta: u32, handled: u32, first: bool) -> u32 {
    let mut rest = delta / if first { DAMP } else { 2 };
    rest += rest / handled;
    let mut bias = 0;

    while ((BASE - MIN_THRESHOLD) * MAX_THRESHOLD) / 2 < rest {
        rest /= BASE - MIN_THRESHOLD;
        bias += BASE;
    }

    bias + (BASE - MIN_THRESHOLD + 1) * rest / (rest + SKEW)
}

#[cfg(test)]
mod tests;
