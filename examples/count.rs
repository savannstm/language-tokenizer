use language_tokenizer::{Algorithm, CjkMode, count};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // A word with an apostrophe is one word, a Han character or kana is a word of its own, as in Word and LibreOffice.
    for (text, algorithm) in [
        ("Don't stop. It's l'homme!\nSecond paragraph.", Algorithm::None),
        ("私は東京に行きました。", Algorithm::Japanese),
    ] {
        let counts = count(text, algorithm, CjkMode::Office)?;
        println!("{text:?}\n  {counts:?}");
    }

    // Dictionary words need a Japanese backend, such as `japanese-icu`.
    match count("飲んだ", Algorithm::Japanese, CjkMode::Dictionary) {
        Ok(counts) => println!("Japanese dictionary words: {}", counts.words),
        Err(err) => println!("No dictionary words: {err}"),
    }

    // Thai needs the ICU dictionary of `southeast-asian`.
    match count("ภาษาไทย", Algorithm::Thai, CjkMode::Office) {
        Ok(counts) => println!("Thai words: {}", counts.words),
        Err(err) => println!("No Thai words: {err}"),
    }

    Ok(())
}
