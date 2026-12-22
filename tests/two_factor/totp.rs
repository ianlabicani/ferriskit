use app::features::two_factor::Totp;

/// The ASCII key of RFC 6238's test vectors, "12345678901234567890", in base32.
const RFC_KEY: &str = "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ";

/// Appendix B's SHA-1 vectors have eight digits; six-digit codes are their last six.
#[test]
fn codes_match_the_published_test_vectors() {
    let vectors = [
        (59, "94287082"),
        (1_111_111_109, "07081804"),
        (1_111_111_111, "14050471"),
        (1_234_567_890, "89005924"),
        (2_000_000_000, "69279037"),
        (20_000_000_000, "65353130"),
    ];

    for (time, code) in vectors {
        assert_eq!(Totp::new(RFC_KEY).code_at(time), code[2..], "at {time}");
    }
}
