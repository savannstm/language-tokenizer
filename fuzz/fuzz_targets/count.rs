//! Counts a text with any algorithm and checks the counts against each other.
//! Input: algorithm byte, options byte, one more byte, then the text. The bytes are those of the `tokenize` target, so
//! its seeds fit.

use language_tokenizer::{Algorithm, CjkMode};

#[path = "../../tests/support/count_oracle.rs"]
mod count_oracle;

pub fn main() {
    afl::fuzz!(|data: &[u8]| run(data));
}

fn run(data: &[u8]) {
    let [selector, options, _, input @ ..] = data else {
        return;
    };
    // -1 (`None`) through the last algorithm.
    let count = Algorithm::LAST_DISCRIMINANT as u8 + 2;
    let algorithm = Algorithm::try_from((selector % count) as i8 - 1).expect("in range");
    let mode = if options & 1 == 0 {
        CjkMode::Office
    } else {
        CjkMode::Dictionary
    };

    count_oracle::check_counts(&String::from_utf8_lossy(input), algorithm, mode);
}
