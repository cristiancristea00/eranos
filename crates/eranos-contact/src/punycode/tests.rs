//! The ASCII length of a domain label: a wrong one would refuse an address
//! that a name server holds, or accept one that none can.

use super::*;

/// A label and its Punycode, from RFC 3492 § 7.1.
struct Sample {
    label: &'static str,
    punycode: &'static str,
}

/// A slip in the thresholds or the bias would count a digit too many or too
/// few in some script.
#[test]
fn the_samples_of_rfc_3492_have_the_length_of_their_punycode() {
    for sample in [
        Sample {
            label: "ليهمابتكلموشعربي؟",
            punycode: "egbpdaj6bu4bxfgehfvwxn",
        },
        Sample {
            label: "他们为什么不说中文",
            punycode: "ihqwcrb4cv8a8dqg056pqjye",
        },
        Sample {
            label: "他們爲什麽不說中文",
            punycode: "ihqwctvzc91f659drss3x8bo0yb",
        },
        Sample {
            label: "Pročprostěnemluvíčesky",
            punycode: "Proprostnemluvesky-uyb24dma41a",
        },
        Sample {
            label: "почемужеонинеговорятпорусски",
            punycode: "b1abfaaepdrnnbgefbaDotcwatmq2g4l",
        },
        Sample {
            label: "3年B組金八先生",
            punycode: "3B-ww4c5e180e575a65lsy2b",
        },
        Sample {
            label: "MajiでKoiする5秒前",
            punycode: "MajiKoi5-783gue6qz075azm5e",
        },
        Sample {
            label: "そのスピードで",
            punycode: "d9juau41awczczp",
        },
    ] {
        assert_eq!(
            ascii_length(sample.label),
            PREFIX_LENGTH + sample.punycode.len(),
            "{}",
            sample.label
        );
    }
}

/// A plain label counted with a prefix it does not take would lose four
/// octets of its limit.
#[test]
fn an_ascii_label_counts_as_it_is() {
    assert_eq!(ascii_length(""), 0);
    assert_eq!(ascii_length("example"), 7);
    assert_eq!(ascii_length("xn--ihqwcrb4cv8a8dqg056pqjye"), 28);
}
