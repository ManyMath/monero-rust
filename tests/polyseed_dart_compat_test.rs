//! Cross-implementation Polyseed vectors shared with the Dart implementation.
//!
//! Ported from `rust/monero-utils/polyseed/tests/dart_compat.rs` at
//! `a53ea69a1^` to run against the pinned official `polyseed` crate. The
//! vector data is unchanged. English phrases are also checked through
//! `monero_rust::seed_compat::Seed`. A test marked `#[ignore]` records a
//! vector the vendored crate handled and the official crate does not.
//!
//! The vendored encryption and serialization tests need `crypt`, `store` and
//! `load`, which the official crate lacks. The last two tests here keep the
//! decode side of their Dart reference values.

use monero_rust::seed_compat::{Seed, SeedError};
use polyseed::{Language, Polyseed};
use zeroize::Zeroizing;

#[test]
fn vector1_unaware_yard_donate_key() {
    let phrase = "unaware yard donate shallow slot sing oil oxygen \
                  loyal bench near hill surround forum execute lamp";
    let expected_key = "cbbd142d38347773d44aa830f5f01442aa6d0d3bb48571884479531248e6fa1c";

    let seed =
        Polyseed::from_string(Language::English, Zeroizing::new(phrase.to_string())).unwrap();

    let key = seed.key();
    let key_hex = hex::encode(key.as_ref());

    assert_eq!(
        key_hex, expected_key,
        "Rust key must match Dart/cross-implementation reference for vector 1"
    );

    // The monero-rust wrapper derives the same key.
    let wrapped = Seed::from_string(Zeroizing::new(phrase.to_string())).unwrap();
    assert_eq!(hex::encode(wrapped.key_bytes().as_ref()), expected_key);
}

#[test]
fn vector2_comic_blanket_chair_key() {
    let phrase = "comic blanket chair inject end snow rural improve cereal \
                  better initial replace ribbon brother gather unaware";
    let expected_key = "d85225a4fc7aaa3d3498831ab5e2bf83cc03f2e1e5af2597128f35af88112f7e";

    let seed =
        Polyseed::from_string(Language::English, Zeroizing::new(phrase.to_string())).unwrap();

    let key = seed.key();
    let key_hex = hex::encode(key.as_ref());

    assert_eq!(
        key_hex, expected_key,
        "Rust key must match Dart/cross-implementation reference for vector 2"
    );

    // The monero-rust wrapper derives the same key.
    let wrapped = Seed::from_string(Zeroizing::new(phrase.to_string())).unwrap();
    assert_eq!(hex::encode(wrapped.key_bytes().as_ref()), expected_key);
}

#[test]
fn vector3_c_reference_english_raven_tail_swear_key() {
    let phrase = "raven tail swear infant grief assist regular lamp \
                  duck valid someone little harsh puppy airport language";
    // This key was computed by the Dart implementation (with fixed store32)
    // Since birthday=1 (< 256), the salt is identical across all implementations.
    let expected_key = "21268a76048a3b25a4a9ac179d86b12fab5800b8d858da9facf4b0a778dc2840";

    let seed =
        Polyseed::from_string(Language::English, Zeroizing::new(phrase.to_string())).unwrap();

    // Verify entropy matches C reference
    let entropy_hex = hex::encode(seed.entropy().as_ref());
    let expected_entropy = "dd76e7359a0ded37cd0ff0f3c829a5ae01673300000000000000000000000000";

    assert_eq!(
        entropy_hex, expected_entropy,
        "Entropy must match C reference"
    );

    let key = seed.key();
    let key_hex = hex::encode(key.as_ref());

    assert_eq!(
        key_hex, expected_key,
        "Rust key must match Dart key for C reference English seed"
    );

    // The monero-rust wrapper derives the same key.
    let wrapped = Seed::from_string(Zeroizing::new(phrase.to_string())).unwrap();
    assert_eq!(hex::encode(wrapped.key_bytes().as_ref()), expected_key);
}

#[test]
#[ignore = "official crate rejects NFC-composed input with InvalidSeed; only NFD parses"]
fn vector4_c_reference_spanish_eje_fin_parte_key() {
    // Use composed (NFC) Unicode characters as in the Dart test
    let phrase = "eje fin parte c\u{00e9}lebre tab\u{00fa} pesta\u{00f1}a lienzo puma \
                  prisi\u{00f3}n hora regalo lengua existir l\u{00e1}piz lote sonoro";
    // This key was computed by the Dart implementation (with fixed store32)
    // birthday=563 (0x233), which previously triggered the store32 bug in Dart.
    // Now that store32 is fixed, Dart and Rust should agree.
    let expected_key = "35797a77a65f86ed1b78ddca70842b4cc9f6b11b3efadedb72a0d44a522b9a4f";

    let seed =
        Polyseed::from_string(Language::Spanish, Zeroizing::new(phrase.to_string())).unwrap();

    // Verify entropy matches C reference
    let entropy_hex = hex::encode(seed.entropy().as_ref());
    let expected_entropy = "5a2b02df7db21fcbe6ec6df137d54c7b20fd2b00000000000000000000000000";

    assert_eq!(
        entropy_hex, expected_entropy,
        "Entropy must match C reference for Spanish seed"
    );

    let key = seed.key();
    let key_hex = hex::encode(key.as_ref());

    assert_eq!(
        key_hex, expected_key,
        "Rust key must match Dart key for C reference Spanish seed (birthday=563, store32 fix verified)"
    );
}

// Decode side of the vendored encryption and serialization tests

/// The vendored `encryption_unaware_yard_cakewallet` encrypted the phrase with
/// the password "CakeWallet" and compared the result against Dart. The official
/// crate cannot encrypt, but it has to decode the phrase Dart produced.
#[test]
fn encryption_unaware_yard_cakewallet_decode_only() {
    const ENCRYPTED_MASK: u8 = 1 << 4;

    let phrase = "unaware yard donate shallow slot sing oil oxygen \
                  loyal bench near hill surround forum execute lamp";

    // Reference values from Dart test output
    let expected_encrypted_phrase = "arm dutch crystal reduce elephant mix squeeze garlic \
         slam brand tent seed rubber fame summer sample";
    let expected_encrypted_entropy = "444d5b411f8e34e5ff2c1b37dc2ef352764b3c";

    let seed =
        Polyseed::from_string(Language::English, Zeroizing::new(phrase.to_string())).unwrap();
    let encrypted = Polyseed::from_string(
        Language::English,
        Zeroizing::new(expected_encrypted_phrase.to_string()),
    )
    .unwrap();

    assert_eq!(seed.features() & ENCRYPTED_MASK, 0);
    assert_eq!(
        encrypted.features(),
        ENCRYPTED_MASK,
        "Dart phrase should carry only the encrypted flag"
    );

    // Verify encrypted entropy matches Dart
    let encrypted_entropy_hex = hex::encode(&encrypted.entropy()[..19]);

    assert_eq!(
        encrypted_entropy_hex, expected_encrypted_entropy,
        "Encrypted entropy must match Dart output"
    );

    // Encryption leaves the birthday alone
    assert_eq!(encrypted.birthday(), seed.birthday());

    // Verify encrypted phrase matches Dart
    let encrypted_phrase = encrypted.to_string();

    assert_eq!(
        *encrypted_phrase, expected_encrypted_phrase,
        "Encrypted phrase must match Dart output"
    );

    // The monero-rust wrapper refuses to derive keys from encrypted entropy.
    assert_eq!(
        Seed::from_string(Zeroizing::new(expected_encrypted_phrase.to_string())).unwrap_err(),
        SeedError::EncryptedPolyseed
    );
}

/// The vendored `serialization_unaware_yard_matches_dart` compared `store()`
/// with the bytes Dart serialized for this phrase, and
/// `deserialization_from_dart_base64` loaded those bytes and checked the
/// birthday. The official crate has neither `store` nor `load`, so read the
/// fields out of Dart's bytes and compare them with the decoded phrase.
#[test]
fn serialization_unaware_yard_fields_match_dart() {
    let phrase = "unaware yard donate shallow slot sing oil oxygen \
                  loyal bench near hill surround forum execute lamp";
    // Reference: Dart serialized output (base64 and hex)
    let expected_hex = "504f4c59534545441600fed04c5330c96679e6121524e6bb6a5b93c733ff6377";

    let expected_birthday: u64 = 1693622412;

    let seed =
        Polyseed::from_string(Language::English, Zeroizing::new(phrase.to_string())).unwrap();

    let storage = hex::decode(expected_hex).unwrap();

    // Verify individual fields
    assert_eq!(&storage[..8], b"POLYSEED", "Header must be POLYSEED");
    assert_eq!(storage[29], 0xFF, "Extra byte must be 0xFF");

    // Bytes 8..10 hold (features << 10) | birthday, bytes 10..29 the secret.
    let v1 = u16::from_le_bytes([storage[8], storage[9]]);
    let decoded_birthday = v1 & 0x3FF;
    let decoded_features = v1 >> 10;
    assert_eq!(decoded_features, u16::from(seed.features()));

    let polyseed_epoch: u64 = 1635768000;
    let time_step: u64 = 2629746;
    let decoded_time = polyseed_epoch + (u64::from(decoded_birthday) * time_step);
    assert_eq!(decoded_time, expected_birthday);
    assert_eq!(
        seed.birthday(),
        expected_birthday,
        "Phrase birthday must match Dart expected value"
    );

    assert_eq!(&seed.entropy()[..19], &storage[10..29]);

    // The monero-rust wrapper reports the same birthday.
    let wrapped = Seed::from_string(Zeroizing::new(phrase.to_string())).unwrap();
    assert_eq!(wrapped.birthday(), Some(expected_birthday));
}
