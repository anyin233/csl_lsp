use std::env;
use std::process;

use csl_lsp::vscode_build::{parse_args, plan_steps, run_steps};

fn main() {
    let args: Vec<_> = env::args_os().skip(1).collect();

    let parsed = match parse_args(&args) {
        Ok(parsed) => parsed,
        Err(message) => {
            eprintln!("{message}");
            process::exit(2);
        }
    };

    let steps = plan_steps(parsed.target, parsed.skip_install);
    if let Err(message) = run_steps(&steps) {
        eprintln!("{message}");
        process::exit(1);
    }
}
