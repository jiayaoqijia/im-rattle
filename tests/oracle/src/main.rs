// Copyright 2026 The im-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes what the Rust crate `im` 15.1.0 gives for each case of `tests/vector_test/src/cases.rs`, one line for each
//! case, into `tests/vectors/im.txt`.

use std::io::Write;

#[path = "../../vector_test/src/cases.rs"]
mod cases;
mod map;

fn main() {
    std::fs::create_dir_all("tests/vectors").unwrap();
    let file = std::fs::File::create("tests/vectors/im.txt").unwrap();
    let mut out = std::io::BufWriter::new(file);
    let mut count = 0;
    for number in 0..cases::GROUPS {
        for line in cases::group(number) {
            writeln!(out, "{}", line).unwrap();
            count += 1;
        }
    }
    println!("oracle: wrote {} cases to tests/vectors/im.txt", count);
}
