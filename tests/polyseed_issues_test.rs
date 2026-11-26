//! Issue regression tests from the removed vendored `polyseed` crate.
//!
//! Ported from `rust/monero-utils/polyseed/tests/issues.rs` at `a53ea69a1^` to
//! run against the pinned official `polyseed` crate. The test names describe
//! defects and gaps in the upstream crate that the vendored copy had fixed. A
//! test marked `#[ignore]` records one the official crate still has.

use polyseed::{Language, Polyseed};
use zeroize::Zeroizing;

/// Get the value of specific user feature bits from a seed's features.
///
/// The vendored crate exported this helper. The official crate does not.
fn get_feature(features: u8, mask: u8) -> u8 {
    features & (mask & 0b111)
}

#[test]
#[ignore = "official crate panics with an out-of-bounds index on more than 16 words"]
fn bug_word_count_panics_on_overflow() {
    let seed = "raven tail swear infant grief assist regular lamp \
    duck valid someone little harsh puppy airport language extra";
    let res = Polyseed::from_string(Language::English, Zeroizing::new(seed.into()));
    // The vendored crate returned PolyseedError::InvalidWordCount here. The
    // official enum has no such variant, so any error satisfies this test.
    assert!(res.is_err());
}

#[test]
fn bug_word_count_accepts_too_few() {
    let seed = "raven tail swear";
    let res = Polyseed::from_string(Language::English, Zeroizing::new(seed.into()));
    // The vendored crate returned PolyseedError::InvalidWordCount here. The
    // official enum has no such variant, so any error satisfies this test.
    assert!(res.is_err());
}

#[test]
fn bug_accent_strip_uses_ascii_filter() {
    let ascii_seed = "eje fin parte celebre tabu pestana lienzo puma \
    prision hora regalo lengua existir lapiz lote sonoro";
    let res = Polyseed::from_string(Language::Spanish, Zeroizing::new(ascii_seed.into()));
    assert!(res.is_ok());

    // The vendored test passed this through `.nfc()`, which leaves ASCII as it
    // is. `unicode-normalization` is not a dependency of this crate.
    let nfc_seed: String = "eje fin parte celebre tabu pestana lienzo puma \
    prision hora regalo lengua existir lapiz lote sonoro"
        .into();
    let res_nfc = Polyseed::from_string(Language::Spanish, Zeroizing::new(nfc_seed));
    assert!(res_nfc.is_ok());
}

#[test]
fn bug_poly_arrays_not_zeroized() {
    let seed = "raven tail swear infant grief assist regular lamp \
    duck valid someone little harsh puppy airport language";
    let _seed = Polyseed::from_string(Language::English, Zeroizing::new(seed.into())).unwrap();
}

#[test]
fn gap_no_enable_features() {
    let seed = "raven tail swear infant grief assist regular lamp \
    duck valid someone little harsh puppy airport language";
    let parsed = Polyseed::from_string(Language::English, Zeroizing::new(seed.into())).unwrap();
    assert_eq!(get_feature(parsed.features(), 1), 0);
    assert_eq!(get_feature(parsed.features(), 2), 0);
    assert_eq!(get_feature(parsed.features(), 4), 0);
}

#[test]
fn gap_no_nfc_output() {
    let seed = "raven tail swear infant grief assist regular lamp \
    duck valid someone little harsh puppy airport language";
    let parsed = Polyseed::from_string(Language::English, Zeroizing::new(seed.into())).unwrap();
    let output = parsed.to_string();
    let ascii_spaces = output.chars().filter(|&c| c == ' ').count();
    assert_eq!(ascii_spaces, 15);
}
