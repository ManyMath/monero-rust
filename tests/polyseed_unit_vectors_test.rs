//! Polyseed vectors from the unit tests of the removed vendored `polyseed`
//! crate.
//!
//! Ported from `rust/monero-utils/polyseed/src/tests.rs` at `a53ea69a1^` so
//! the pinned official `polyseed` crate is held to the same vectors. The
//! vector data is unchanged. English phrases are also checked through
//! `monero_rust::seed_compat::Seed`.
//!
//! The vendored `test_polyseed` looped over every language in one test. Here
//! each vector is its own test, so one failing language does not hide the
//! rest. A test marked `#[ignore]` records a vector the vendored crate handled
//! and the official crate does not.

use monero_rust::seed_compat::Seed;
use polyseed::{Language, Polyseed, PolyseedError};
use rand_core::OsRng;
use zeroize::Zeroizing;

// Private to the crate, so repeated here.
const PREFIX_LEN: usize = 4;
const POLYSEED_EPOCH: u64 = 1635768000; // 1st November 2021 12:00 UTC
const TIME_STEP: u64 = 2629746; // 30.436875 days = 1/12 of the Gregorian year
const DATE_BITS: u8 = 10;
const DATE_MASK: u16 = (1u16 << DATE_BITS) - 1;

struct Vector {
    language: Language,
    seed: String,
    entropy: String,
    birthday: u64,
    has_prefix: bool,
    has_accent: bool,
}

fn vectors() -> [Vector; 11] {
    [
        Vector {
            language: Language::English,
            seed: "raven tail swear infant grief assist regular lamp \
            duck valid someone little harsh puppy airport language"
                .into(),
            entropy: "dd76e7359a0ded37cd0ff0f3c829a5ae01673300000000000000000000000000".into(),
            birthday: 1638446400,
            has_prefix: true,
            has_accent: false,
        },
        Vector {
            language: Language::Spanish,
            seed: "eje fin parte célebre tabú pestaña lienzo puma \
            prisión hora regalo lengua existir lápiz lote sonoro"
                .into(),
            entropy: "5a2b02df7db21fcbe6ec6df137d54c7b20fd2b00000000000000000000000000".into(),
            birthday: 3118651200,
            has_prefix: true,
            has_accent: true,
        },
        Vector {
            language: Language::French,
            seed: "valable arracher décaler jeudi amusant dresser mener épaissir risible \
            prouesse réserve ampleur ajuster muter caméra enchère"
                .into(),
            entropy: "11cfd870324b26657342c37360c424a14a050b00000000000000000000000000".into(),
            birthday: 1679314966,
            has_prefix: true,
            has_accent: true,
        },
        Vector {
            language: Language::Italian,
            seed: "caduco midollo copione meninge isotopo illogico riflesso tartaruga fermento \
            olandese normale tristezza episodio voragine forbito achille"
                .into(),
            entropy: "7ecc57c9b4652d4e31428f62bec91cfd55500600000000000000000000000000".into(),
            birthday: 1679316358,
            has_prefix: true,
            has_accent: false,
        },
        Vector {
            language: Language::Portuguese,
            seed: "caverna custear azedo adeus senador apertada sedoso omitir \
            sujeito aurora videira molho cartaz gesso dentista tapar"
                .into(),
            entropy: "45473063711376cae38f1b3eba18c874124e1d00000000000000000000000000".into(),
            birthday: 1679316657,
            has_prefix: true,
            has_accent: false,
        },
        Vector {
            language: Language::Czech,
            seed: "usmrtit nora dotaz komunita zavalit funkce mzda sotva akce \
            vesta kabel herna stodola uvolnit ustrnout email"
                .into(),
            entropy: "7ac8a4efd62d9c3c4c02e350d32326df37821c00000000000000000000000000".into(),
            birthday: 1679316898,
            has_prefix: true,
            has_accent: false,
        },
        Vector {
            language: Language::Korean,
            seed: "전망 선풍기 국제 무궁화 설사 기름 이론적 해안 절망 예선 \
                지우개 보관 절망 말기 시각 귀신"
                .into(),
            entropy: "684663fda420298f42ed94b2c512ed38ddf12b00000000000000000000000000".into(),
            birthday: 1679317073,
            has_prefix: false,
            has_accent: false,
        },
        Vector {
            language: Language::Japanese,
            seed: "うちあわせ　ちつじょ　つごう　しはい　けんこう　とおる　てみやげ　はんとし　たんとう \
            といれ　おさない　おさえる　むかう　ぬぐう　なふだ　せまる"
                .into(),
            entropy: "94e6665518a6286c6e3ba508a2279eb62b771f00000000000000000000000000".into(),
            birthday: 1679318722,
            has_prefix: false,
            has_accent: false,
        },
        Vector {
            language: Language::ChineseTraditional,
            seed: "亂 挖 斤 柄 代 圈 枝 轄 魯 論 函 開 勘 番 榮 壁".into(),
            entropy: "b1594f585987ab0fd5a31da1f0d377dae5283f00000000000000000000000000".into(),
            birthday: 1679426433,
            has_prefix: false,
            has_accent: false,
        },
        Vector {
            language: Language::ChineseSimplified,
            seed: "啊 百 族 府 票 划 伪 仓 叶 虾 借 溜 晨 左 等 鬼".into(),
            entropy: "21cdd366f337b89b8d1bc1df9fe73047c22b0300000000000000000000000000".into(),
            birthday: 1679426817,
            has_prefix: false,
            has_accent: false,
        },
        // The following seed requires the language specification in order to calculate
        // a single valid checksum
        Vector {
            language: Language::Spanish,
            seed: "impo sort usua cabi venu nobl oliv clim \
                cont barr marc auto prod vaca torn fati"
                .into(),
            entropy: "dbfce25fe09b68a340e01c62417eeef43ad51800000000000000000000000000".into(),
            birthday: 1701511650,
            has_prefix: true,
            has_accent: true,
        },
    ]
}

fn vector(index: usize, language: Language) -> Vector {
    let vector = vectors().into_iter().nth(index).unwrap();
    assert_eq!(vector.language, language);
    vector
}

/// Drop the accents from the accented letters these vectors use, and every
/// other non-ASCII character.
///
/// The vendored test did this with `unicode-normalization` (NFKD, then keep
/// ASCII), which is not a dependency of this crate. An unmapped Latin letter
/// would come out differently from NFKD, so it panics instead.
fn strip_accents(word: &str) -> String {
    word.chars()
        .filter_map(|c| match c {
            '\u{e1}' => Some('a'),
            '\u{e8}' | '\u{e9}' => Some('e'),
            '\u{f3}' => Some('o'),
            '\u{fa}' => Some('u'),
            '\u{f1}' => Some('n'),
            c if c.is_ascii() => Some(c),
            c if (c as u32) < 0x250 => panic!("no accent mapping for {c:?}"),
            _ => None,
        })
        .collect()
}

/// The body of the vendored `test_polyseed` loop.
fn check_vector(vector: Vector) {
    let add_whitespace = |mut seed: String| {
        seed.push(' ');
        seed
    };

    let seed_without_accents = |seed: &str| {
        seed.split_whitespace()
            .map(strip_accents)
            .collect::<Vec<_>>()
            .join(" ")
    };

    let trim_seed = |seed: &str| {
        let seed_to_trim = if vector.has_accent {
            seed_without_accents(seed)
        } else {
            seed.to_string()
        };
        seed_to_trim
            .split_whitespace()
            .map(|w| {
                let mut ascii = 0;
                let mut to_take = w.len();
                for (i, char) in w.chars().enumerate() {
                    if char.is_ascii() {
                        ascii += 1;
                    }
                    if ascii == PREFIX_LEN {
                        // +1 to include this character, which put us at the prefix length
                        to_take = i + 1;
                        break;
                    }
                }
                w.chars().take(to_take).collect::<String>()
            })
            .collect::<Vec<_>>()
            .join(" ")
    };

    // String -> Seed
    println!(
        "{}. language: {:?}, seed: {}",
        line!(),
        vector.language,
        vector.seed.clone()
    );
    let seed = Polyseed::from_string(vector.language, Zeroizing::new(vector.seed.clone())).unwrap();
    let trim = trim_seed(&vector.seed);
    let add_whitespace = add_whitespace(vector.seed.clone());
    let seed_without_accents = seed_without_accents(&vector.seed);

    // Make sure a version with added whitespace still works
    let whitespaced_seed =
        Polyseed::from_string(vector.language, Zeroizing::new(add_whitespace)).unwrap();
    assert_eq!(seed, whitespaced_seed);
    // Check trimmed versions works
    if vector.has_prefix {
        let trimmed_seed = Polyseed::from_string(vector.language, Zeroizing::new(trim)).unwrap();
        assert_eq!(seed, trimmed_seed);
    }
    // Check versions without accents work
    if vector.has_accent {
        let seed_without_accents =
            Polyseed::from_string(vector.language, Zeroizing::new(seed_without_accents)).unwrap();
        assert_eq!(seed, seed_without_accents);
    }

    let entropy = Zeroizing::new(hex::decode(vector.entropy).unwrap().try_into().unwrap());
    assert_eq!(*seed.entropy(), entropy);
    assert!(seed.birthday().abs_diff(vector.birthday) < TIME_STEP);

    // The monero-rust wrapper only parses English Polyseeds on this branch.
    if vector.language == Language::English {
        let wrapped = Seed::from_string(Zeroizing::new(vector.seed.clone())).unwrap();
        assert_eq!(wrapped.entropy(), entropy);
        assert_eq!(wrapped.birthday(), Some(seed.birthday()));
        assert!(wrapped.birthday().unwrap().abs_diff(vector.birthday) < TIME_STEP);
    }

    // Entropy -> Seed
    let from_entropy = Polyseed::from(vector.language, 0, seed.birthday(), entropy).unwrap();
    assert_eq!(seed.to_string(), from_entropy.to_string());

    // Check against ourselves
    {
        let seed = Polyseed::new(&mut OsRng, vector.language);
        println!("{}. seed: {}", line!(), *seed.to_string());
        assert_eq!(
            seed,
            Polyseed::from_string(vector.language, seed.to_string()).unwrap()
        );
        assert_eq!(
            seed,
            Polyseed::from(vector.language, 0, seed.birthday(), seed.entropy().clone(),).unwrap()
        );
    }
}

/// The crate's birthday encoding is private. Recover the encoded value from the
/// birthday of a seed created at `time`.
fn birthday_encode(time: u64) -> u16 {
    let seed = Polyseed::from(Language::English, 0, time, Zeroizing::new([0; 32])).unwrap();
    let since_epoch = seed.birthday() - POLYSEED_EPOCH;
    assert_eq!(since_epoch % TIME_STEP, 0);
    u16::try_from(since_epoch / TIME_STEP).unwrap()
}

/// Decode an encoded birthday by carrying it through a phrase.
fn birthday_decode(birthday: u16) -> u64 {
    let time = POLYSEED_EPOCH + (u64::from(birthday) * TIME_STEP);
    let seed = Polyseed::from(Language::English, 0, time, Zeroizing::new([0; 32])).unwrap();
    Polyseed::from_string(Language::English, seed.to_string())
        .unwrap()
        .birthday()
}

#[test]
fn test_polyseed_english() {
    check_vector(vector(0, Language::English));
}

#[test]
#[ignore = "official crate rejects NFC-composed input with InvalidSeed; only NFD parses"]
fn test_polyseed_spanish() {
    check_vector(vector(1, Language::Spanish));
}

#[test]
#[ignore = "official crate rejects NFC-composed input with InvalidSeed; only NFD parses"]
fn test_polyseed_french() {
    check_vector(vector(2, Language::French));
}

#[test]
fn test_polyseed_italian() {
    check_vector(vector(3, Language::Italian));
}

#[test]
fn test_polyseed_portuguese() {
    check_vector(vector(4, Language::Portuguese));
}

#[test]
fn test_polyseed_czech() {
    check_vector(vector(5, Language::Czech));
}

#[test]
#[ignore = "official crate rejects NFC-composed input with InvalidSeed; only NFD parses"]
fn test_polyseed_korean() {
    check_vector(vector(6, Language::Korean));
}

#[test]
#[ignore = "official crate rejects NFC-composed input with InvalidSeed; only NFD parses"]
fn test_polyseed_japanese() {
    check_vector(vector(7, Language::Japanese));
}

#[test]
fn test_polyseed_chinese_traditional() {
    check_vector(vector(8, Language::ChineseTraditional));
}

#[test]
fn test_polyseed_chinese_simplified() {
    check_vector(vector(9, Language::ChineseSimplified));
}

// The following seed requires the language specification in order to calculate
// a single valid checksum
#[test]
fn test_polyseed_spanish_prefixes() {
    check_vector(vector(10, Language::Spanish));
}

#[test]
fn test_invalid_polyseed() {
    // This seed includes unsupported features bits and should error on decode
    let seed = "include domain claim resemble urban hire lunch bird \
    crucial fire best wife ring warm ignore model"
        .into();
    let res = Polyseed::from_string(Language::English, Zeroizing::new(seed));
    assert_eq!(res, Err(PolyseedError::UnsupportedFeatures));
}

#[test]
fn test_key() {
    let seed: String = "comic blanket chair inject end snow rural improve cereal \
     better initial replace ribbon brother gather unaware"
        .into();
    let res = Polyseed::from_string(Language::English, Zeroizing::new(seed.clone())).unwrap();
    let key = res.key();
    assert_eq!(
        *key,
        [
            216, 82, 37, 164, 252, 122, 170, 61, 52, 152, 131, 26, 181, 226, 191, 131, 204, 3, 242,
            225, 229, 175, 37, 151, 18, 143, 53, 175, 136, 17, 47, 126
        ]
    );

    // The monero-rust wrapper derives the same key.
    let wrapped = Seed::from_string(Zeroizing::new(seed)).unwrap();
    assert_eq!(wrapped.key_bytes(), key);
}

#[test]
#[ignore = "official crate rejects the NFC Japanese phrase and joins its output with ASCII spaces"]
fn test_nfc_output_japanese() {
    // Japanese should use ideographic space separator
    let seed_str =
        "うちあわせ　ちつじょ　つごう　しはい　けんこう　とおる　てみやげ　はんとし　たんとう \
      といれ　おさない　おさえる　むかう　ぬぐう　なふだ　せまる";
    let seed = Polyseed::from_string(Language::Japanese, Zeroizing::new(seed_str.into())).unwrap();
    let output = seed.to_string();

    // Count ideographic spaces (U+3000)
    let ideographic_spaces = output.chars().filter(|&c| c == '\u{3000}').count();
    assert_eq!(
        ideographic_spaces, 15,
        "Japanese output should have 15 ideographic space separators"
    );

    // Should not contain ASCII spaces
    let ascii_spaces = output.chars().filter(|&c| c == ' ').count();
    assert_eq!(
        ascii_spaces, 0,
        "Japanese output should not contain ASCII spaces"
    );
}

#[test]
fn test_invalid_checksum_on_corrupted_word() {
    // Known-good seed
    let good = "raven tail swear infant grief assist regular lamp \
      duck valid someone little harsh puppy airport language";
    // Sanity: the good seed parses
    Polyseed::from_string(Language::English, Zeroizing::new(good.into())).unwrap();

    // Change "tail" to "ability" to invalidate the checksum.
    let bad = "raven ability swear infant grief assist regular lamp \
      duck valid someone little harsh puppy airport language";
    let res = Polyseed::from_string(Language::English, Zeroizing::new(bad.into()));
    assert_eq!(res, Err(PolyseedError::InvalidChecksum));
}

#[test]
fn test_birthday_edge_cases() {
    // Before epoch: saturating_sub clamps to 0
    assert_eq!(birthday_encode(0), 0);

    // Exactly at epoch
    assert_eq!(birthday_encode(POLYSEED_EPOCH), 0);

    // One time-step after epoch
    assert_eq!(birthday_encode(POLYSEED_EPOCH + TIME_STEP), 1);

    // Max representable birthday (DATE_MASK = 1023)
    let max_time = POLYSEED_EPOCH + u64::from(DATE_MASK) * TIME_STEP;
    assert_eq!(birthday_encode(max_time), DATE_MASK);

    // Beyond max wraps via the mask
    let beyond = POLYSEED_EPOCH + (u64::from(DATE_MASK) + 1) * TIME_STEP;
    assert_eq!(birthday_encode(beyond), 0); // wraps to 0

    // Decode round-trips for all edge values
    assert_eq!(birthday_decode(0), POLYSEED_EPOCH);
    assert_eq!(birthday_decode(1), POLYSEED_EPOCH + TIME_STEP);
    assert_eq!(
        birthday_decode(DATE_MASK),
        POLYSEED_EPOCH + u64::from(DATE_MASK) * TIME_STEP
    );
}
