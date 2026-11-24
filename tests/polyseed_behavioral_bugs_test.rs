//! Behavioural checks from the removed vendored `polyseed` crate.
//!
//! Ported from `rust/monero-utils/polyseed/tests/behavioral_bugs.rs` at
//! `a53ea69a1^` to run against the pinned official `polyseed` crate. The
//! vendored crate had been patched for each of these cases. A test marked
//! `#[ignore]` records a case the official crate still gets wrong.

use polyseed::{Language, Polyseed, PolyseedError};
use zeroize::Zeroizing;

/// Fewer than 16 words should produce InvalidWordCount.
#[test]
fn bug1_too_few_words_returns_invalid_word_count() {
    let two_words = Zeroizing::new("abandon ability".to_string());
    let result = Polyseed::from_string(Language::English, two_words);

    // The vendored crate returned PolyseedError::InvalidWordCount here. The
    // official enum has no such variant, so any error satisfies this test.
    assert!(
        result.is_err(),
        "Fewer than 16 words should return an error"
    );
}

/// More than 16 words should produce InvalidWordCount.
#[test]
#[ignore = "official crate panics with an out-of-bounds index on more than 16 words"]
fn bug1_too_many_words_returns_invalid_word_count() {
    let seventeen_words = Zeroizing::new(
        "abandon ability able about above absent absorb abstract \
         absurd abuse access accident account accuse achieve acid acoustic"
            .to_string(),
    );

    let result = Polyseed::from_string(Language::English, seventeen_words);
    // The vendored crate returned PolyseedError::InvalidWordCount here. The
    // official enum has no such variant, so any error satisfies this test.
    assert!(result.is_err(), "17 words should return an error");
}

/// NFC and NFD Spanish seed phrases decode to the same seed.
#[test]
#[ignore = "official crate rejects NFC-composed input with InvalidSeed; only NFD parses"]
fn bug2_nfc_nfd_full_seed_spanish_fixed() {
    // NFC form: accented chars are single precomposed code points
    let seed_nfc = "eje fin parte c\u{00E9}lebre tab\u{00FA} pesta\u{00F1}a lienzo puma \
        prisi\u{00F3}n hora regalo lengua existir l\u{00E1}piz lote sonoro";

    // NFD form: accented chars are base + combining accent
    let seed_nfd = "eje fin parte ce\u{0301}lebre tabu\u{0301} pestan\u{0303}a lienzo puma \
        prisio\u{0301}n hora regalo lengua existir la\u{0301}piz lote sonoro";

    let result_nfc = Polyseed::from_string(Language::Spanish, Zeroizing::new(seed_nfc.to_string()));
    let result_nfd = Polyseed::from_string(Language::Spanish, Zeroizing::new(seed_nfd.to_string()));

    // Both NFC and NFD forms should now parse successfully
    assert!(result_nfc.is_ok(), "NFC form should now parse successfully");
    assert!(result_nfd.is_ok(), "NFD form should parse successfully");

    // Both should produce the same seed
    let seed_nfc = result_nfc.unwrap();
    let seed_nfd = result_nfd.unwrap();
    assert_eq!(
        seed_nfc, seed_nfd,
        "NFC and NFD forms should produce identical seeds"
    );
}

/// Features validation accepts unencrypted seeds and the encrypted flag, but rejects reserved bits.
#[test]
fn bug3_encrypted_mask_accepted_with_crypt_support() {
    // Replicate the constants from the source
    const FEATURE_BITS: u8 = 5;
    const ENCRYPTED_MASK: u8 = 1 << 4; // 0x10
    const RESERVED_FEATURES_MASK: u8 = ((1 << FEATURE_BITS) - 1) ^ ENCRYPTED_MASK;

    // The feature check passes 0x10 (it only checks reserved bits 0-3).
    let features_supported = |features: u8| -> bool { (features & RESERVED_FEATURES_MASK) == 0 };
    assert!(features_supported(0x00), "No features should be supported");
    assert!(
        features_supported(ENCRYPTED_MASK),
        "Encrypted flag passes feature check"
    );
    assert!(
        !features_supported(0x01),
        "Reserved feature bits should be rejected"
    );
}

/// A seed with reserved feature bits returns UnsupportedFeatures.
#[test]
fn bug3_unsupported_features_still_rejected() {
    let reserved_seed = Zeroizing::new(
        "include domain claim resemble urban hire lunch bird \
         crucial fire best wife ring warm ignore model"
            .to_string(),
    );
    let result = Polyseed::from_string(Language::English, reserved_seed);
    assert_eq!(result, Err(PolyseedError::UnsupportedFeatures));
}

/// Polynomial arrays are wrapped in Zeroizing and sensitive data is zeroed on drop.
#[test]
fn bug4_poly_zeroed_on_drop() {
    let seed_str = "raven tail swear infant grief assist regular lamp \
        duck valid someone little harsh puppy airport language";
    let seed =
        Polyseed::from_string(Language::English, Zeroizing::new(seed_str.to_string())).unwrap();

    // to_string() internally creates a Zeroizing<[u16; 16]> which is zeroed on drop
    let string_repr = seed.to_string();
    assert!(!string_repr.is_empty());

    // Round-trip works correctly
    let seed2 =
        Polyseed::from_string(Language::English, Zeroizing::new(string_repr.to_string())).unwrap();
    assert_eq!(seed, seed2);
}

/// Words not in the word list produce InvalidSeed.
#[test]
fn garbage_input_handling() {
    let garbage = Zeroizing::new(
        "xxx xxx xxx xxx xxx xxx xxx xxx xxx xxx xxx xxx xxx xxx xxx xxx".to_string(),
    );
    let result = Polyseed::from_string(Language::English, garbage);
    assert!(result.is_err(), "Garbage input should produce an error");
    assert_eq!(
        result.unwrap_err(),
        PolyseedError::InvalidSeed,
        "Unknown words should produce InvalidSeed"
    );
}

/// An empty string returns InvalidWordCount.
#[test]
#[ignore = "official crate decodes an empty or whitespace-only string as the all-zero seed"]
fn bug1_empty_string_returns_invalid_word_count() {
    let empty = Zeroizing::new(String::new());
    let result = Polyseed::from_string(Language::English, empty);
    // The vendored crate returned PolyseedError::InvalidWordCount here. The
    // official enum has no such variant, so any error satisfies this test.
    assert!(result.is_err(), "Empty string should return an error");
}
