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

fn validate_body_todos(body: &str) -> Result<()> {
    let mut fence: Option<(char, usize)> = None;
    for line in body.lines() {
        if let Some((ch, len, rest)) = parse_fence(line) {
            match fence {
                None => fence = Some((ch, len)),
                Some((open_ch, open_len))
                    if ch == open_ch && len >= open_len && rest.trim().is_empty() =>
                {
                    fence = None;
                }
                _ => {}
            }
            continue;
        }
        if fence.is_none() {
            let leading_spaces = line.bytes().take_while(|&b| b == b' ').count();
            if leading_spaces <= 3 {
                let trimmed = line[leading_spaces..].trim_end_matches([' ', '\t']);
                if trimmed.starts_with("[TODO:") && trimmed.ends_with(']') {
                    return Err(eyre!(
                        "Skill instructions contain an unfinished TODO placeholder"
                    ));
                }
            }
        }
    }
    Ok(())
}

/// Checks that relative local `.md` guide links inside SKILL.md exist on disk
fn validate_local_md_links(body: &str, dir: &Path) -> Result<()> {
    let mut fence: Option<(char, usize)> = None;
    for line in body.lines() {
        if let Some((ch, len, rest)) = parse_fence(line) {
            match fence {
                None => fence = Some((ch, len)),
                Some((open_ch, open_len))
                    if ch == open_ch && len >= open_len && rest.trim().is_empty() =>
                {
                    fence = None;
                }
                _ => {}
            }
            continue;
        }
        if fence.is_some() {
            continue;
        }

        let mut rest = line;
        while let Some(start) = rest.find("](") {
            let after = &rest[start + 2..];
            let Some(end) = after.find(')') else {
                break;
            };
            let target = &after[..end];
            let path_part = target.split('#').next().unwrap_or(target);
            if path_part.ends_with(".md")
                && !path_part.contains("://")
                && !path_part.starts_with('/')
                && !path_part.starts_with('~')
                && path_part
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'/' | b'-'))
            {
                let resolved = dir.join(path_part);
                ensure!(
                    resolved.is_file(),
                    "broken local Markdown guide link '{target}' (missing {})",
                    resolved.display()
                );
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

    validate_body_todos(body)?;
    validate_local_md_links(body, dir)?;
    Ok(())
}

fn main() -> Result<()> {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut count = 0;
    for root in ["agents/skills", "agents/project-skills"] {
        for entry in fs::read_dir(repo.join(root))? {
            let dir = entry?.path();
            if !dir.is_dir() {
                continue;
            }
            let path = dir.join("SKILL.md");
            let source = fs::read_to_string(&path).wrap_err_with(|| path.display().to_string())?;
            validate_skill_document(&source, &dir).wrap_err_with(|| path.display().to_string())?;
            count += 1;
        }
    }
    ensure!(count > 0, "no skills found");
    println!("Validated {count} skills");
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
    fn checks_client_fields_and_rejects_unknown_keys() {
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
    }

    #[test]
    fn validates_name_description_todos_and_links() {
        let dir = tempdir().unwrap();
        fs::create_dir_all(dir.path().join("references")).unwrap();
        fs::write(dir.path().join("references/guide.md"), "# Guide\n").unwrap();

        let bad_name = "---\nname: Bad_Name\ndescription: Sample\n---\n# Body\n";
        assert!(validate_skill_document(bad_name, dir.path()).is_err());

        let bad_desc = "---\nname: demo\ndescription: Use <tag>\n---\n# Body\n";
        assert!(validate_skill_document(bad_desc, dir.path()).is_err());

        let bare_todo = "---\nname: demo\ndescription: Sample\n---\n[TODO: finish]\n";
        assert!(validate_skill_document(bare_todo, dir.path()).is_err());

        let fenced_todo =
            "---\nname: demo\ndescription: Sample\n---\n```md\n[TODO: example]\n```\n";
        assert!(validate_skill_document(fenced_todo, dir.path()).is_ok());

        let good_link =
            "---\nname: demo\ndescription: Sample\n---\nSee [guide](references/guide.md#top).\n";
        assert!(validate_skill_document(good_link, dir.path()).is_ok());

        let broken_link =
            "---\nname: demo\ndescription: Sample\n---\nSee [missing](references/missing.md).\n";
        assert!(validate_skill_document(broken_link, dir.path())
            .unwrap_err()
            .to_string()
            .contains("broken local Markdown guide link"));
    }
}
