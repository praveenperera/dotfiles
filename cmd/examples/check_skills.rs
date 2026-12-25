//! Check shared skill files against the Codex schema, client-specific settings,
//! and local Markdown guide link integrity (pure Rust, no Python subprocesses)

use std::collections::HashSet;
use std::fs;
use std::path::Path;

use eyre::{ensure, eyre, Result, WrapErr};
use serde_yaml::{Mapping, Value};

const MAX_SKILL_NAME_LENGTH: usize = 64;
const MAX_DESCRIPTION_LENGTH: usize = 1024;
const ALLOWED_PROPERTIES: &[&str] = &[
    "name",
    "description",
    "license",
    "allowed-tools",
    "metadata",
];

fn split_frontmatter(source: &str) -> Result<(&str, &str)> {
    let rest = source
        .strip_prefix("---\n")
        .ok_or_else(|| eyre!("missing skill frontmatter"))?;
    let (header, body) = rest
        .split_once("\n---\n")
        .or_else(|| rest.strip_suffix("\n---").map(|h| (h, "")))
        .ok_or_else(|| eyre!("invalid frontmatter format"))?;
    Ok((header, body))
}

fn nonempty(value: &Value) -> bool {
    value.as_str().is_some_and(|s| !s.trim().is_empty())
}

fn validate_name(name: &str) -> Result<()> {
    let name = name.trim();
    if name.is_empty() {
        return Ok(());
    }
    ensure!(
        name.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-'),
        "Name '{name}' should be hyphen-case (lowercase letters, digits, and hyphens only)"
    );
    ensure!(
        !name.starts_with('-') && !name.ends_with('-') && !name.contains("--"),
        "Name '{name}' cannot start/end with hyphen or contain consecutive hyphens"
    );
    ensure!(
        name.chars().count() <= MAX_SKILL_NAME_LENGTH,
        "Name is too long ({} characters). Maximum is {MAX_SKILL_NAME_LENGTH} characters.",
        name.chars().count()
    );
    Ok(())
}

fn validate_description(description: &str) -> Result<()> {
    let description = description.trim();
    ensure!(
        !description.starts_with("[TODO:"),
        "Description contains an unfinished TODO placeholder"
    );
    if !description.is_empty() {
        ensure!(
            !description.contains('<') && !description.contains('>'),
            "Description cannot contain angle brackets (< or >)"
        );
        ensure!(
            description.chars().count() <= MAX_DESCRIPTION_LENGTH,
            "Description is too long ({} characters). Maximum is {MAX_DESCRIPTION_LENGTH} characters.",
            description.chars().count()
        );
    }
    Ok(())
}

/// Parses an opening/closing Markdown code fence prefix (matching quick_validate.py)
fn parse_fence(line: &str) -> Option<(char, usize, &str)> {
    let mut s = line.trim_start_matches([' ', '\t']);
    // optional list marker: `- `, `+ `, `* `, or `1. ` / `1) `
    if let Some(after) = s
        .strip_prefix('-')
        .or_else(|| s.strip_prefix('+'))
        .or_else(|| s.strip_prefix('*'))
    {
        if after.starts_with([' ', '\t']) {
            s = after.trim_start_matches([' ', '\t']);
        }
    } else {
        let digits = s.bytes().take_while(|b| b.is_ascii_digit()).count();
        if digits > 0 {
            let after_digits = &s[digits..];
            if let Some(after) = after_digits
                .strip_prefix('.')
                .or_else(|| after_digits.strip_prefix(')'))
            {
                if after.starts_with([' ', '\t']) {
                    s = after.trim_start_matches([' ', '\t']);
                }
            }
        }
    }

    let first = s.chars().next()?;
    if first != '`' && first != '~' {
        return None;
    }
    let len = s.chars().take_while(|&c| c == first).count();
    if len < 3 {
        return None;
    }
    Some((first, len, &s[len..]))
}

#[derive(Default)]
struct FenceTracker {
    open: Option<(char, usize)>,
}

impl FenceTracker {
    /// Returns true if `line` is a fence delimiter or lies inside an open code fence
    fn is_fenced(&mut self, line: &str) -> bool {
        if let Some((ch, len, rest)) = parse_fence(line) {
            match self.open {
                None => self.open = Some((ch, len)),
                Some((open_ch, open_len))
                    if ch == open_ch && len >= open_len && rest.trim().is_empty() =>
                {
                    self.open = None;
                }
                _ => {}
            }
            return true;
        }
        self.open.is_some()
    }
}

/// Replaces inline backtick code spans with spaces so Markdown link examples inside code are ignored
fn strip_inline_code(line: &str) -> String {
    let bytes = line.as_bytes();
    let mut out = String::with_capacity(line.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'`' {
            let run = bytes[i..].iter().take_while(|&&b| b == b'`').count();
            let close_start = i + run;
            let mut j = close_start;
            let mut found = None;
            while j < bytes.len() {
                if bytes[j] == b'`' {
                    let close_run = bytes[j..].iter().take_while(|&&b| b == b'`').count();
                    if close_run == run {
                        found = Some(j + close_run);
                        break;
                    }
                    j += close_run;
                } else {
                    j += 1;
                }
            }
            if let Some(end) = found {
                out.push(' ');
                i = end;
                continue;
            }
            out.push_str(&line[i..i + run]);
            i += run;
            continue;
        }
        let ch = line[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

fn percent_decode_path(raw: &str) -> String {
    let bytes = raw.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let hex = &raw[i + 1..i + 3];
            if let Ok(byte) = u8::from_str_radix(hex, 16) {
                out.push(byte);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8(out).unwrap_or_else(|_| raw.to_owned())
}

/// Extracts the destination path from a Markdown inline or reference link target
fn extract_link_destination(raw: &str) -> Option<&str> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Some(after) = trimmed.strip_prefix('<') {
        let end = after.find('>')?;
        return Some(after[..end].trim());
    }
    // split off optional Markdown link title after whitespace
    let dest = trimmed.split_whitespace().next().unwrap_or(trimmed);
    Some(dest)
}

fn check_local_md_target(dest: &str, dir: &Path) -> Result<()> {
    let path_part = dest
        .split('#')
        .next()
        .unwrap_or(dest)
        .split('?')
        .next()
        .unwrap_or(dest);
    if !path_part.ends_with(".md")
        || path_part.contains("://")
        || path_part.starts_with('/')
        || path_part.starts_with('~')
        || path_part.starts_with("mailto:")
    {
        return Ok(());
    }
    let decoded = percent_decode_path(path_part);
    let resolved = dir.join(&decoded);
    ensure!(
        resolved.is_file(),
        "broken local Markdown guide link '{dest}' (missing {})",
        resolved.display()
    );
    Ok(())
}

fn validate_body(body: &str, dir: &Path) -> Result<()> {
    let mut fences = FenceTracker::default();
    for line in body.lines() {
        if fences.is_fenced(line) {
            continue;
        }

        // unfinished TODO placeholder check
        let leading_spaces = line.bytes().take_while(|&b| b == b' ').count();
        if leading_spaces <= 3 {
            let trimmed = line[leading_spaces..].trim_end_matches([' ', '\t']);
            if trimmed.starts_with("[TODO:") && trimmed.ends_with(']') {
                return Err(eyre!(
                    "Skill instructions contain an unfinished TODO placeholder"
                ));
            }
        }

        let cleaned = strip_inline_code(line);

        // reference-style link definitions: `[label]: target "optional title"`
        let trimmed_clean = cleaned.trim_start();
        if let Some(after_open) = trimmed_clean.strip_prefix('[') {
            if let Some((_, rest)) = after_open.split_once("]:") {
                if let Some(dest) = extract_link_destination(rest) {
                    check_local_md_target(dest, dir)?;
                }
            }
        }

        // inline links: `[text](target "optional title")` or `[text](<target with space.md>)`
        let mut rest = cleaned.as_str();
        while let Some(start) = rest.find("](") {
            let after = &rest[start + 2..];
            let Some(end) = after.find(')') else {
                break;
            };
            let target = &after[..end];
            if let Some(dest) = extract_link_destination(target) {
                check_local_md_target(dest, dir)?;
            }
            rest = &after[end + 1..];
        }
    }
    Ok(())
}

fn validate_skill_document(source: &str, dir: &Path) -> Result<()> {
    let (header, body) = split_frontmatter(source)?;
    let mut fields: Mapping =
        serde_yaml::from_str(header).wrap_err("invalid YAML in frontmatter")?;

    // reject non-string keys (matching quick_validate.py) instead of silently dropping them
    for key in fields.keys() {
        ensure!(
            key.is_string(),
            "SKILL.md frontmatter key must be a string, got {key:?}"
        );
    }

    // Claude reads these settings at the top level, where Codex's validator rejects them
    for key in ["disable-model-invocation", "user-invocable"] {
        if let Some(value) = fields.remove(key) {
            let flag = value
                .as_bool()
                .ok_or_else(|| eyre!("{key} must be boolean"))?;
            if key == "disable-model-invocation" {
                let ui: Value =
                    serde_yaml::from_str(&fs::read_to_string(dir.join("agents/openai.yaml"))?)?;
                ensure!(
                    ui["policy"]["allow_implicit_invocation"] == Value::Bool(!flag),
                    "Claude and Codex invocation policies disagree"
                );
            }
        }
    }
    if let Some(hint) = fields.remove("argument-hint") {
        ensure!(nonempty(&hint), "expected a nonempty argument hint");
    }
    if let Some(aliases) = fields.remove("aliases") {
        ensure!(
            aliases
                .as_sequence()
                .is_some_and(|items| !items.is_empty() && items.iter().all(nonempty)),
            "expected a list of nonempty aliases"
        );
    }

    let allowed: HashSet<&str> = ALLOWED_PROPERTIES.iter().copied().collect();
    let mut unexpected: Vec<String> = fields
        .keys()
        .filter_map(|k| k.as_str())
        .filter(|k| !allowed.contains(k))
        .map(str::to_owned)
        .collect();
    if !unexpected.is_empty() {
        unexpected.sort();
        return Err(eyre!(
            "Unexpected key(s) in SKILL.md frontmatter: {}. Allowed properties are: {}",
            unexpected.join(", "),
            ALLOWED_PROPERTIES.join(", ")
        ));
    }

    let name = fields
        .get("name")
        .ok_or_else(|| eyre!("Missing 'name' in frontmatter"))?
        .as_str()
        .ok_or_else(|| eyre!("Name must be a string"))?;
    validate_name(name)?;

    let description = fields
        .get("description")
        .ok_or_else(|| eyre!("Missing 'description' in frontmatter"))?
        .as_str()
        .ok_or_else(|| eyre!("Description must be a string"))?;
    validate_description(description)?;

    validate_body(body, dir)?;
    Ok(())
}

fn main() -> Result<()> {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut count = 0;
    for root in ["agents/skills", "agents/project-skills"] {
        for entry in fs::read_dir(repo.join(root))? {
            let entry = entry?;
            let dir = entry.path();
            if !dir.is_dir() {
                if entry.file_type()?.is_symlink() {
                    eprintln!("warning: skipping dangling skill symlink {}", dir.display());
                }
                continue;
            }
            let path = dir.join("SKILL.md");
            let source = fs::read_to_string(&path).wrap_err_with(|| path.display().to_string())?;
            validate_skill_document(&source, &dir).wrap_err_with(|| path.display().to_string())?;
            count += 1;
        }
    }
    ensure!(count > 0, "no skills found");
    // emit summary to stderr so downstream `--json` recipes keep stdout machine-readable
    eprintln!("Validated {count} skills");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn rejects_conflicting_invocation_policies() {
        let dir = tempdir().unwrap();
        let agents = dir.path().join("agents");
        fs::create_dir(&agents).unwrap();
        let source = "---\nname: demo\ndescription: Sample\ndisable-model-invocation: true\n---\n";
        let policy = agents.join("openai.yaml");
        fs::write(&policy, "policy:\n  allow_implicit_invocation: true\n").unwrap();
        assert!(validate_skill_document(source, dir.path())
            .unwrap_err()
            .to_string()
            .contains("disagree"));
        fs::write(policy, "policy:\n  allow_implicit_invocation: false\n").unwrap();
        assert!(validate_skill_document(source, dir.path()).is_ok());
    }

    #[test]
    fn checks_client_fields_unknown_keys_and_non_string_keys() {
        let dir = tempdir().unwrap();
        let valid = "---\nname: demo-1\ndescription: Sample\naliases: [test]\n---\n# Demo\n";
        assert!(validate_skill_document(valid, dir.path()).is_ok());

        let bad_alias = valid.replace("[test]", "[false]");
        assert!(validate_skill_document(&bad_alias, dir.path()).is_err());

        let unknown = "---\nname: demo\ndescription: Sample\nunknown: true\n---\n# Demo\n";
        assert!(validate_skill_document(unknown, dir.path())
            .unwrap_err()
            .to_string()
            .contains("Unexpected key"));

        let int_key = "---\nname: demo\ndescription: Sample\n1: foo\n---\n# Demo\n";
        assert!(validate_skill_document(int_key, dir.path())
            .unwrap_err()
            .to_string()
            .contains("must be a string"));

        let bool_key = "---\nname: demo\ndescription: Sample\ntrue: foo\n---\n# Demo\n";
        assert!(validate_skill_document(bool_key, dir.path())
            .unwrap_err()
            .to_string()
            .contains("must be a string"));
    }

    #[test]
    fn validates_lengths_fences_todos_and_links() {
        let dir = tempdir().unwrap();
        fs::create_dir_all(dir.path().join("references")).unwrap();
        fs::write(dir.path().join("references/guide.md"), "# Guide\n").unwrap();
        fs::write(dir.path().join("references/my guide.md"), "# Spaced\n").unwrap();

        let bad_name = "---\nname: Bad_Name\ndescription: Sample\n---\n# Body\n";
        assert!(validate_skill_document(bad_name, dir.path()).is_err());

        let long_name = format!("---\nname: {}\ndescription: Sample\n---\n", "a".repeat(65));
        assert!(validate_skill_document(&long_name, dir.path()).is_err());

        let long_desc = format!("---\nname: demo\ndescription: {}\n---\n", "x".repeat(1025));
        assert!(validate_skill_document(&long_desc, dir.path()).is_err());

        let bad_desc = "---\nname: demo\ndescription: Use <tag>\n---\n# Body\n";
        assert!(validate_skill_document(bad_desc, dir.path()).is_err());

        let bare_todo = "---\nname: demo\ndescription: Sample\n---\n[TODO: finish]\n";
        assert!(validate_skill_document(bare_todo, dir.path()).is_err());

        // nested longer fence should keep inner shorter fence inside the code block
        let nested_fence = "---\nname: demo\ndescription: Sample\n---\n````md\n```txt\n[TODO: nested]\n```\n[missing](references/missing.md)\n````\n";
        assert!(validate_skill_document(nested_fence, dir.path()).is_ok());

        // inline code spans should not trigger false broken-link errors
        let inline_code = "---\nname: demo\ndescription: Sample\n---\nExample: `[name](references/missing.md)` and ``[b](references/missing.md)``.\n";
        assert!(validate_skill_document(inline_code, dir.path()).is_ok());

        // valid links: normal, titled, angle-bracketed, percent-encoded, and reference-style
        let good_links = "---\nname: demo\ndescription: Sample\n---\n\
            See [guide](references/guide.md#top \"Guide\"), \
            [spaced](<references/my guide.md>), \
            [enc](references/my%20guide.md), and [ref].\n\n\
            [ref]: references/guide.md \"Ref Title\"\n";
        assert!(validate_skill_document(good_links, dir.path()).is_ok());

        // broken links in all forms must fail
        for bad_line in [
            "See [missing](references/missing.md).",
            "See [titled](references/missing.md \"Title\").",
            "See [angle](<references/missing.md>).",
            "See [enc](references/my%20missing.md).",
            "[ref]: references/missing.md \"Title\"",
        ] {
            let doc = format!("---\nname: demo\ndescription: Sample\n---\n{bad_line}\n");
            assert!(
                validate_skill_document(&doc, dir.path())
                    .unwrap_err()
                    .to_string()
                    .contains("broken local Markdown guide link"),
                "expected failure for: {bad_line}"
            );
        }
    }
}
