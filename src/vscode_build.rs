use std::ffi::OsString;
use std::process::Command;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuildTarget {
    Lsp,
    Plugin,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedArgs {
    pub target: BuildTarget,
    pub skip_install: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlannedStep {
    pub program: String,
    pub args: Vec<String>,
}

impl PlannedStep {
    pub fn new(program: impl Into<String>, args: Vec<&str>) -> Self {
        Self {
            program: program.into(),
            args: args.into_iter().map(str::to_owned).collect(),
        }
    }
}

pub fn parse_args(args: &[OsString]) -> Result<ParsedArgs, String> {
    let mut target = None;
    let mut skip_install = false;

    for raw in args {
        let arg = raw.to_string_lossy();

        match arg.as_ref() {
            "lsp" => {
                if target.replace(BuildTarget::Lsp).is_some() {
                    return Err(format!("Build target provided multiple times.\n{}", usage()));
                }
            }
            "plugin" => {
                if target.replace(BuildTarget::Plugin).is_some() {
                    return Err(format!("Build target provided multiple times.\n{}", usage()));
                }
            }
            "--skip-install" => {
                skip_install = true;
            }
            "-h" | "--help" => {
                return Err(usage().to_string());
            }
            _ => {
                return Err(format!("Unknown argument: {arg}\n{}", usage()));
            }
        }
    }

    let target = target.ok_or_else(|| format!("Missing build target.\n{}", usage()))?;

    Ok(ParsedArgs {
        target,
        skip_install,
    })
}

pub fn plan_steps(target: BuildTarget, skip_install: bool) -> Vec<PlannedStep> {
    match target {
        BuildTarget::Lsp => vec![PlannedStep::new("cargo", vec!["build", "--release"])],
        BuildTarget::Plugin => {
            let mut steps = Vec::new();
            if !skip_install {
                steps.push(PlannedStep::new(
                    "npm",
                    vec!["install", "--prefix", "vscode-extension"],
                ));
            }
            steps.push(PlannedStep::new("cargo", vec!["build", "--release"]));
            steps.push(PlannedStep::new(
                "npm",
                vec!["run", "prepare:lsp-source", "--prefix", "vscode-extension"],
            ));
            steps.push(PlannedStep::new(
                "npm",
                vec!["run", "prepare:server", "--prefix", "vscode-extension"],
            ));
            steps.push(PlannedStep::new(
                "npm",
                vec!["run", "package:vsix:local", "--prefix", "vscode-extension"],
            ));
            steps
        }
    }
}

pub fn run_steps(steps: &[PlannedStep]) -> Result<(), String> {
    for step in steps {
        println!("> {}", render_step(step));

        let status = Command::new(&step.program)
            .args(&step.args)
            .status()
            .map_err(|error| format!("Failed to start `{}`: {error}", render_step(step)))?;

        if !status.success() {
            return Err(format!(
                "Command failed with status {status}: `{}`",
                render_step(step)
            ));
        }
    }

    Ok(())
}

pub fn usage() -> &'static str {
    "Usage: cargo run --bin csl-build -- <lsp|plugin> [--skip-install]"
}

fn render_step(step: &PlannedStep) -> String {
    if step.args.is_empty() {
        return step.program.clone();
    }

    format!("{} {}", step.program, step.args.join(" "))
}
