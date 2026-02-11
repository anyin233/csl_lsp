use std::ffi::OsString;

use csl_lsp::vscode_build::{parse_args, plan_steps, BuildTarget, PlannedStep};

fn to_args(parts: &[&str]) -> Vec<OsString> {
    parts.iter().map(OsString::from).collect()
}

#[test]
fn parse_args_accepts_lsp_target() {
    let parsed = parse_args(&to_args(&["lsp"])).expect("lsp target should parse");
    assert_eq!(parsed.target, BuildTarget::Lsp);
    assert!(!parsed.skip_install);
}

#[test]
fn parse_args_accepts_plugin_target_and_skip_install() {
    let parsed = parse_args(&to_args(&["plugin", "--skip-install"]))
        .expect("plugin target should parse");
    assert_eq!(parsed.target, BuildTarget::Plugin);
    assert!(parsed.skip_install);
}

#[test]
fn parse_args_rejects_unknown_target() {
    let error = parse_args(&to_args(&["unknown"])).expect_err("unknown target should fail");
    assert!(error.contains("Usage:"));
}

#[test]
fn plan_steps_for_lsp_contains_only_release_build() {
    let steps = plan_steps(BuildTarget::Lsp, false);
    assert_eq!(
        steps,
        vec![PlannedStep::new("cargo", vec!["build", "--release"])]
    );
}

#[test]
fn plan_steps_for_plugin_contains_full_packaging_pipeline() {
    let steps = plan_steps(BuildTarget::Plugin, false);

    assert_eq!(steps[0], PlannedStep::new("npm", vec!["install", "--prefix", "vscode-extension"]));
    assert!(steps.contains(&PlannedStep::new(
        "cargo",
        vec!["build", "--release"]
    )));
    assert!(steps.contains(&PlannedStep::new(
        "npm",
        vec!["run", "prepare:lsp-source", "--prefix", "vscode-extension"]
    )));
    assert!(steps.contains(&PlannedStep::new(
        "npm",
        vec!["run", "prepare:server", "--prefix", "vscode-extension"]
    )));
    assert!(steps.contains(&PlannedStep::new(
        "npm",
        vec![
            "run",
            "package:vsix:local",
            "--prefix",
            "vscode-extension"
        ]
    )));
}

#[test]
fn plan_steps_for_plugin_can_skip_npm_install() {
    let steps = plan_steps(BuildTarget::Plugin, true);
    assert!(!steps.contains(&PlannedStep::new(
        "npm",
        vec!["install", "--prefix", "vscode-extension"]
    )));
}
