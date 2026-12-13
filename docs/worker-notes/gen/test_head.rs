//! Checks that README.md (the crates.io page) is written for users of the crate. Each README example
//! has a copy below. The test runs the copy, and compares its printed text with the block after it.
//! The tool that wrote this file made the examples from one list; no printed result was typed.

use std::cell::RefCell;

const README: &str = include_str!("../README.md");
const SOURCE: &str = include_str!("readme_for_users.rs");
const LIB: &str = include_str!("../src/lib.rs");

type Example = fn() -> Result<(), Box<dyn core::error::Error>>;

thread_local! {
    static OUT: RefCell<String> = const { RefCell::new(String::new()) };
}

// The README examples print with `println!`. This copy of the macro keeps the text for the check.
macro_rules! println {
    ($($arg:tt)*) => {
        OUT.with(|out| {
            use core::fmt::Write as _;
            writeln!(out.borrow_mut(), $($arg)*).ok();
        })
    };
}
