//! Verification tests from the removed vendored `polyseed` crate.
//!
//! Ported from `rust/monero-utils/polyseed/tests/verification.rs` at
//! `a53ea69a1^` to run against the pinned official `polyseed` crate. The
//! vector data is unchanged. English phrases are also checked through
//! `monero_rust::seed_compat::Seed`. A test marked `#[ignore]` records a case
//! the vendored crate handled and the official crate does not.

use monero_rust::seed_compat::Seed;
use polyseed::{Language, Polyseed};
use zeroize::Zeroizing;

#[test]
#[ignore = "official crate decodes an empty or whitespace-only string as the all-zero seed"]
fn verify_empty_string_returns_invalid_word_count() {
    let empty = Zeroizing::new(String::new());
    let result = Polyseed::from_string(Language::English, empty);
    // The vendored crate returned PolyseedError::InvalidWordCount here. The
    // official enum has no such variant, so any error satisfies this test.
    assert!(result.is_err());
}

#[test]
fn verify_too_few_words_returns_invalid_word_count() {
    let three_words = Zeroizing::new("raven tail swear".to_string());
    let result = Polyseed::from_string(Language::English, three_words);
    // The vendored crate returned PolyseedError::InvalidWordCount here. The
    // official enum has no such variant, so any error satisfies this test.
    assert!(result.is_err());
}

#[test]
#[ignore = "official crate panics with an out-of-bounds index on more than 16 words"]
fn verify_17_words_returns_invalid_word_count() {
    let seventeen = Zeroizing::new(
        "raven tail swear infant grief assist regular lamp \
         duck valid someone little harsh puppy airport language extra"
            .to_string(),
    );
    let result = Polyseed::from_string(Language::English, seventeen);
    // The vendored crate returned PolyseedError::InvalidWordCount here. The
    // official enum has no such variant, so any error satisfies this test.
    assert!(result.is_err());
}

#[test]
fn verify_15_words_returns_invalid_word_count() {
    let fifteen = Zeroizing::new(
        "raven tail swear infant grief assist regular lamp \
         duck valid someone little harsh puppy airport"
            .to_string(),
    );
    let result = Polyseed::from_string(Language::English, fifteen);
    // The vendored crate returned PolyseedError::InvalidWordCount here. The
    // official enum has no such variant, so any error satisfies this test.
    assert!(result.is_err());
}

#[test]
#[ignore = "official crate rejects NFC-composed input with InvalidSeed; only NFD parses"]
fn verify_nfc_spanish_phrase_decodes_correctly() {
    let nfc_phrase = Zeroizing::new(
        "eje fin parte c\u{00e9}lebre tab\u{00fa} pesta\u{00f1}a lienzo puma \
         prisi\u{00f3}n hora regalo lengua existir l\u{00e1}piz lote sonoro"
            .to_string(),
    );
    let nfd_phrase = Zeroizing::new(
        "eje fin parte ce\u{0301}lebre tabu\u{0301} pestan\u{0303}a lienzo puma \
         prisio\u{0301}n hora regalo lengua existir la\u{0301}piz lote sonoro"
            .to_string(),
    );

    let nfc_result = Polyseed::from_string(Language::Spanish, nfc_phrase);
    let nfd_result = Polyseed::from_string(Language::Spanish, nfd_phrase);

    assert!(nfc_result.is_ok());
    assert!(nfd_result.is_ok());

    let nfc_seed = nfc_result.unwrap();
    let nfd_seed = nfd_result.unwrap();
    assert_eq!(nfc_seed, nfd_seed);

    assert_eq!(
        hex::encode(nfc_seed.entropy().as_ref()),
        "5a2b02df7db21fcbe6ec6df137d54c7b20fd2b00000000000000000000000000",
    );
}

#[test]
fn verify_poly_zeroing_roundtrip() {
    let phrase = Zeroizing::new(
        "raven tail swear infant grief assist regular lamp \
         duck valid someone little harsh puppy airport language"
            .to_string(),
    );
    let seed = Polyseed::from_string(Language::English, phrase).unwrap();

    let serialized = seed.to_string();
    let deserialized =
        Polyseed::from_string(Language::English, Zeroizing::new(serialized.to_string())).unwrap();

    assert_eq!(seed, deserialized);
}

#[test]
fn verify_dart_vector_cross_implementation() {
    let phrase = Zeroizing::new(
        "unaware yard donate shallow slot sing oil oxygen \
         loyal bench near hill surround forum execute lamp"
            .to_string(),
    );
    let seed = Polyseed::from_string(Language::English, phrase.clone()).unwrap();
    let key_hex = hex::encode(seed.key().as_ref());

    assert_eq!(
        key_hex,
        "cbbd142d38347773d44aa830f5f01442aa6d0d3bb48571884479531248e6fa1c"
    );

    // The monero-rust wrapper derives the same key.
    let wrapped = Seed::from_string(phrase).unwrap();
    assert_eq!(hex::encode(wrapped.key_bytes().as_ref()), key_hex);
}

#[test]
#[ignore = "official crate decodes an empty or whitespace-only string as the all-zero seed"]
fn verify_whitespace_only_returns_invalid_word_count() {
    let whitespace = Zeroizing::new("   \t\n  ".to_string());
    let result = Polyseed::from_string(Language::English, whitespace);
    // The vendored crate returned PolyseedError::InvalidWordCount here. The
    // official enum has no such variant, so any error satisfies this test.
    assert!(result.is_err());
}
