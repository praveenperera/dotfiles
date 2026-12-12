use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::process::Command;

#[test]
fn never_uses_the_active_work_login_or_retries_without_pins() {
    let dir = tempfile::tempdir().unwrap();
    let gcloud = dir.path().join("gcloud");
    fs::write(
        &gcloud,
        "#!/bin/sh\nprintf '%s\\n' \"$*\" >> \"$HOME/calls\"\nexit 1\n",
    )
    .unwrap();
    fs::set_permissions(&gcloud, fs::Permissions::from_mode(0o755)).unwrap();
    let calls = dir.path().join("calls");
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_cmd"));
    cmd.args(["b", "gcp", "--output", "json"])
        .env_clear()
        .env("PATH", dir.path())
        .env("HOME", dir.path())
        .env("CLOUDSDK_CORE_ACCOUNT", "work@example.com")
        .env("CLOUDSDK_CORE_PROJECT", "work");

    let unconfigured = cmd.output().unwrap();
    assert!(!unconfigured.status.success());
    assert!(String::from_utf8_lossy(&unconfigured.stderr).contains("CMD_GCP_BILLING_ACCOUNT_EMAIL"));
    assert!(!calls.exists());

    let unauthenticated = cmd
        .env("CMD_GCP_BILLING_ACCOUNT_EMAIL", "ppraveen25@gmail.com")
        .env("CMD_GCP_PROJECT", "gen-lang-client-0828469940")
        .output()
        .unwrap();
    assert!(!unauthenticated.status.success());
    assert!(String::from_utf8_lossy(&unauthenticated.stderr)
        .contains("gcloud auth login ppraveen25@gmail.com --no-activate"));
    assert_eq!(
        fs::read_to_string(calls).unwrap(),
        "auth print-access-token --quiet --account=ppraveen25@gmail.com --project=gen-lang-client-0828469940\n"
    );
}
