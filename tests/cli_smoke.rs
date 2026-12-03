use std::process::{Command, Output};

fn run(args: &[&str]) -> Output {
    // All exercised paths terminate in Clap before a forge backend can be created.
    Command::new(env!("CARGO_BIN_EXE_greg-repo-manager"))
        .args(args)
        .env_clear()
        .output()
        .expect("start greg-repo-manager")
}

#[test]
fn help_and_version_are_available_without_credentials() {
    let help = run(&["--help"]);
    assert!(help.status.success());
    let text = String::from_utf8(help.stdout).expect("UTF-8 help output");
    for expected in ["greg-repo-manager", "--backend", "profiles", "diff", "apply"] {
        assert!(text.contains(expected), "missing help entry: {expected}");
    }

    let version = run(&["--version"]);
    assert!(version.status.success());
    assert_eq!(
        String::from_utf8(version.stdout)
            .expect("UTF-8 version output")
            .trim(),
        concat!("greg-repo-manager ", env!("CARGO_PKG_VERSION")),
    );
}

#[test]
fn rejects_an_unknown_option_without_starting_ui() {
    let result = run(&["--not-a-real-option"]);
    assert_eq!(result.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&result.stderr).contains("--not-a-real-option"));
}
