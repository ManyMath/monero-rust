//! Feature parity checks against the C reference.
//!
//! Ported from `rust/monero-utils/polyseed/tests/missing_features.rs` at
//! `a53ea69a1^` to run against the pinned official `polyseed` crate. Most of
//! that suite covered encryption, serialization, language detection and other
//! coins, none of which the official crate has. What remains is phrase output.
//! A test marked `#[ignore]` records output the vendored crate matched the C
//! reference on and the official crate does not.

use polyseed::{Language, Polyseed, PolyseedError};
use zeroize::Zeroizing;

/// English seed phrase from test vectors.
fn english_seed_phrase() -> Zeroizing<String> {
    Zeroizing::new(
        "raven tail swear infant grief assist regular lamp \
         duck valid someone little harsh puppy airport language"
            .to_string(),
    )
}

/// Japanese test vector entropy.
fn japanese_entropy() -> Zeroizing<[u8; 32]> {
    let mut buf = [0u8; 32];
    let bytes =
        hex::decode("94e6665518a6286c6e3ba508a2279eb62b771f00000000000000000000000000").unwrap();
    buf.copy_from_slice(&bytes);
    Zeroizing::new(buf)
}

/// Japanese test vector birthday (decoded timestamp).
const JAPANESE_BIRTHDAY: u64 = 1679318722;

/// Korean test vector entropy.
fn korean_entropy() -> Zeroizing<[u8; 32]> {
    let mut buf = [0u8; 32];
    let bytes =
        hex::decode("684663fda420298f42ed94b2c512ed38ddf12b00000000000000000000000000").unwrap();
    buf.copy_from_slice(&bytes);
    Zeroizing::new(buf)
}

/// Korean test vector birthday (decoded timestamp).
const KOREAN_BIRTHDAY: u64 = 1679317073;

#[test]
#[ignore = "official crate joins Japanese words with ASCII spaces and emits NFD, not U+3000 and NFC"]
fn gap7_no_nfc_output_composition() {
    let ja_seed =
        Polyseed::from(Language::Japanese, 0, JAPANESE_BIRTHDAY, japanese_entropy()).unwrap();

    let output = ja_seed.to_string();

    let ideographic_space = '\u{3000}';
    let uses_ascii_space = output.contains(' ');
    let uses_ideographic_space = output.contains(ideographic_space);

    // Now uses ideographic spaces for Japanese
    assert!(
        !uses_ascii_space,
        "Rust to_string() no longer uses ASCII spaces for Japanese"
    );
    assert!(
        uses_ideographic_space,
        "Rust to_string() now uses ideographic spaces for Japanese"
    );

    // Split by ideographic space to count words
    let word_count: usize = output.split(ideographic_space).count();
    assert_eq!(word_count, 16, "Japanese seed has 16 words");

    // NFC composition means no combining marks
    let has_combining_marks = output.chars().any(|c| c == '\u{3099}' || c == '\u{309A}');
    assert!(
        !has_combining_marks,
        "Rust output is NFC-composed, no combining marks"
    );
}

#[test]
fn gap7_korean_roundtrip_ascii_spaces() {
    let ko_seed = Polyseed::from(Language::Korean, 0, KOREAN_BIRTHDAY, korean_entropy()).unwrap();

    let output = ko_seed.to_string();

    // Korean uses ASCII spaces (unlike Japanese's ideographic spaces)
    assert!(
        !output.contains('\u{3000}'),
        "Korean output uses ASCII spaces"
    );
    assert_eq!(output.split(' ').count(), 16, "Korean seed has 16 words");

    let parsed = Polyseed::from_string(Language::Korean, output.clone()).unwrap();
    assert_eq!(parsed.entropy(), ko_seed.entropy());
    assert_eq!(parsed.birthday(), ko_seed.birthday());
}

#[test]
#[ignore = "official crate joins Japanese words with ASCII spaces and emits NFD, not U+3000 and NFC"]
fn gap_roundtrip_differences_with_c_reference() {
    let ja_seed =
        Polyseed::from(Language::Japanese, 0, JAPANESE_BIRTHDAY, japanese_entropy()).unwrap();

    let rust_output = ja_seed.to_string();

    // Now uses ideographic spaces and NFC composition, matching C reference
    assert!(
        rust_output.contains('\u{3000}'),
        "Rust output now contains ideographic spaces"
    );
    assert!(
        !rust_output.contains(' '),
        "Rust output no longer uses ASCII spaces for Japanese"
    );

    let has_nfd_marks = rust_output
        .chars()
        .any(|c| c == '\u{3099}' || c == '\u{309A}');
    assert!(
        !has_nfd_marks,
        "Rust output is NFC-composed, no combining marks"
    );

    // English round-trip IS identical (ASCII only, no Unicode issues)
    let en_phrase = english_seed_phrase();
    let en_seed = Polyseed::from_string(Language::English, en_phrase.clone()).unwrap();
    let en_output = en_seed.to_string();
    assert_eq!(
        *en_output, *en_phrase,
        "English round-trip IS identical (ASCII only, no Unicode issues)"
    );

    // Round-trip for Japanese via from_string + to_string
    let ja_phrase = rust_output.clone();
    let ja_seed2 = Polyseed::from_string(Language::Japanese, ja_phrase.clone()).unwrap();
    let ja_output2 = ja_seed2.to_string();
    assert_eq!(
        *ja_output2, *ja_phrase,
        "Japanese round-trip with ideographic-space NFC phrases IS consistent"
    );
}

#[test]
fn summary_api_inventory() {
    // Verify the API shape by exercising every public method. The vendored
    // inventory also listed is_encrypted, from_string_auto, the Coin enum and
    // PolyseedError::MultipleLanguagesMatch, which the official crate lacks.
    let seed = Polyseed::from_string(Language::English, english_seed_phrase()).unwrap();
    let _birthday: u64 = seed.birthday();
    let _features: u8 = seed.features();
    let _entropy: &Zeroizing<[u8; 32]> = seed.entropy();
    let _key: Zeroizing<[u8; 32]> = seed.key();
    let _phrase: Zeroizing<String> = seed.to_string();

    // Verify error types exist:
    let _: PolyseedError = PolyseedError::InvalidSeed;
    let _: PolyseedError = PolyseedError::InvalidEntropy;
    let _: PolyseedError = PolyseedError::InvalidChecksum;
    let _: PolyseedError = PolyseedError::UnsupportedFeatures;

    // Verify Language enum variants:
    let _langs = [
        Language::English,
        Language::Spanish,
        Language::French,
        Language::Italian,
        Language::Japanese,
        Language::Korean,
        Language::Czech,
        Language::Portuguese,
        Language::ChineseSimplified,
        Language::ChineseTraditional,
    ];
}
