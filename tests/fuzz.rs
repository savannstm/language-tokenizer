use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use language_tokenizer::{Algorithm, Error, MatchMode, Token, find_match, tokenize};

#[path = "support/oracle.rs"]
mod oracle;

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

/// One entry of an AFL dictionary: a quoted string with `\xNN` bytes.
fn parse_dictionary_entry(line: &str) -> Option<String> {
    let body = line.trim().strip_prefix('"')?.strip_suffix('"')?;
    let mut bytes = Vec::with_capacity(body.len());
    let mut source = body.bytes();

    while let Some(byte) = source.next() {
        if byte != b'\\' {
            bytes.push(byte);
            continue;
        }

        bytes.push(match source.next()? {
            b'x' => {
                let digits = [source.next()?, source.next()?];
                u8::from_str_radix(std::str::from_utf8(&digits).ok()?, 16).ok()?
            }
            escaped => escaped,
        });
    }

    String::from_utf8(bytes).ok()
}

/// The fragments that the random inputs are made of: scripts, combining marks, apostrophes, dashes, joiners and width
/// forms. They are the entries of the AFL dictionary, so that both fuzzers build on the same list.
fn fragments() -> &'static [String] {
    static FRAGMENTS: OnceLock<Vec<String>> = OnceLock::new();

    FRAGMENTS.get_or_init(|| {
        let fragments: Vec<String> = include_str!("../fuzz/dict/text.dict")
            .lines()
            .filter_map(parse_dictionary_entry)
            .collect();
        assert!(
            fragments.len() > 100,
            "fuzz/dict/text.dict gave {} entries",
            fragments.len()
        );
        fragments
    })
}

fn random_input(rng: &mut Rng, iter: usize) -> String {
    let fragments = fragments();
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
                    out.push_str(rng.choose(fragments).as_str());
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
            out.push_str(rng.choose(fragments).as_str());
        }
    }
    out
}

/// The seed of the random inputs, `LT_FUZZ_SEED`. The default is fixed, so CI sets it to something new on every run.
fn seed() -> u64 {
    std::env::var("LT_FUZZ_SEED")
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(0x5EED_2026_1205)
}

#[cfg(any(
    feature = "japanese-lindera",
    feature = "chinese-lindera",
    feature = "korean-lindera"
))]
fn configure_lindera_from_env() {
    use language_tokenizer::set_dictionary_path;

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

/// Every algorithm, or the ones named in `LT_ALGORITHMS` (comma-separated), with the dictionary directories from the
/// environment set for the Lindera ones.
fn selected_algorithms() -> Vec<Algorithm> {
    #[cfg(any(
        feature = "japanese-lindera",
        feature = "chinese-lindera",
        feature = "korean-lindera"
    ))]
    configure_lindera_from_env();

    let only = std::env::var("LT_ALGORITHMS").ok();
    let algorithms: Vec<_> = (0i8..)
        .map_while(|raw| Algorithm::try_from(raw).ok())
        .filter(|algorithm| {
            only.as_deref().is_none_or(|list| {
                list.split(',')
                    .any(|name| name.trim().eq_ignore_ascii_case(algorithm.name()))
            })
        })
        .collect();

    assert!(!algorithms.is_empty(), "LT_ALGORITHMS={only:?} names no algorithm");
    algorithms
}

fn corpus_dir() -> Option<PathBuf> {
    std::env::var_os("LT_CORPUS_DIR").map(PathBuf::from)
}

/// Whether `algorithm` has a backend, and its dictionary if it needs one.
fn is_available(algorithm: Algorithm) -> bool {
    !matches!(
        tokenize("a", algorithm, false),
        Err(Error::NoTokenizer(_) | Error::NoDictionary(..))
    )
}

fn verify_tokens_and_matching(input: &str, algorithm: Algorithm, case_sensitive: bool, tokens: &[Token]) {
    oracle::check_tokens(input, algorithm, case_sensitive, tokens);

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
            assert!(
                find_match(tokens, needle, algorithm, mode, permissive).is_some(),
                "{algorithm} failed to self-match first token in mode {mode:?}"
            );
            oracle::check_matching(input.chars().count(), tokens, needle, algorithm, mode, permissive);
        }
    }
}

#[test]
fn fuzz_all_languages_with_randomized_unicode() {
    let default_iters = if cfg!(debug_assertions) { 60 } else { 200 };
    let iters = std::env::var("LT_FUZZ_ITERS")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(default_iters);
    let seed = seed();
    // Shown when the test fails, to run it again.
    eprintln!("LT_FUZZ_SEED={seed}");

    for algorithm in selected_algorithms() {
        // Each algorithm has its own inputs, which don't depend on the ones selected.
        let mut rng = Rng(seed ^ ((algorithm as i8 + 2) as u64).wrapping_mul(0xD1B5_4A32_D192_ED03));
        rng = Rng(rng.next_u64());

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

#[test]
#[ignore = "long: every Unicode scalar through every algorithm"]
fn every_unicode_scalar_gives_valid_tokens() {
    std::thread::scope(|scope| {
        for algorithm in selected_algorithms() {
            scope.spawn(move || {
                for c in (0..=char::MAX as u32).filter_map(char::from_u32) {
                    // A mark after a space and one before a letter, which segmenters glue to their neighbours.
                    for input in [c.to_string(), format!("a {c}b"), format!("{c}\u{300}")] {
                        match tokenize(&input, algorithm, false) {
                            Ok(tokens) => oracle::check_tokens(&input, algorithm, false, &tokens),
                            // No backend or dictionary for this algorithm.
                            Err(_) => return,
                        }
                    }
                }
            });
        }
    });
}

/// The text of `$LT_CORPUS_DIR/<file>`, whose last line may be cut in the middle of a character.
fn read_corpus(dir: &Path, file: &str) -> Option<String> {
    std::fs::read(dir.join(file))
        .ok()
        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
}

/// At most `max` lines of `content`, spread over all of it, starting from where the seed says. Zero is all of them.
fn sample(content: &str, max: usize, seed: u64) -> impl Iterator<Item = &str> {
    let stride = content
        .lines()
        .count()
        .checked_div(max)
        .map_or(1, |stride| stride.max(1));
    content.lines().skip((seed % stride as u64) as usize).step_by(stride)
}

#[cfg(feature = "snowball")]
#[test]
fn overlapping_source_slices() {
    let text = "℅30";
    let tokens = tokenize(text, Algorithm::Turkish, false).unwrap();
    oracle::check_slices(text, Algorithm::Turkish, false, &tokens);
}

/// Lines of real text, one per line, in `$LT_CORPUS_DIR/<lowercase algorithm name>.txt` (Tatoeba sentences) and
/// `<name>.web.txt` (paragraphs of web text). Run `tests/corpora.sh` to fetch them. `LT_CORPUS_MAX_LINES` limits the
/// lines per file (0 for all of them), taken evenly from the whole file, from a different place for every
/// `LT_FUZZ_SEED`.
#[test]
#[ignore = "needs LT_CORPUS_DIR"]
fn real_text_gives_valid_tokens() {
    let Some(dir) = corpus_dir() else {
        return;
    };
    let max_lines = std::env::var("LT_CORPUS_MAX_LINES")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(20_000);
    let seed = seed();
    eprintln!("LT_FUZZ_SEED={seed}");

    let mut read = 0;
    for algorithm in selected_algorithms() {
        for kind in ["txt", "web.txt"] {
            let name = algorithm.name().to_ascii_lowercase();
            let Some(content) = read_corpus(&dir, &format!("{name}.{kind}")) else {
                continue;
            };
            read += 1;

            for line in sample(&content, max_lines, seed) {
                for case_sensitive in [false, true] {
                    match tokenize(line, algorithm, case_sensitive) {
                        Ok(tokens) => {
                            verify_tokens_and_matching(line, algorithm, case_sensitive, &tokens);
                            // A dictionary reads a slice in another context, so only the context-free ones give the same word.
                            if algorithm.is_snowball() {
                                oracle::check_slices(line, algorithm, case_sensitive, &tokens);
                            }
                        }
                        Err(Error::NoTokenizer(_) | Error::NoDictionary(..)) => break,
                        Err(err) => unreachable!("unexpected error: {err}"),
                    }
                }
            }
        }
    }
    assert!(read > 0, "no <algorithm>.txt in {dir:?}");
}

/// The code points that a line of a Unicode data file gives, as strings: the columns of `NormalizationTest.txt`, or
/// the whole line of `WordBreakTest.txt` and the like, in which `÷` and `×` only mark the breaks.
fn unicode_test_strings(content: &str) -> impl Iterator<Item = String> {
    content.lines().flat_map(|line| {
        let data = line.split('#').next().unwrap_or_default();
        let columns: Vec<&str> = if data.contains(';') {
            data.split(';').collect()
        } else {
            vec![data]
        };

        columns
            .into_iter()
            .filter_map(|column| {
                let text: Option<String> = column
                    .split_whitespace()
                    .filter(|word| !matches!(*word, "÷" | "×"))
                    .map(|word| u32::from_str_radix(word, 16).ok().and_then(char::from_u32))
                    .collect();
                text.filter(|text| !text.is_empty())
            })
            .collect::<Vec<_>>()
    })
}

/// The strings of Unicode's conformance files in `$LT_CORPUS_DIR/unicode`, alone and inside a sentence. They are the
/// sequences of marks, jamo, joiners and compatibility characters that the normalization and the position mapping
/// have to get right.
#[test]
#[ignore = "needs LT_CORPUS_DIR"]
fn unicode_conformance_strings_give_valid_tokens() {
    let Some(dir) = corpus_dir() else {
        return;
    };
    let dir = dir.join("unicode");
    let strings: BTreeSet<String> = [
        "NormalizationTest",
        "WordBreakTest",
        "GraphemeBreakTest",
        "SentenceBreakTest",
    ]
    .into_iter()
    .filter_map(|name| read_corpus(&dir, &format!("{name}.txt")))
    .flat_map(|content| unicode_test_strings(&content).collect::<Vec<_>>())
    .collect();
    assert!(!strings.is_empty(), "no Unicode test files in {dir:?}");
    println!("{} strings from Unicode's test files", strings.len());

    let strings = &strings;
    std::thread::scope(|scope| {
        for algorithm in selected_algorithms().into_iter().filter(|&alg| is_available(alg)) {
            scope.spawn(move || {
                for string in strings {
                    for input in [string.clone(), format!("x {string} y")] {
                        let tokens = tokenize(&input, algorithm, false).unwrap();
                        oracle::check_tokens(&input, algorithm, false, &tokens);
                    }
                }
            });
        }
    });
}

/// A sentence with its gold words as spans in characters.
struct Gold {
    text: String,
    words: Vec<(u32, u32)>,
    /// Stretches whose words the corpus doesn't give, in which predicted tokens are not counted.
    skipped: Vec<(u32, u32)>,
}

/// Finds `pieces` in order in `text`. A piece is a form, and the lengths in characters of the words it is made of,
/// none if they are not known. Forms and words without a letter or number are left out, since tokens never have them.
/// `None` if a form isn't in the text.
fn locate(text: String, pieces: &[(String, Vec<usize>)]) -> Option<Gold> {
    let chars: Vec<char> = text.chars().collect();
    let (mut words, mut skipped, mut end) = (Vec::new(), Vec::new(), 0);

    for (form, lengths) in pieces.iter().filter(|(form, _)| form.contains(char::is_alphanumeric)) {
        let form: Vec<char> = form.chars().collect();
        let start = end + chars[end..].windows(form.len()).position(|window| window == form)?;
        end = start + form.len();

        if lengths.is_empty() {
            skipped.push((start as u32, form.len() as u32));
        }
        let mut at = start;
        for &len in lengths {
            if chars[at..at + len].iter().any(|c| c.is_alphanumeric()) {
                words.push((at as u32, len as u32));
            }
            at += len;
        }
    }

    Some(Gold { text, words, skipped })
}

/// What the words of a treebank's sentences are taken to be.
#[derive(Clone, Copy, PartialEq)]
enum Words {
    /// The forms of the lines of words, apart from the ranges and empty nodes that repeat them.
    Forms,
    /// A form split at the `+` of its lemma, which only gives the words of forms that the lemma spells out (`조약+에`,
    /// not `의하+어` for `의해`). The others are skipped.
    Morphemes,
    /// The words as they are written: a range (`du` for `de le`) is one word, and the punctuation next to a word (the
    /// `'` of `l'`) is not part of it, as it is not part of a token.
    Written,
}

/// The sentences of a Universal Dependencies treebank.
fn conllu_gold(conllu: &str, words: Words) -> Vec<Gold> {
    let mut sentences = Vec::new();
    let (mut text, mut pieces) = (None, Vec::new());
    // The last word of the range that is being read.
    let mut range_end = 0;

    for line in conllu.lines().chain([""]) {
        if let Some(sentence) = line.strip_prefix("# text = ") {
            text = Some(sentence.to_owned());
        } else if line.is_empty() {
            sentences.extend(text.take().and_then(|text| locate(text, &pieces)));
            pieces.clear();
            range_end = 0;
        } else if !line.starts_with('#') {
            let mut columns = line.split('\t');
            let (Some(id), Some(form), Some(lemma)) = (columns.next(), columns.next(), columns.next()) else {
                continue;
            };

            let id = match id.split_once('-') {
                // A range repeats words that have lines of their own, which are only words in `Written`.
                Some((first, last)) if words == Words::Written => {
                    range_end = last.parse().unwrap_or(0);
                    first.parse::<usize>().ok().map(|_| 0)
                }
                Some(_) => None,
                // Empty nodes (`1.1`) are no words of the text.
                None => id.parse::<usize>().ok().filter(|&id| id > range_end),
            };
            if id.is_none() {
                continue;
            }

            let (form, lengths) = match words {
                Words::Forms => (form, vec![form.chars().count()]),
                Words::Written => {
                    let form = form.trim_matches(|c: char| !c.is_alphanumeric());
                    (form, vec![form.chars().count()])
                }
                Words::Morphemes => {
                    let misc = columns.nth(6).unwrap_or_default();
                    let lemma = misc
                        .split('|')
                        .find_map(|field| field.strip_prefix("OrigLemma="))
                        .unwrap_or(lemma);
                    let parts: Vec<_> = lemma.split('+').collect();
                    let lengths = if parts.concat() == form {
                        parts.iter().map(|part| part.chars().count()).collect()
                    } else {
                        Vec::new()
                    };
                    (form, lengths)
                }
            };
            pieces.push((form.to_owned(), lengths));
        }
    }

    sentences
}

/// Lines of `text TAB words`, the words separated by spaces, which spell out the text without them.
fn tsv_gold(content: &str) -> Vec<Gold> {
    content
        .lines()
        .filter_map(|line| {
            let (text, words) = line.split_once('\t')?;
            let pieces: Vec<_> = words
                .split_whitespace()
                .map(|word| (word.to_owned(), vec![word.chars().count()]))
                .collect();
            locate(text.to_owned(), &pieces)
        })
        .collect()
}

/// The corpora in `$LT_CORPUS_DIR/<name>.conllu` or `<name>.gold`.
const GOLD_CORPORA: [(&str, Algorithm); 40] = [
    ("japanese", Algorithm::Japanese),
    ("chinese", Algorithm::Chinese),
    ("chinese-simplified", Algorithm::Chinese),
    ("korean", Algorithm::Korean),
    ("thai", Algorithm::Thai),
    ("burmese", Algorithm::Burmese),
    ("khmer", Algorithm::Khmer),
    ("lao", Algorithm::Lao),
    ("arabic", Algorithm::Arabic),
    ("armenian", Algorithm::Armenian),
    ("basque", Algorithm::Basque),
    ("catalan", Algorithm::Catalan),
    ("czech", Algorithm::Czech),
    ("danish", Algorithm::Danish),
    ("dutch", Algorithm::Dutch),
    ("english", Algorithm::English),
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
    ("norwegian", Algorithm::Norwegian),
    ("persian", Algorithm::Persian),
    ("polish", Algorithm::Polish),
    ("portuguese", Algorithm::Portuguese),
    ("romanian", Algorithm::Romanian),
    ("russian", Algorithm::Russian),
    ("serbian", Algorithm::Serbian),
    ("spanish", Algorithm::Spanish),
    ("swedish", Algorithm::Swedish),
    ("tamil", Algorithm::Tamil),
    ("turkish", Algorithm::Turkish),
    ("ukrainian", Algorithm::Ukrainian),
    ("yiddish", Algorithm::Yiddish),
];

/// The minimum F1 of the words that segmentation finds exactly as the corpus has them, by corpus and backend (`icu`,
/// `snowball`, or the name of the Lindera dictionary), each a little under what it scored. Run the test with `--nocapture`
/// to see the scores.
const GOLD_FLOORS: [(&str, &str, f64); 45] = [
    ("japanese", "icu", 0.72),
    ("japanese", "ipadic", 0.89),
    ("japanese", "unidic", 0.94),
    // NEologd joins what the treebank splits into short units, so it recalls less than IPADIC.
    ("japanese", "ipadic-neologd", 0.82),
    ("chinese", "icu", 0.70),
    ("chinese", "cc-cedict", 0.73),
    ("chinese-simplified", "icu", 0.70),
    ("chinese-simplified", "cc-cedict", 0.73),
    ("korean", "ko-dic", 0.90),
    ("thai", "icu", 0.72),
    // The words of these are written without spaces between them, and the ALT's conventions differ from ICU's.
    ("burmese", "icu", 0.38),
    ("khmer", "icu", 0.58),
    ("lao", "icu", 0.71),
    // The treebank of Tamil splits words into their morphemes, so most words are not what a segmenter finds.
    ("tamil", "snowball", 0.52),
    ("arabic", "snowball", 0.97),
    ("armenian", "snowball", 0.97),
    ("basque", "snowball", 0.96),
    ("catalan", "snowball", 0.97),
    ("czech", "snowball", 0.97),
    ("danish", "snowball", 0.96),
    ("dutch", "snowball", 0.96),
    ("english", "snowball", 0.95),
    ("estonian", "snowball", 0.96),
    ("finnish", "snowball", 0.95),
    ("french", "snowball", 0.96),
    ("german", "snowball", 0.97),
    ("greek", "snowball", 0.97),
    ("hindi", "snowball", 0.97),
    ("hungarian", "snowball", 0.94),
    ("indonesian", "snowball", 0.96),
    ("irish", "snowball", 0.95),
    ("italian", "snowball", 0.97),
    ("lithuanian", "snowball", 0.96),
    ("norwegian", "snowball", 0.97),
    ("persian", "snowball", 0.98),
    ("polish", "snowball", 0.97),
    ("portuguese", "snowball", 0.96),
    ("romanian", "snowball", 0.97),
    ("russian", "snowball", 0.94),
    ("serbian", "snowball", 0.97),
    ("spanish", "snowball", 0.97),
    ("swedish", "snowball", 0.96),
    ("turkish", "snowball", 0.97),
    ("ukrainian", "snowball", 0.96),
    ("yiddish", "snowball", 0.95),
];

/// Word boundaries against corpora that `tests/corpora.sh` fetches. Segmenters and dictionaries change where they
/// split words, so a drop below the floor is for a person to look at.
#[test]
#[ignore = "needs LT_CORPUS_DIR"]
fn segmentation_matches_gold_words() {
    let Some(dir) = corpus_dir() else {
        return;
    };
    let algorithms = selected_algorithms();
    let mut failures = Vec::new();

    for (name, algorithm) in GOLD_CORPORA {
        let sentences = match (
            read_corpus(&dir, &format!("{name}.conllu")),
            read_corpus(&dir, &format!("{name}.gold")),
        ) {
            (Some(conllu), _) => conllu_gold(
                &conllu,
                match algorithm {
                    Algorithm::Korean => Words::Morphemes,
                    _ if algorithm.is_snowball() => Words::Written,
                    _ => Words::Forms,
                },
            ),
            (_, Some(gold)) => tsv_gold(&gold),
            _ => continue,
        };
        if !algorithms.contains(&algorithm) || tokenize("a", algorithm, false).is_err() {
            continue;
        }

        // Lindera is named by its dictionary, whose directory says which it is.
        let lindera = match algorithm {
            Algorithm::Japanese => cfg!(feature = "japanese-lindera").then_some("LT_JAPANESE_DICT_DIR"),
            Algorithm::Chinese => cfg!(feature = "chinese-lindera").then_some("LT_CHINESE_DICT_DIR"),
            Algorithm::Korean => cfg!(feature = "korean-lindera").then_some("LT_KOREAN_DICT_DIR"),
            _ => None,
        };
        let backend = match lindera {
            None if algorithm.is_snowball() => "snowball".to_owned(),
            None => "icu".to_owned(),
            Some(variable) => {
                let Some(dictionary) = std::env::var_os(variable) else {
                    continue;
                };
                let metadata = std::fs::read_to_string(Path::new(&dictionary).join("metadata.json")).unwrap();
                serde_json::from_str::<serde_json::Value>(&metadata).unwrap()["name"]
                    .as_str()
                    .unwrap()
                    .to_owned()
            }
        };

        let (mut found, mut gold_words, mut token_count) = (0u32, 0u32, 0u32);
        for gold in &sentences {
            let tokens = tokenize(&gold.text, algorithm, false).unwrap();
            let in_skipped = |start: u32| {
                gold.skipped
                    .iter()
                    .any(|&(from, len)| (from..from + len).contains(&start))
            };
            let counted: Vec<_> = tokens
                .iter()
                .filter(|token| !in_skipped(token.start))
                .map(|token| (token.start, token.len))
                .collect();
            let predicted: std::collections::HashSet<_> = counted.iter().copied().collect();
            found += gold.words.iter().filter(|span| predicted.contains(span)).count() as u32;
            gold_words += gold.words.len() as u32;
            token_count += counted.len() as u32;
        }

        let (precision, recall) = (
            f64::from(found) / f64::from(token_count),
            f64::from(found) / f64::from(gold_words),
        );
        let score = 2.0 * precision * recall / (precision + recall);
        println!(
            "{name} with {backend}: F1 {score:.3} (precision {precision:.3}, recall {recall:.3}) on {} sentences",
            sentences.len()
        );
        match GOLD_FLOORS
            .iter()
            .find(|&&(floor_name, floor_backend, _)| floor_name == name && floor_backend == backend)
        {
            Some(&(_, _, floor)) if score < floor => {
                failures.push(format!("{name} with {backend}: F1 {score:.3} is below {floor}"));
            }
            Some(_) => {}
            None => failures.push(format!("{name} with {backend} has no floor, and scored {score:.3}")),
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// Whether Snowball's expected stem of `word` is what this crate returns. It differs for words that NFKC rewrites, for the
/// `եւ` ligature, and for a stem that removes the whole word, which stays as it is.
#[cfg(feature = "snowball")]
fn stem_is_comparable(word: &str) -> bool {
    word == word.to_lowercase()
        && word.chars().all(|c| {
            c.is_alphabetic()
                && !matches!(c, '\u{B5}' | '\u{2B0}'..='\u{2FF}' | '\u{FB00}'..='\u{FDFF}' | '\u{FE70}'..='\u{FEFF}' | 'ւ' | 'և')
        })
}

/// The word lists of `snowball-data` (`voc.txt` and the expected `output.txt`), at the commit that matches
/// `3rdparty/snowball`: in `LT_SNOWBALL_DATA_DIR`, or in `snowball-data` of `LT_CORPUS_DIR`, where `tests/corpora.sh`
/// puts them.
#[cfg(feature = "snowball")]
#[test]
#[ignore = "needs LT_SNOWBALL_DATA_DIR or LT_CORPUS_DIR"]
fn snowball_data_words_keep_valid_tokens_and_stem_like_snowball() {
    let Some(root) = std::env::var_os("LT_SNOWBALL_DATA_DIR")
        .map(PathBuf::from)
        .or_else(|| corpus_dir().map(|dir| dir.join("snowball-data")))
        .filter(|root| root.is_dir())
    else {
        return;
    };
    let read = |dir: &str, name: &str| {
        let path = root.join(dir).join(name);
        std::fs::read_to_string(&path).unwrap_or_else(|err| panic!("failed to read {}: {err}", path.display()))
    };

    let max_words = std::env::var("LT_SNOWBALL_MAX_WORDS")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(50_000);

    let (read, max_words) = (&read, max_words);
    std::thread::scope(|scope| {
        for algorithm in selected_algorithms().into_iter().filter(|alg| alg.is_snowball()) {
            scope.spawn(move || {
                // Snowball's data directories name algorithms like `Algorithm::name()`, in lowercase and with `dutch_porter`.
                let dir = if algorithm == Algorithm::DutchPorter {
                    "dutch_porter".to_owned()
                } else {
                    algorithm.name().to_ascii_lowercase()
                };
                let (voc, output) = (read(&dir, "voc.txt"), read(&dir, "output.txt"));
                assert_eq!(voc.lines().count(), output.lines().count(), "{dir}");

                let mut batch = String::new();
                let mut compared = 0;
                for (idx, (word, stem)) in voc.lines().zip(output.lines()).enumerate() {
                    if max_words > 0 && idx >= max_words {
                        break;
                    }
                    for case_sensitive in [false, true] {
                        let tokens = tokenize(word, algorithm, case_sensitive).unwrap();
                        oracle::check_tokens(word, algorithm, case_sensitive, &tokens);

                        let stem = if algorithm == Algorithm::Esperanto {
                            stem
                        } else {
                            stem.trim_end_matches('\'')
                        };
                        // A word that starts with a combining mark is split from it.
                        if !case_sensitive && !stem.is_empty() && tokens.len() == 1 && stem_is_comparable(word) {
                            assert_eq!(tokens[0].text, stem, "{dir} {word:?}");
                            compared += 1;
                        }
                    }

                    if !batch.is_empty() {
                        batch.push(' ');
                    }
                    batch.push_str(word);
                    if idx % 200 == 199 {
                        let tokens = tokenize(&batch, algorithm, false).unwrap();
                        oracle::check_tokens(&batch, algorithm, false, &tokens);
                        batch.clear();
                    }
                }
                if !batch.is_empty() {
                    let tokens = tokenize(&batch, algorithm, false).unwrap();
                    oracle::check_tokens(&batch, algorithm, false, &tokens);
                }
                assert!(compared > 0, "{dir}: no stems were compared");
            });
        }
    });
}

/// Texts of `chars` characters, each of a kind that has made segmenters or this crate slow: one long word, runs of
/// apostrophes, elisions, quotes, soft hyphens, marks, and characters that normalize into several.
fn large_inputs(chars: usize) -> Vec<(&'static str, String)> {
    let repeat = |unit: &str| unit.repeat(chars / unit.chars().count());

    vec![
        ("words", repeat("hello world ")),
        ("one word", repeat("a")),
        ("apostrophes", repeat("a' 'b ")),
        ("elisions", repeat("l'amico d'aigua l'")),
        ("Esperanto quotes", repeat("'stas famili' 'la ")),
        ("Irish mutations", repeat("n-athair t-uisce h-áite ")),
        ("soft hyphens", repeat("a\u{AD}")),
        ("marks", format!("a{}", repeat("\u{301}"))),
        ("Thai am", repeat("ก\u{E4D}\u{E32} ")),
        ("ligatures", repeat("ﷺ ")),
        ("joined ligatures", repeat("ﷺ")),
        ("width forms", repeat("ｱ-ﾊﾞ ")),
        ("CJK", repeat("東京は日本の首都です。")),
    ]
}

/// Panics if tokenizing a text takes much more than eight times as long when it is eight times longer. The times are the
/// shortest of three runs, and a quadratic algorithm would take 64 times as long.
fn assert_linear_time(algorithms: &[Algorithm], chars: usize) {
    let shortest = |input: &str, algorithm: Algorithm| {
        (0..3)
            .map(|_| {
                let start = Instant::now();
                let tokens = tokenize(input, algorithm, true).unwrap();
                std::hint::black_box(tokens);
                start.elapsed()
            })
            .min()
            .unwrap()
    };

    for &algorithm in algorithms {
        for ((kind, small), (_, large)) in large_inputs(chars).into_iter().zip(large_inputs(chars * 8)) {
            let (short, long) = (shortest(&small, algorithm), shortest(&large, algorithm));
            assert!(
                long <= short * 24 + Duration::from_millis(20),
                "{algorithm} takes {short:?} for {kind} of {chars} chars, and {long:?} for eight times as many"
            );
        }
    }
}

#[test]
#[cfg_attr(debug_assertions, ignore = "slow without optimizations: run it with --release")]
fn tokenizing_takes_linear_time_in_the_text_length() {
    let algorithms: Vec<_> = selected_algorithms()
        .into_iter()
        .filter(|&algorithm| {
            matches!(
                algorithm,
                Algorithm::English
                    | Algorithm::French
                    | Algorithm::Catalan
                    | Algorithm::Irish
                    | Algorithm::Esperanto
                    | Algorithm::Turkish
                    | Algorithm::Thai
                    | Algorithm::Japanese
                    | Algorithm::Korean
            ) && is_available(algorithm)
        })
        .collect();

    assert_linear_time(&algorithms, 20_000);
}

#[test]
#[ignore = "long: every algorithm, on texts of up to 800 000 characters"]
fn tokenizing_every_language_takes_linear_time_in_the_text_length() {
    let algorithms: Vec<_> = selected_algorithms()
        .into_iter()
        .filter(|&algorithm| is_available(algorithm))
        .collect();

    assert_linear_time(&algorithms, 100_000);
}
