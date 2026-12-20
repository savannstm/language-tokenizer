use std::io::{Cursor, Write};

use zip::{ZipWriter, write::SimpleFileOptions};

use super::{Algorithm, Error, MAX_BUNDLE_BYTES, load_dictionary_bundle};

fn bundle_with_metadata(size: u64) -> Vec<u8> {
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    writer
        .start_file("metadata.json", SimpleFileOptions::default())
        .unwrap();
    writer.write_all(&vec![0; size as usize]).unwrap();
    writer.finish().unwrap().into_inner()
}

fn message(bundle: &[u8]) -> String {
    match load_dictionary_bundle(Algorithm::Korean, bundle) {
        Err(Error::NoDictionary(_, message)) => message,
        Err(error) => panic!("unexpected error: {error}"),
        Ok(_) => panic!("an incomplete bundle loaded"),
    }
}

#[test]
fn bundle_over_the_size_cap_is_refused_before_it_is_unpacked() {
    assert!(message(&bundle_with_metadata(MAX_BUNDLE_BYTES + 1)).contains("unpacks to more than"));
}

#[test]
fn bundle_exactly_at_the_size_cap_passes_the_budget() {
    assert!(message(&bundle_with_metadata(MAX_BUNDLE_BYTES)).contains("missing `char_def.bin`"));
}
