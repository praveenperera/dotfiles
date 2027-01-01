//! Render the portable startup file for checkouts without cmd

use std::fs;
use std::path::Path;

use askama::Template;
use eyre::Result;

#[derive(Template)]
#[template(path = "zshrc.j2")]
struct Zshrc;

fn main() -> Result<()> {
    let target = Path::new(env!("CARGO_MANIFEST_DIR")).join("../managed-shell/zshrc");
    fs::write(target, format!("{}\n", Zshrc.render()?))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checked_in_zshrc_matches_template() {
        assert_eq!(
            include_str!("../../managed-shell/zshrc"),
            format!("{}\n", Zshrc.render().unwrap()),
            "run `cargo run --example zshrc` in cmd/"
        );
    }
}
