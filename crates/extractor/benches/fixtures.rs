//! Dev bench target for the ASR narration fixture.
//!
//! The spoken script lives here, outside library source. `vts-extract bench`
//! includes the same file when it generates the recording.

fn main() {
    let speech = include_str!("speech.txt");
    assert!(speech.contains("create a new project directory"));
    assert!(speech.contains("add a small example file"));
    println!("speech fixture: {} chars", speech.chars().count());
}
