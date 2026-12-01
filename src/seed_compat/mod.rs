//! Monero seed handling, ported from the vendored serai mirror.
//!
//! Wraps classic (25-word) seeds and 16-word polyseeds behind one type,
//! including Monero's seed-offset passphrase mechanism.

#![allow(dead_code)]

use core::fmt;

use rand_core::{CryptoRng, RngCore};
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

use thiserror::Error;

pub(crate) mod classic;
use classic::{ClassicSeed, CLASSIC_SEED_LENGTH, CLASSIC_SEED_LENGTH_WITH_CHECKSUM};

/// Polyseed carries 150 secret bits: 18 full bytes and the low 6 bits of a 19th.
const POLYSEED_SECRET_BYTES: usize = 19;
const POLYSEED_LAST_SECRET_BYTE_MASK: u8 = 0x3f;
/// Feature bit marking a Polyseed whose entropy is encrypted with a password.
const POLYSEED_ENCRYPTED_FEATURE: u8 = 1 << 4;
const POLYSEED_WORD_COUNT: usize = 16;
/// Every language the official crate ships, tried in this order on import.
/// English is first so an English phrase keeps its language when another
/// wordlist decodes it to the same seed.
const POLYSEED_LANGUAGES: [polyseed::Language; 10] = [
    polyseed::Language::English,
    polyseed::Language::Spanish,
    polyseed::Language::French,
    polyseed::Language::Italian,
    polyseed::Language::Japanese,
    polyseed::Language::Korean,
    polyseed::Language::Czech,
    polyseed::Language::Portuguese,
    polyseed::Language::ChineseSimplified,
    polyseed::Language::ChineseTraditional,
];

/// Error when decoding a seed.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Error)]
pub enum SeedError {
    #[error("invalid number of words in seed")]
    InvalidSeedLength,
    #[error("unknown language")]
    UnknownLanguage,
    #[error("invalid checksum")]
    InvalidChecksum,
    #[error("invalid seed")]
    InvalidSeed,
    #[error("encrypted Polyseed is not supported; decrypt it with a Polyseed-compatible tool before importing")]
    EncryptedPolyseed,
    #[error("Polyseed is valid in more than one language and each gives a different wallet")]
    AmbiguousPolyseedLanguage,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Language {
    Chinese,
    English,
    Dutch,
    French,
    Spanish,
    German,
    Italian,
    Portuguese,
    Japanese,
    Russian,
    Esperanto,
    Lojban,
    EnglishOld,
}

/// A Monero seed.
#[derive(Clone, PartialEq, Eq, Zeroize, ZeroizeOnDrop)]
pub enum Seed {
    Classic(ClassicSeed),
    Polyseed(polyseed::Polyseed),
}

impl fmt::Debug for Seed {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Seed::Classic(_) => f.debug_struct("Seed::Classic").finish_non_exhaustive(),
            Seed::Polyseed(_) => f.debug_struct("Seed::Polyseed").finish_non_exhaustive(),
        }
    }
}

/// NFKD-normalise a phrase, as the reference Polyseed decoder does.
///
/// The official crate compares words byte-for-byte against NFKD wordlists, so
/// the NFC text that keyboards and other wallets produce does not decode there
/// in Spanish, French, Japanese or Korean.
fn nfkd(words: Zeroizing<String>) -> Zeroizing<String> {
    use unicode_normalization::UnicodeNormalization;
    if words.is_ascii() {
        return words;
    }
    // Size the buffer first: a growing String reallocates and would leave seed
    // words behind in freed memory.
    let len = words.nfkd().map(char::len_utf8).sum();
    let mut normalised = Zeroizing::new(String::with_capacity(len));
    normalised.extend(words.nfkd());
    normalised
}

/// Decode a 16-word Polyseed written in any of `POLYSEED_LANGUAGES`.
///
/// A phrase can be made of words that several wordlists contain. It is accepted
/// when exactly one language gives a valid checksum, or when every language
/// that does gives the same seed. Otherwise the wallet it names depends on the
/// language, so it is rejected instead of guessing.
fn polyseed_from_words(words: Zeroizing<String>) -> Result<polyseed::Polyseed, SeedError> {
    use polyseed::{Polyseed, PolyseedError};

    let words = nfkd(words);
    // Normalising can add whitespace (U+00B4 becomes a space and an accent),
    // and the crate indexes a fixed array by word position.
    if words.split_whitespace().count() != POLYSEED_WORD_COUNT {
        return Err(SeedError::InvalidSeed);
    }

    let mut found: Option<Polyseed> = None;
    // A language whose checksum is valid but whose seed the crate cannot
    // represent (reserved feature bits) is still a competing reading.
    let mut unsupported = false;
    for language in POLYSEED_LANGUAGES {
        match Polyseed::from_string(language, words.clone()) {
            Ok(seed) => match &found {
                None => found = Some(seed),
                Some(first)
                    if first.entropy() == seed.entropy()
                        && first.birthday() == seed.birthday()
                        && first.features() == seed.features() => {}
                Some(_) => return Err(SeedError::AmbiguousPolyseedLanguage),
            },
            Err(PolyseedError::InvalidSeed | PolyseedError::InvalidChecksum) => {}
            Err(_) => unsupported = true,
        }
    }
    match found {
        Some(_) if unsupported => Err(SeedError::AmbiguousPolyseedLanguage),
        Some(seed) => Ok(seed),
        None => Err(SeedError::InvalidSeed),
    }
}

impl Seed {
    /// Create a new seed.
    pub fn new<R: RngCore + CryptoRng>(rng: &mut R, lang: Language) -> Seed {
        Seed::Classic(ClassicSeed::new(rng, lang))
    }

    /// Create a new polyseed using the native or browser clock. If the host
    /// clock is unavailable, record an unknown birthday for a conservative scan.
    pub fn new_polyseed<R: RngCore + CryptoRng>(rng: &mut R) -> Seed {
        use polyseed::{Language, Polyseed};
        // `Polyseed::new` reads `SystemTime` under the crate's `std` feature,
        // which panics on wasm32-unknown-unknown, and records birthday 0 without
        // it. Build the seed from parts so the birthday comes from our clock.
        let mut entropy = Zeroizing::new([0u8; 32]);
        rng.fill_bytes(entropy.as_mut());
        entropy[POLYSEED_SECRET_BYTES..].fill(0);
        entropy[POLYSEED_SECRET_BYTES - 1] &= POLYSEED_LAST_SECRET_BYTE_MASK;
        Seed::Polyseed(
            Polyseed::from(
                Language::English,
                0,
                crate::wallet_state::current_time_secs().unwrap_or(0),
                entropy,
            )
            .expect("masked entropy without feature bits is a valid Polyseed"),
        )
    }

    /// Parse a seed from a String.
    ///
    /// A 16-word Polyseed may be in any language the official crate ships; the
    /// language is detected and kept, so `to_string` returns the phrase in it.
    pub fn from_string(words: Zeroizing<String>) -> Result<Seed, SeedError> {
        let word_count = words.split_whitespace().count();
        match word_count {
            POLYSEED_WORD_COUNT => {
                let seed = polyseed_from_words(words)?;
                // A classic seed-offset passphrase does not decrypt Polyseed.
                // Never silently derive a different wallet from encrypted entropy.
                // The crate parses an encrypted seed without error, so check the
                // feature bit here.
                if seed.features() & POLYSEED_ENCRYPTED_FEATURE != 0 {
                    return Err(SeedError::EncryptedPolyseed);
                }
                Ok(Seed::Polyseed(seed))
            }
            CLASSIC_SEED_LENGTH | CLASSIC_SEED_LENGTH_WITH_CHECKSUM => {
                ClassicSeed::from_string(words).map(Seed::Classic)
            }
            _ => Err(SeedError::InvalidSeedLength)?,
        }
    }

    /// Create a Seed from entropy.
    pub fn from_entropy(lang: Language, entropy: Zeroizing<[u8; 32]>) -> Option<Seed> {
        ClassicSeed::from_entropy(lang, entropy).map(Seed::Classic)
    }

    /// Convert a seed to a String.
    ///
    /// A Polyseed comes back in the language it was imported in, in the
    /// wordlist's own form: NFKD, with one ASCII space between words.
    pub fn to_string(&self) -> Zeroizing<String> {
        match self {
            Seed::Classic(seed) => seed.to_string(),
            Seed::Polyseed(seed) => seed.to_string(),
        }
    }

    /// Return the entropy for this seed.
    pub fn entropy(&self) -> Zeroizing<[u8; 32]> {
        match self {
            Seed::Classic(seed) => seed.entropy(),
            Seed::Polyseed(seed) => seed.entropy().clone(),
        }
    }

    /// Return the key bytes for this seed (entropy for Classic, PBKDF2-derived for Polyseed).
    pub fn key_bytes(&self) -> Zeroizing<[u8; 32]> {
        match self {
            Seed::Classic(seed) => seed.entropy(),
            Seed::Polyseed(seed) => seed.key(),
        }
    }

    /// Return the key bytes with an optional seed offset passphrase.
    ///
    /// This implements Monero's seed offset mechanism (`cryptonote::decrypt_key`):
    /// `final_key = base_key - cn_slow_hash(passphrase)` (ed25519 scalar subtraction).
    /// The offset applies to both Classic (25-word) and Polyseed (16-word) seeds.
    /// When the passphrase is empty, this returns the same result as `key_bytes()`.
    pub fn key_bytes_with_passphrase(&self, passphrase: &str) -> Zeroizing<[u8; 32]> {
        let base_key = self.key_bytes();
        if passphrase.is_empty() {
            return base_key;
        }

        // Monero's decrypt_key: sc_sub(key, key, cn_slow_hash(passphrase))
        use curve25519_dalek::scalar::Scalar;
        let hash = cuprate_cryptonight::cryptonight_hash_v0(passphrase.as_bytes());
        let key_scalar = Scalar::from_bytes_mod_order(*base_key);
        let hash_scalar = Scalar::from_bytes_mod_order(hash);
        let result = key_scalar - hash_scalar;
        Zeroizing::new(result.to_bytes())
    }

    /// Return the birthday (creation timestamp) for this seed.
    pub fn birthday(&self) -> Option<u64> {
        match self {
            Seed::Classic(_) => None,
            Seed::Polyseed(seed) => Some(seed.birthday()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // wasm-bindgen-test-runner runs only wasm_bindgen_test functions.
    #[cfg(target_arch = "wasm32")]
    use wasm_bindgen_test::wasm_bindgen_test as test;

    // The official crate cannot encrypt, so these are fixed synthetic vectors:
    // the second phrase is the first encrypted with the password "CakeWallet".
    const PLAIN_POLYSEED: &str = "unaware yard donate shallow slot sing oil oxygen loyal bench near hill surround forum execute lamp";
    const ENCRYPTED_POLYSEED: &str = "arm dutch crystal reduce elephant mix squeeze garlic slam brand tent seed rubber fame summer sample";

    /// The ported seed handling must keep matching the captured wallet vectors.
    #[test]
    fn classic_seed_matches_vectors() {
        let mnemonic = "hemlock jubilee eden hacksaw boil superior inroads epoxy exhale orders cavernous second brunt saved richly lower upgrade hitched launching deepest mostly playful layout lower eden";
        let seed = Seed::from_string(Zeroizing::new(mnemonic.to_string())).unwrap();
        assert_eq!(
            hex::encode(&*seed.entropy()),
            "29adefc8f67515b4b4bf48031780ab9d071d24f8a674b879ce7f245c37523807"
        );
        assert_eq!(seed.key_bytes(), seed.entropy());
        assert_eq!(seed.key_bytes_with_passphrase(""), seed.key_bytes());
        assert_ne!(seed.key_bytes_with_passphrase("hunter2"), seed.key_bytes());
        assert_eq!(&*seed.to_string(), mnemonic);
        assert_eq!(seed.birthday(), None);
    }

    #[test]
    fn polyseed_roundtrip() {
        use rand_core::SeedableRng;

        let mut rng = rand_chacha::ChaCha20Rng::seed_from_u64(7);
        let ported = Seed::new_polyseed(&mut rng);
        let words = ported.to_string();
        assert_eq!(words.split_whitespace().count(), 16);

        let reparsed = Seed::from_string(words).unwrap();
        assert_eq!(reparsed.entropy(), ported.entropy());
        assert_eq!(reparsed.key_bytes(), ported.key_bytes());
        assert!(ported.birthday().is_some());
    }

    #[test]
    fn classic_generation_roundtrips() {
        use rand_core::SeedableRng;
        let mut rng = rand_chacha::ChaCha20Rng::seed_from_u64(11);
        let seed = Seed::new(&mut rng, Language::English);
        let words = seed.to_string();
        assert_eq!(words.split_whitespace().count(), 25);
        let reparsed = Seed::from_string(words).unwrap();
        assert_eq!(reparsed.entropy(), seed.entropy());
    }

    #[test]
    fn encrypted_polyseed_is_rejected_before_wallet_derivation() {
        let words = PLAIN_POLYSEED;
        let encrypted = ENCRYPTED_POLYSEED;
        assert!(crate::scanner::derive_address(words, crate::Network::Mainnet, "").is_ok());
        assert_eq!(
            Seed::from_string(Zeroizing::new(encrypted.into())).unwrap_err(),
            SeedError::EncryptedPolyseed
        );
        for passphrase in ["", "CakeWallet", "wrong"] {
            assert!(
                crate::scanner::derive_address(encrypted, crate::Network::Mainnet, passphrase)
                    .is_err()
            );
            assert!(
                crate::scanner::derive_keys(encrypted, crate::Network::Mainnet, passphrase)
                    .is_err()
            );
        }
    }

    #[test]
    fn generated_polyseed_birthday_uses_the_host_clock() {
        use rand_core::SeedableRng;
        let before = crate::wallet_state::current_time_secs().unwrap();
        let mut rng = rand_chacha::ChaCha20Rng::seed_from_u64(7);
        let seed = Seed::new_polyseed(&mut rng);
        let after = crate::wallet_state::current_time_secs().unwrap();
        let birthday = seed.birthday().unwrap();
        // Polyseed encodes whole months, rounding the supplied timestamp down.
        assert!(birthday <= after);
        assert!(birthday > before.saturating_sub(2_629_746));
        assert_eq!(
            Seed::from_string(seed.to_string()).unwrap().birthday(),
            Some(birthday)
        );
    }

    // The tests below pin the behaviour of the pinned `polyseed` revision that
    // the constants copied from it assume. If one fails after a bump, re-read
    // upstream before touching the constant.

    /// `from_string` rejects encrypted seeds itself only because upstream
    /// parses them without error. Fails if upstream starts rejecting them.
    #[test]
    fn upstream_polyseed_still_parses_encrypted_seeds() {
        use polyseed::{Language, Polyseed};
        let parse =
            |words: &str| Polyseed::from_string(Language::English, Zeroizing::new(words.into()));
        let encrypted = parse(ENCRYPTED_POLYSEED).expect(
            "upstream now rejects encrypted Polyseeds itself; the wrapper's own \
             POLYSEED_ENCRYPTED_FEATURE check can be revisited",
        );
        assert_eq!(encrypted.features(), 16);
        assert_eq!(encrypted.features(), POLYSEED_ENCRYPTED_FEATURE);
        let plain = parse(PLAIN_POLYSEED).unwrap();
        assert_eq!(plain.features() & POLYSEED_ENCRYPTED_FEATURE, 0);
    }

    /// `new_polyseed` masks random bytes down to the 150 secret bits and then
    /// expects `Polyseed::from` to succeed. The mask must be neither wider than
    /// upstream accepts (a panic) nor narrower (lost entropy).
    #[test]
    fn upstream_polyseed_entropy_mask_is_exact() {
        use polyseed::{Language, Polyseed};
        let from =
            |entropy: [u8; 32]| Polyseed::from(Language::English, 0, 0, Zeroizing::new(entropy));

        let mut all_secret_bits = [0u8; 32];
        all_secret_bits[..POLYSEED_SECRET_BYTES].fill(0xff);
        all_secret_bits[POLYSEED_SECRET_BYTES - 1] = POLYSEED_LAST_SECRET_BYTE_MASK;
        assert_eq!(
            (POLYSEED_SECRET_BYTES, POLYSEED_LAST_SECRET_BYTE_MASK),
            (19, 0x3f)
        );
        let seed =
            from(all_secret_bits).expect("upstream accepts fewer secret bits than the mask keeps");
        // Every one of those bits is carried by the words, not dropped.
        let reparsed = Polyseed::from_string(Language::English, seed.to_string()).unwrap();
        assert_eq!(**reparsed.entropy(), all_secret_bits);

        for (byte, bit) in [(18, 0x40), (18, 0x80), (19, 0x01), (31, 0x80)] {
            let mut entropy = all_secret_bits;
            entropy[byte] |= bit;
            assert!(
                from(entropy).is_err(),
                "upstream accepts entropy bit {bit:#04x} of byte {byte}, outside the mask"
            );
        }
    }

    /// `new_polyseed` passes the host clock, or 0 when there is none, to
    /// `Polyseed::from` with no features. The birthday must come back rounded
    /// down by less than one Polyseed time step, and 0 must mean the earliest
    /// birthday rather than an error.
    #[test]
    fn upstream_polyseed_from_keeps_the_birthday_within_one_step() {
        use polyseed::{Language, Polyseed};
        const POLYSEED_EPOCH: u64 = 1_635_768_000;
        const POLYSEED_TIME_STEP: u64 = 2_629_746;
        let from =
            |birthday| Polyseed::from(Language::English, 0, birthday, Zeroizing::new([0; 32]));
        for birthday in [POLYSEED_EPOCH, 1_700_000_000, 1_795_000_000, 2_000_000_000] {
            let seed = from(birthday).unwrap();
            assert_eq!(seed.features(), 0);
            assert!(seed.birthday() <= birthday);
            assert!(birthday - seed.birthday() < POLYSEED_TIME_STEP);
            let reparsed = Polyseed::from_string(Language::English, seed.to_string()).unwrap();
            assert_eq!(reparsed.birthday(), seed.birthday());
        }
        assert_eq!(from(0).unwrap().birthday(), POLYSEED_EPOCH);
    }

    // Polyseed in other languages.

    /// One seed per language from the removed vendored crate's test table:
    /// language, phrase, entropy and creation time. The English and Spanish
    /// seeds are the reference C library's own test seeds. The phrases are
    /// NFC, the way wallets show them, and the Japanese one mixes ideographic
    /// and ASCII spaces.
    const POLYSEED_LANGUAGE_VECTORS: [(polyseed::Language, &str, &str, u64); 10] = [
        (
            polyseed::Language::English,
            "raven tail swear infant grief assist regular lamp duck valid someone little harsh puppy airport language",
            "dd76e7359a0ded37cd0ff0f3c829a5ae01673300000000000000000000000000",
            1_638_446_400,
        ),
        (
            polyseed::Language::Spanish,
            "eje fin parte célebre tabú pestaña lienzo puma prisión hora regalo lengua existir lápiz lote sonoro",
            "5a2b02df7db21fcbe6ec6df137d54c7b20fd2b00000000000000000000000000",
            3_118_651_200,
        ),
        (
            polyseed::Language::French,
            "valable arracher décaler jeudi amusant dresser mener épaissir risible prouesse réserve ampleur ajuster muter caméra enchère",
            "11cfd870324b26657342c37360c424a14a050b00000000000000000000000000",
            1_679_314_966,
        ),
        (
            polyseed::Language::Italian,
            "caduco midollo copione meninge isotopo illogico riflesso tartaruga fermento olandese normale tristezza episodio voragine forbito achille",
            "7ecc57c9b4652d4e31428f62bec91cfd55500600000000000000000000000000",
            1_679_316_358,
        ),
        (
            polyseed::Language::Portuguese,
            "caverna custear azedo adeus senador apertada sedoso omitir sujeito aurora videira molho cartaz gesso dentista tapar",
            "45473063711376cae38f1b3eba18c874124e1d00000000000000000000000000",
            1_679_316_657,
        ),
        (
            polyseed::Language::Czech,
            "usmrtit nora dotaz komunita zavalit funkce mzda sotva akce vesta kabel herna stodola uvolnit ustrnout email",
            "7ac8a4efd62d9c3c4c02e350d32326df37821c00000000000000000000000000",
            1_679_316_898,
        ),
        (
            polyseed::Language::Korean,
            "전망 선풍기 국제 무궁화 설사 기름 이론적 해안 절망 예선 지우개 보관 절망 말기 시각 귀신",
            "684663fda420298f42ed94b2c512ed38ddf12b00000000000000000000000000",
            1_679_317_073,
        ),
        (
            polyseed::Language::Japanese,
            "うちあわせ　ちつじょ　つごう　しはい　けんこう　とおる　てみやげ　はんとし　たんとう といれ　おさない　おさえる　むかう　ぬぐう　なふだ　せまる",
            "94e6665518a6286c6e3ba508a2279eb62b771f00000000000000000000000000",
            1_679_318_722,
        ),
        (
            polyseed::Language::ChineseTraditional,
            "亂 挖 斤 柄 代 圈 枝 轄 魯 論 函 開 勘 番 榮 壁",
            "b1594f585987ab0fd5a31da1f0d377dae5283f00000000000000000000000000",
            1_679_426_433,
        ),
        (
            polyseed::Language::ChineseSimplified,
            "啊 百 族 府 票 划 伪 仓 叶 虾 借 溜 晨 左 等 鬼",
            "21cdd366f337b89b8d1bc1df9fe73047c22b0300000000000000000000000000",
            1_679_426_817,
        ),
    ];

    /// What the official crate makes of a phrase in one given language.
    fn upstream_polyseed(
        language: polyseed::Language,
        words: &str,
    ) -> Result<polyseed::Polyseed, polyseed::PolyseedError> {
        use unicode_normalization::UnicodeNormalization;
        polyseed::Polyseed::from_string(language, Zeroizing::new(words.nfkd().collect()))
    }

    fn import(words: &str) -> Result<Seed, SeedError> {
        Seed::from_string(Zeroizing::new(words.into()))
    }

    #[test]
    fn polyseed_imports_every_language() {
        use unicode_normalization::UnicodeNormalization;
        for (language, words, entropy, created) in POLYSEED_LANGUAGE_VECTORS {
            let direct = upstream_polyseed(language, words).unwrap();
            let seed = import(words).unwrap_or_else(|e| panic!("{language:?}: {e}"));
            assert_eq!(seed.key_bytes(), direct.key(), "{language:?}");
            assert_eq!(seed.birthday(), Some(direct.birthday()), "{language:?}");
            assert_eq!(hex::encode(&*seed.entropy()), entropy, "{language:?}");
            assert!(direct.birthday() <= created && created - direct.birthday() < 2_629_746);

            // The language is kept: the phrase comes back as itself, in the
            // wordlist's NFKD form, and imports again.
            let normalised: String = words.nfkd().collect();
            assert_eq!(*seed.to_string(), normalised, "{language:?}");
            assert_eq!(*seed.to_string(), *direct.to_string(), "{language:?}");
            let again = Seed::from_string(seed.to_string()).unwrap();
            assert_eq!(again.key_bytes(), seed.key_bytes(), "{language:?}");

            // The wrapper normalises only because upstream does not.
            if normalised != words {
                let raw = polyseed::Polyseed::from_string(language, Zeroizing::new(words.into()));
                assert!(
                    raw.is_err(),
                    "upstream now decodes NFC {language:?} itself; the wrapper's NFKD step and \
                     its unicode-normalization dependency can be revisited"
                );
            }
        }
    }

    /// Keys computed by the Dart implementation for English and Spanish
    /// seeds, from the vendored suite's cross-implementation vectors.
    #[test]
    fn polyseed_keys_match_another_implementation() {
        for (words, key) in [
            (
                PLAIN_POLYSEED,
                "cbbd142d38347773d44aa830f5f01442aa6d0d3bb48571884479531248e6fa1c",
            ),
            (
                "comic blanket chair inject end snow rural improve cereal better initial replace ribbon brother gather unaware",
                "d85225a4fc7aaa3d3498831ab5e2bf83cc03f2e1e5af2597128f35af88112f7e",
            ),
            (
                "raven tail swear infant grief assist regular lamp duck valid someone little harsh puppy airport language",
                "21268a76048a3b25a4a9ac179d86b12fab5800b8d858da9facf4b0a778dc2840",
            ),
            (
                "eje fin parte célebre tabú pestaña lienzo puma prisión hora regalo lengua existir lápiz lote sonoro",
                "35797a77a65f86ed1b78ddca70842b4cc9f6b11b3efadedb72a0d44a522b9a4f",
            ),
        ] {
            assert_eq!(hex::encode(&*import(words).unwrap().key_bytes()), key);
        }
    }

    /// Upstream's own vector of four-letter Spanish prefixes that the English
    /// wordlist also contains. Only the Spanish checksum holds, so the phrase
    /// names one wallet and is accepted.
    #[test]
    fn polyseed_with_words_from_two_languages_and_one_checksum_is_accepted() {
        let words =
            "impo sort usua cabi venu nobl oliv clim cont barr marc auto prod vaca torn fati";
        assert_eq!(
            upstream_polyseed(polyseed::Language::English, words).unwrap_err(),
            polyseed::PolyseedError::InvalidChecksum
        );
        let spanish = upstream_polyseed(polyseed::Language::Spanish, words).unwrap();
        let seed = import(words).unwrap();
        assert_eq!(seed.key_bytes(), spanish.key());
        assert_eq!(
            hex::encode(&*seed.entropy()),
            "dbfce25fe09b68a340e01c62417eeef43ad51800000000000000000000000000"
        );
    }

    /// Four-letter prefixes that the English and Spanish wordlists share,
    /// picked by search so that both checksums hold. The two readings are
    /// different wallets, so neither may be chosen silently.
    #[test]
    fn polyseed_naming_a_different_wallet_in_two_languages_is_rejected() {
        let words =
            "util ener vita ante ranc eleg indi tale acti circ sist famo fals eter abus admi";
        let english = upstream_polyseed(polyseed::Language::English, words).unwrap();
        let spanish = upstream_polyseed(polyseed::Language::Spanish, words).unwrap();
        assert_ne!(english.key(), spanish.key());
        assert_eq!(
            import(words).unwrap_err(),
            SeedError::AmbiguousPolyseedLanguage
        );
        assert!(crate::scanner::derive_address(words, crate::Network::Mainnet, "").is_err());
    }

    /// The two Chinese wordlists hold many characters at the same index. A
    /// phrase of only those, found by search, is the same seed in both and so
    /// is not ambiguous.
    #[test]
    fn polyseed_naming_the_same_wallet_in_two_languages_is_accepted() {
        let words = "磨 吉 悉 旗 胎 剪 探 屋 尚 零 睡 煤 玉 甲 域 沸";
        let simplified = upstream_polyseed(polyseed::Language::ChineseSimplified, words).unwrap();
        let traditional = upstream_polyseed(polyseed::Language::ChineseTraditional, words).unwrap();
        assert_eq!(simplified.key(), traditional.key());
        let seed = import(words).unwrap();
        assert_eq!(seed.key_bytes(), simplified.key());
        assert_eq!(seed.birthday(), Some(traditional.birthday()));
        assert_eq!(&*seed.to_string(), words);
    }

    /// The Spanish and Japanese seeds from the table above, encrypted with the
    /// password "CakeWallet" by the removed vendored crate, like
    /// `ENCRYPTED_POLYSEED`.
    #[test]
    fn encrypted_polyseed_is_rejected_in_other_languages() {
        for (language, words) in [
            (
                polyseed::Language::Spanish,
                "pedal tango silencio fortuna faja valor cohete limón vago gimnasio manjar secta coger ingenio ataque ayer",
            ),
            (
                polyseed::Language::Japanese,
                "ゆれる　がっしょう　もくてき　うごく　ひまわり　まとめ　めいれい　いがく　はさみ　どようび　すおどり　たぼう　そめる　はいすい　くせげ　にんしき",
            ),
        ] {
            let direct = upstream_polyseed(language, words).unwrap();
            assert_eq!(direct.features(), POLYSEED_ENCRYPTED_FEATURE);
            assert_eq!(import(words).unwrap_err(), SeedError::EncryptedPolyseed);
        }
    }

    /// NFKD turns U+00B4 into a space and an accent, and the Spanish matcher
    /// ignores accents, so this 16-word phrase becomes a valid one followed by
    /// a 17th valid word. Upstream indexes a 16-entry array by word position
    /// and would panic on it.
    #[test]
    fn polyseed_word_count_is_checked_after_normalising() {
        let (_, spanish, _, _) = POLYSEED_LANGUAGE_VECTORS[1];
        let words = format!("{spanish}\u{b4}sonoro");
        assert_eq!(words.split_whitespace().count(), POLYSEED_WORD_COUNT);
        assert_eq!(import(&words).unwrap_err(), SeedError::InvalidSeed);
    }

    /// The match stops compiling when upstream adds a language, so that
    /// `POLYSEED_LANGUAGES` gets it too.
    #[test]
    fn polyseed_language_list_is_complete() {
        use polyseed::Language::*;
        for language in POLYSEED_LANGUAGES {
            match language {
                English | Spanish | French | Italian | Japanese | Korean | Czech | Portuguese
                | ChineseSimplified | ChineseTraditional => {}
            }
        }
        let distinct: std::collections::HashSet<_> = POLYSEED_LANGUAGES.iter().collect();
        assert_eq!(distinct.len(), POLYSEED_LANGUAGES.len());
    }
}
