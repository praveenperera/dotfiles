//! Check shared skill files against the Codex schema and client-specific settings

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use eyre::{ensure, eyre, Result, WrapErr};
use serde_yaml::{Mapping, Value};
use tempfile::tempdir;

fn shared_document(source: &str, dir: &Path) -> Result<String> {
    let (header, body) = source
        .strip_prefix("---\n")
        .and_then(|text| text.split_once("\n---\n"))
        .ok_or_else(|| eyre!("missing skill frontmatter"))?;
    let mut fields: Mapping = serde_yaml::from_str(header)?;
    let original_len = fields.len();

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
    // pass unmodified documents through verbatim and retain unknown fields for Codex
    if fields.len() == original_len {
        return Ok(source.to_owned());
    }
    Ok(format!(
        "---\n{}---\n{body}",
        serde_yaml::to_string(&fields)?
    ))
}

fn nonempty(value: &Value) -> bool {
    value.as_str().is_some_and(|s| !s.trim().is_empty())
}

fn main() -> Result<()> {
    let codex = env::var_os("CODEX_HOME")
        .map(PathBuf::from)
        .or_else(|| env::home_dir().map(|home| home.join(".codex")))
        .ok_or_else(|| eyre!("cannot locate Codex home"))?;
    let validator = codex.join("skills/.system/skill-creator/scripts/quick_validate.py");
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let scratch = tempdir()?;
    let mut count = 0;
    for root in ["agents/skills", "agents/project-skills"] {
        for entry in fs::read_dir(repo.join(root))? {
            let dir = entry?.path();
            let path = dir.join("SKILL.md");
            if !dir.is_dir() {
                continue;
            }
            let document = shared_document(&fs::read_to_string(&path)?, &dir)
                .wrap_err_with(|| path.display().to_string())?;
            fs::write(scratch.path().join("SKILL.md"), document)?;
            let result = Command::new("python3")
                .arg(&validator)
                .arg(scratch.path())
                .output()?;
            ensure!(
                result.status.success(),
                "{}: {}{}",
                path.display(),
                String::from_utf8_lossy(&result.stdout),
                String::from_utf8_lossy(&result.stderr)
            );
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

    #[test]
    fn rejects_conflicting_invocation_policies() {
        let dir = tempdir().unwrap();
        let agents = dir.path().join("agents");
        fs::create_dir(&agents).unwrap();
        let source = "---\nname: demo\ndescription: Sample\ndisable-model-invocation: true\n---\n";
        let policy = agents.join("openai.yaml");
        fs::write(&policy, "policy:\n  allow_implicit_invocation: true\n").unwrap();
        assert!(shared_document(source, dir.path())
            .unwrap_err()
            .to_string()
            .contains("disagree"));
        fs::write(policy, "policy:\n  allow_implicit_invocation: false\n").unwrap();
        assert!(!shared_document(source, dir.path())
            .unwrap()
            .contains("disable-model-invocation"));
    }

    #[test]
    fn checks_client_fields_and_preserves_unknown_keys_and_body() {
        let source =
            "---\nname: demo\ndescription: Sample\naliases: [test]\nunknown: true\n---\n# Demo\n";
        let checked = shared_document(source, Path::new(".")).unwrap();
        assert!(checked.contains("unknown: true"));
        assert!(checked.ends_with("---\n# Demo\n"));
        assert!(!checked.contains("aliases:"));
        assert!(shared_document(&source.replace("[test]", "[false]"), Path::new(".")).is_err());
    }
}
