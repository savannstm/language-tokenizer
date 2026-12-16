use language_tokenizer::{Algorithm, Error, MatchMode, MatchResult, Token, find_all_matches, find_match, tokenize};
use std::path::Path;

struct Rng(u64);

impl Rng {
    const fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    const fn usize(&mut self, bound: usize) -> usize {
        (self.next_u64() % bound as u64) as usize
    }

    const fn bool(&mut self) -> bool {
        (self.next_u64() & 1) == 1
    }

    fn choose<'a, T>(&mut self, slice: &'a [T]) -> &'a T {
        &slice[self.usize(slice.len())]
    }

    fn unicode_scalar(&mut self) -> char {
        loop {
            let cp = (self.next_u64() % 0x11_0000) as u32;
            if let Some(c) = char::from_u32(cp) {
                return c;
            }
        }
    }
}

const FRAGMENTS: &[&str] = &[
    " ",
    "\n",
    "\u{3000}",
    "'",
    "\"",
    "-",
    ".",
    ",",
    "_",
    "/",
    "!",
    "?",
    "\u{2010}",
    "\u{2013}",
    "\u{2014}",
    "\u{2018}",
    "\u{2019}",
    "\u{201A}",
    "\u{201B}",
    "\u{201C}",
    "\u{201D}",
    "\u{02BC}",
    "\u{05F3}",
    "\u{00AD}",
    "\u{0300}",
    "\u{0301}",
    "\u{0307}",
    "\u{0308}",
    "\u{200C}",
    "\u{200D}",
    "\u{2060}",
    "\u{FEFF}",
    "a",
    "A",
    "e",
    "i",
    "I",
    "İ",
    "ı",
    "o",
    "u",
    "s",
    "ſ",
    "ß",
    "ẞ",
    "æ",
    "Æ",
    "œ",
    "Œ",
    "ﬁ",
    "ﬃ",
    "㍿",
    "㎡",
    "ﷺ",
    "Ａ",
    "Ｂ",
    "０",
    "ｶ",
    "ﾞ",
    "ｦ",
    "3",
    "0",
    "don't",
    "l'",
    "L'",
    "'stas",
    "famili'",
    "un'",
    "nAthair",
    "t-uisce",
    "h-áite",
    "mBád",
    "bhFaca",
    "d'fhág",
    "d'ól",
    "b'fhearr",
    "col·legi",
    "α",
    "σ",
    "ς",
    "Ά",
    "ΐ",
    "а",
    "е",
    "ё",
    "и",
    "й",
    "п'ять",
    "љ",
    "Љ",
    "њ",
    "џ",
    "ђ",
    "և",
    "եւ",
    "Եվ",
    "\u{55B}",
    "\u{55E}",
    "ا",
    "ب",
    "ك",
    "ی",
    "ـ",
    "\u{64E}",
    "\u{650}",
    "\u{670}",
    "א",
    "י",
    "ײ",
    "װ",
    "ױ",
    "\u{5B4}",
    "क",
    "\u{93E}",
    "\u{94D}",
    "ப",
    "\u{BCD}",
    "東京",
    "大阪",
    "飲んだ",
    "中文",
    "二〇〇〇",
    "한국",
    "ㅋㅋ",
    "\u{1112}",
    "\u{1161}",
    "\u{11AB}",
    "\u{FFA1}",
    "\u{FFC2}",
    "สวัสดี",
    "น้ำ",
    "\u{E01}",
    "\u{E4D}",
    "\u{E49}",
    "\u{E32}",
    "\u{E33}",
    "\u{EB3}",
    "\u{ECD}",
    "\u{EC8}",
    "\u{EB2}",
    "ฯ",
    "ๆ",
    "๏",
    "ကျေးဇူး",
    "။",
    "សូម",
    "។",
    "ສະບາຍດີ",
    "🦀",
    "👨\u{200D}👩\u{200D}👧",
];

fn random_input(rng: &mut Rng, iter: usize) -> String {
    let mut out = String::new();
    match iter % 5 {
        0 => {
            // Arbitrary valid Unicode scalar values mixed with spaces.
            let len = rng.usize(40);
            for _ in 0..len {
                if rng.usize(6) == 0 {
                    out.push(' ');
                } else {
                    out.push(rng.unicode_scalar());
                }
            }
        }
        1..=3 => {
            // Curated multi-script linguistic fragments + random punctuation/combiners.
            let len = 1 + rng.usize(24);
            for _ in 0..len {
                if rng.usize(8) == 0 {
                    out.push(rng.unicode_scalar());
                } else {
                    out.push_str(rng.choose::<&str>(FRAGMENTS));
                }
            }
        }
        _ => {
            // Stress MAX_STEMMED_BYTES and long runs with combining marks.
            let base = *rng.choose(&["a", "I", "İ", "ß", "あ", "ก\u{E4D}\u{E32}", "🦀"]);
            let count = if iter % 20 == 19 { 1100 } else { 150 };
            for _ in 0..count {
                out.push_str(base);
            }
            out.push(' ');
            out.push_str(rng.choose::<&str>(FRAGMENTS));
        }
    }
    out
}

#[cfg(any(
    feature = "japanese-lindera",
    feature = "chinese-lindera",
    feature = "korean-lindera"
))]
fn configure_lindera_from_env() {
    use language_tokenizer::set_dictionary_path;
    use std::path::PathBuf;

    for (var, alg) in [
        ("LT_JAPANESE_DICT_DIR", Algorithm::Japanese),
        ("LT_CHINESE_DICT_DIR", Algorithm::Chinese),
        ("LT_KOREAN_DICT_DIR", Algorithm::Korean),
    ] {
        if let Some(dir) = std::env::var_os(var) {
            let _ = set_dictionary_path(alg, Some(PathBuf::from(dir)));
        }
    }
}

fn verify_tokens_and_matching(input: &str, algorithm: Algorithm, case_sensitive: bool, tokens: &[Token]) {
    let char_count = input.chars().count();
    let mut prev_start = 0u32;

    for token in tokens {
        assert!(!token.text.is_empty(), "{algorithm} produced empty token on {input:?}");
        assert!(token.len > 0, "{algorithm} produced zero-len token on {input:?}");
        assert!(
            token.start >= prev_start,
            "{algorithm} non-monotonic token start {} < {prev_start} on {input:?}",
            token.start
        );
        assert!(
            token.start as usize + token.len as usize <= char_count,
            "{algorithm} out-of-bounds span ({}, {}) for {char_count} chars on {input:?}",
            token.start,
            token.len
        );
        prev_start = token.start;
    }

    // `Token` equality compares only texts, so positions are compared explicitly.
    let spans = |tokens: &[Token]| -> Vec<(String, u32, u32)> {
        tokens.iter().map(|t| (t.text.clone(), t.start, t.len)).collect()
    };
    assert_eq!(
        spans(&tokenize(input, algorithm, case_sensitive).unwrap()),
        spans(tokens),
        "{algorithm} non-deterministic on {input:?}"
    );

    if tokens.is_empty() {
        return;
    }

    let needle = &tokens[..1];
    let run_fuzzy = tokens.len() <= 32 && tokens.iter().all(|t| t.text.chars().count() <= 128);
    for permissive in [false, true] {
        let modes: &[MatchMode] = if run_fuzzy {
            &[
                MatchMode::Exact,
                MatchMode::Fuzzy { threshold: 0.7 },
                MatchMode::Both { threshold: 0.7 },
            ]
        } else {
            &[MatchMode::Exact]
        };
        for &mode in modes {
            let first = find_match(tokens, needle, algorithm, mode, permissive)
                .unwrap_or_else(|| panic!("{algorithm} failed to self-match first token in mode {mode:?}"));
            let (offset, len) = match first {
                MatchResult::Exact { offset, len } => (offset, len),
                MatchResult::Fuzzy { offset, len, score } => {
                    assert!((0.0..=1.0).contains(&score), "invalid score {score}");
                    (offset, len)
                }
            };
            assert!(
                offset as usize + len as usize <= char_count,
                "{algorithm} match out of bounds: ({offset}, {len}) vs {char_count}"
            );
            let all = find_all_matches(tokens, needle, algorithm, mode, permissive);
            if !matches!(mode, MatchMode::Both { .. }) {
                assert_eq!(Some(first), all.first().copied(), "{algorithm} mode {mode:?}");
            }
            for m in all {
                let (offset, len) = match m {
                    MatchResult::Exact { offset, len } => (offset, len),
                    MatchResult::Fuzzy { offset, len, score } => {
                        assert!((0.0..=1.0).contains(&score), "invalid score {score}");
                        (offset, len)
                    }
                };
                assert!(offset as usize + len as usize <= char_count);
            }
        }
    }
}

#[test]
fn fuzz_all_languages_with_randomized_unicode() {
    #[cfg(any(
        feature = "japanese-lindera",
        feature = "chinese-lindera",
        feature = "korean-lindera"
    ))]
    configure_lindera_from_env();

    let default_iters = if cfg!(debug_assertions) { 60 } else { 200 };
    let iters = std::env::var("LT_FUZZ_ITERS")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(default_iters);
    let seed = std::env::var("LT_FUZZ_SEED")
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(0x5EED_2026_1205);
    let mut rng = Rng(seed);

    for raw in (0i8..).take_while(|&raw| Algorithm::try_from(raw).is_ok()) {
        let algorithm = Algorithm::try_from(raw).unwrap();
        for iter in 0..iters {
            let input = random_input(&mut rng, iter);
            let case_sensitive = rng.bool();
            match tokenize(&input, algorithm, case_sensitive) {
                Ok(tokens) => verify_tokens_and_matching(&input, algorithm, case_sensitive, &tokens),
                Err(Error::NoTokenizer(alg) | Error::NoDictionary(alg, _)) => assert_eq!(alg, algorithm),
                Err(err) => unreachable!("unexpected error: {err}"),
            }
        }
    }
}

#[cfg(feature = "snowball")]
#[test]
#[ignore = "needs LT_SNOWBALL_DATA_DIR"]
fn snowball_data_wordlists_never_panic_and_keep_valid_spans() {
    let Some(data_dir) = std::env::var_os("LT_SNOWBALL_DATA_DIR") else {
        return;
    };
    let root = Path::new(&data_dir);

    let algorithms = [
        ("arabic", Algorithm::Arabic),
        ("armenian", Algorithm::Armenian),
        ("basque", Algorithm::Basque),
        ("catalan", Algorithm::Catalan),
        ("czech", Algorithm::Czech),
        ("danish", Algorithm::Danish),
        ("dutch", Algorithm::Dutch),
        ("dutch_porter", Algorithm::DutchPorter),
        ("earlymodernenglish", Algorithm::EarlyModernEnglish),
        ("english", Algorithm::English),
        ("esperanto", Algorithm::Esperanto),
        ("estonian", Algorithm::Estonian),
        ("finnish", Algorithm::Finnish),
        ("french", Algorithm::French),
        ("german", Algorithm::German),
        ("greek", Algorithm::Greek),
        ("hindi", Algorithm::Hindi),
        ("hungarian", Algorithm::Hungarian),
        ("indonesian", Algorithm::Indonesian),
        ("irish", Algorithm::Irish),
        ("italian", Algorithm::Italian),
        ("lithuanian", Algorithm::Lithuanian),
        ("lovins", Algorithm::Lovins),
        ("nepali", Algorithm::Nepali),
        ("norwegian", Algorithm::Norwegian),
        ("persian", Algorithm::Persian),
        ("polish", Algorithm::Polish),
        ("porter", Algorithm::Porter),
        ("portuguese", Algorithm::Portuguese),
        ("romanian", Algorithm::Romanian),
        ("russian", Algorithm::Russian),
        ("serbian", Algorithm::Serbian),
        ("sesotho", Algorithm::Sesotho),
        ("spanish", Algorithm::Spanish),
        ("swedish", Algorithm::Swedish),
        ("tamil", Algorithm::Tamil),
        ("turkish", Algorithm::Turkish),
        ("ukrainian", Algorithm::Ukrainian),
        ("yiddish", Algorithm::Yiddish),
    ];

    let max_words = std::env::var("LT_SNOWBALL_MAX_WORDS")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(50_000);

    for (dir_name, algorithm) in algorithms {
        let voc_path = root.join(dir_name).join("voc.txt");
        let content = std::fs::read_to_string(&voc_path)
            .unwrap_or_else(|err| panic!("failed to read {}: {err}", voc_path.display()));

        let mut batch = String::new();
        for (idx, word) in content.lines().enumerate() {
            if max_words > 0 && idx >= max_words {
                break;
            }
            for cs in [false, true] {
                let tokens = tokenize(word, algorithm, cs).unwrap();
                let char_count = word.chars().count();
                for token in &tokens {
                    assert!(!token.text.is_empty(), "{dir_name} {word:?}");
                    assert!(
                        token.start as usize + token.len as usize <= char_count,
                        "{dir_name} {word:?}"
                    );
                }
            }

            if !batch.is_empty() {
                batch.push(' ');
            }
            batch.push_str(word);
            if idx % 200 == 199 {
                let tokens = tokenize(&batch, algorithm, false).unwrap();
                let char_count = batch.chars().count();
                let mut prev = 0;
                for token in &tokens {
                    assert!(!token.text.is_empty() && token.len > 0);
                    assert!(token.start >= prev && token.start as usize + token.len as usize <= char_count);
                    prev = token.start;
                }
                batch.clear();
            }
        }
        if !batch.is_empty() {
            let tokens = tokenize(&batch, algorithm, false).unwrap();
            let char_count = batch.chars().count();
            let mut prev = 0;
            for token in &tokens {
                assert!(!token.text.is_empty() && token.len > 0);
                assert!(token.start >= prev && token.start as usize + token.len as usize <= char_count);
                prev = token.start;
            }
        }
    }
}

#[cfg(not(feature = "snowball"))]
fn _unused_path_anchor(_: &Path) {}
