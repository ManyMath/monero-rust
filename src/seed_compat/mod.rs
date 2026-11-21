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
    pub fn from_string(words: Zeroizing<String>) -> Result<Seed, SeedError> {
        let word_count = words.split_whitespace().count();
        match word_count {
            16 => {
                use polyseed::{Language as PolyseedLanguage, Polyseed};
                let seed = Polyseed::from_string(PolyseedLanguage::English, words)
                    .map_err(|_| SeedError::InvalidSeed)?;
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
        // The official crate cannot encrypt, so use fixed synthetic vectors: the
        // second phrase is the first encrypted with the password "CakeWallet".
        let words = "unaware yard donate shallow slot sing oil oxygen loyal bench near hill surround forum execute lamp";
        let encrypted = "arm dutch crystal reduce elephant mix squeeze garlic slam brand tent seed rubber fame summer sample";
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
}
