use std::collections::HashSet;
use std::error::Error;

use lightningcss::stylesheet::{MinifyOptions, ParserOptions, PrinterOptions, StyleSheet};
use lightningcss::targets::Browsers;

fn main() -> Result<(), Box<dyn Error>> {
    let source_css = include_str!("src/style.css");
    let mut stylesheet = StyleSheet::parse(&source_css, ParserOptions::default())?;
    stylesheet.minify(MinifyOptions {
        targets: Browsers::from_browserslist(["defaults"])?.into(),
        unused_symbols: HashSet::new(),
    })?;
    std::fs::write(
        "static/style.css",
        stylesheet.to_css(PrinterOptions::default())?.code,
    )?;

    println!("cargo::rerun-if-changed=src/style.css");
    println!("cargo::rerun-if-changed=build.rs");
    Ok(())
}
