//! The tokenize target, built with Lindera's embedded dictionaries instead of ICU for CJK.

#[path = "tokenize.rs"]
mod tokenize;

fn main() {
    tokenize::main();
}
