//! Loads a Lindera dictionary bundle, and tokenizes with it if it loads.
//! Input: mode byte, then either a raw zip archive (bit 0 clear), or the nine dictionary files separated by `#lt#`
//! (bit 0 set), which the harness zips itself so that mutations get past the archive's CRCs into Lindera's loaders.

use std::io::{Cursor, Write};

use language_tokenizer::{Algorithm, set_dictionary_bundle, tokenize};
use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

const FILES: [&str; 9] = [
    "metadata.json",
    "char_def.bin",
    "unk.bin",
    "matrix.mtx",
    "dict.trie",
    "dict.valsidx",
    "dict.vals",
    "dict.wordsidx",
    "dict.words",
];

fn main() {
    afl::fuzz!(|data: &[u8]| run(data));
}

fn run(data: &[u8]) {
    let [mode, input @ ..] = data else {
        return;
    };
    let zipped;
    let bundle = if mode & 1 == 0 {
        input
    } else {
        zipped = zip_parts(input, mode & 2 != 0);
        &zipped
    };

    if matches!(set_dictionary_bundle(Algorithm::Korean, Some(bundle)), Ok(true)) {
        let _ = tokenize("안녕하세요 세계, 한국어 형태소 분석기입니다.", Algorithm::Korean, false);
        // The tokenizer is built once per process, after which every bundle is refused unparsed. A fresh process
        // from the fork server keeps the next inputs useful.
        std::process::exit(0);
    }
}

fn zip_parts(input: &[u8], nested: bool) -> Vec<u8> {
    let mut writer = ZipWriter::new(Cursor::new(Vec::with_capacity(input.len() + 1024)));
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    let mut parts = split(input);
    for name in FILES {
        let path = if nested {
            format!("lindera-ko-dic/{name}")
        } else {
            name.to_owned()
        };
        writer.start_file(path, options).expect("in-memory zip");
        writer
            .write_all(parts.next().unwrap_or_default())
            .expect("in-memory zip");
    }
    writer.finish().expect("in-memory zip").into_inner()
}

/// Splits on `#lt#`, dropping the separators.
fn split(mut rest: &[u8]) -> impl Iterator<Item = &[u8]> {
    let mut done = false;
    core::iter::from_fn(move || {
        if done {
            return None;
        }
        let Some(at) = rest.windows(4).position(|window| window == b"#lt#") else {
            done = true;
            return Some(rest);
        };
        let part = &rest[..at];
        rest = &rest[at + 4..];
        Some(part)
    })
}
