//! Basic tokenization and text matching across languages using `language-tokenizer`.
//!
//! Run with:
//! `cargo run --example basic --features "snowball,japanese-icu,southeast-asian"`

use language_tokenizer::{Algorithm, MatchMode, MatchResult, find_all_matches, find_match, tokenize};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Stemming-backed European language tokenization & permissive case matching.
    let text = "The quick brown foxes are jumping quickly over lazy dogs.";
    let query = "jump quick";

    let haystack = tokenize(text, Algorithm::English, false)?;
    let needle = tokenize(query, Algorithm::English, false)?;

    println!("English tokens ({}):", haystack.len());
    for token in &haystack {
        println!("  text={:?} start={} len={}", token.text, token.start, token.len);
    }

    if let Some(matched) = find_match(
        &haystack,
        &needle,
        Algorithm::English,
        MatchMode::Both { threshold: 0.75 },
        false,
    ) {
        let chars: Vec<char> = text.chars().collect();
        let (offset, len) = match matched {
            MatchResult::Exact { offset, len } | MatchResult::Fuzzy { offset, len, .. } => {
                (offset as usize, len as usize)
            }
        };
        let snippet: String = chars[offset..offset + len].iter().collect();
        println!("Matched {matched:?} -> span=({offset}, {len}) -> {snippet:?}");
    }

    let cased_hay = tokenize("Running Foxes", Algorithm::English, true)?;
    let lower_ndl = tokenize("running foxes", Algorithm::English, true)?;
    assert!(find_match(&cased_hay, &lower_ndl, Algorithm::English, MatchMode::Exact, false).is_none());
    let permissive = find_match(&cased_hay, &lower_ndl, Algorithm::English, MatchMode::Exact, true);
    println!("Permissive case match: {permissive:?}");

    // 2. Finding all matches with fuzzy fallback.
    let multi = tokenize("color colour colr", Algorithm::English, false)?;
    let target = tokenize("color", Algorithm::English, false)?;
    let all = find_all_matches(
        &multi,
        &target,
        Algorithm::English,
        MatchMode::Both { threshold: 0.8 },
        false,
    );
    println!("All fuzzy/exact matches: {all:?}");

    // 3. `Algorithm::None` intentionally returns `Error::NoTokenizer`.
    match tokenize("hello", Algorithm::None, false) {
        Ok(tokens) => println!("Unexpected tokens: {tokens:?}"),
        Err(err) => println!("Algorithm::None returns expected error: {err}"),
    }

    // 4. Optional ICU CJK and Southeast Asian segmentation (requires `japanese-icu` & `southeast-asian`).
    match tokenize("東京駅で新しい本を買いました。", Algorithm::Japanese, false) {
        Ok(tokens) => println!("Japanese tokens: {tokens:?}"),
        Err(err) => println!("Japanese skipped: {err}"),
    }
    match tokenize("ภาษาไทยใช้งานได้ดี", Algorithm::Thai, false) {
        Ok(tokens) => println!("Thai tokens: {tokens:?}"),
        Err(err) => println!("Thai skipped: {err}"),
    }

    Ok(())
}
