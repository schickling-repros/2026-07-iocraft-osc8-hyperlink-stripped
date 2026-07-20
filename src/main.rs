//! Minimal repro: an OSC 8 hyperlink passed as `Text` content is stripped by
//! iocraft, and the surrounding visible text is corrupted.
//!
//! Run: `cargo run`

use iocraft::prelude::*;

fn main() {
    // OSC 8 hyperlink: ESC ]8;;URL ESC \ "click-here" ESC ]8;; ESC \
    let link = "\x1b]8;;https://example.com\x1b\\click-here\x1b]8;;\x1b\\";

    let mut buf: Vec<u8> = Vec::new();
    element!(View { Text(content: link.to_string()) })
        .render(None)
        .write_ansi(&mut buf)
        .unwrap();
    let out = String::from_utf8_lossy(&buf);

    let has_osc8 = out.contains("\x1b]8");
    let text_intact = out.contains("click-here");
    println!("rendered ANSI bytes: {out:?}\n");
    println!("OSC8 escape present in output: {has_osc8}   (expected: true)");
    println!("visible link text intact:      {text_intact}   (expected: true)");
    println!(
        "\n=> {}",
        if !has_osc8 && !text_intact {
            "BUG: OSC8 hyperlink stripped AND visible text corrupted"
        } else if !has_osc8 {
            "BUG: OSC8 hyperlink stripped"
        } else {
            "OSC8 preserved (bug fixed?)"
        }
    );
}
