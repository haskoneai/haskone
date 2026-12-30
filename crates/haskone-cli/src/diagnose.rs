//! `haskone-dev diagnose`: the findings of milestone M4
//! (docs/project/phase-1-plan.md, section 7) in a terminal, and the actions
//! that fix them, each run only after the user confirms it.

use haskone_core::CLI;
use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};

use haskone_core::diagnosis::{self, Action, Finding};
use haskone_core::part::Part;
use haskone_core::stack::{self, Problem, Stack};

use crate::{PLATFORM, failed, load, running_part};

/// Prints a finding: its summary, evidence and numbered actions, numbered
/// from `first`. Returns the next free number.
pub(crate) fn print(finding: &Finding, first: usize) -> usize {
    println!("  - {}", finding.summary);
    for line in &finding.details {
        println!("      {line}");
    }
    let mut number = first;
    for action in &finding.actions {
        println!("      [{number}] {}", action.describe());
        number += 1;
    }
    number
}

/// Prints the problems that keep the stack from starting, with the actions
/// `haskone-dev diagnose --fix <n>` runs.
pub(crate) fn print_problems(problems: &[Problem]) {
    println!("The stack cannot start:");
    let mut number = 1;
    for problem in problems {
        match &problem.finding {
            Some(finding) => number = print(finding, number),
            None => println!("  - {}", problem.message.replace('\n', "\n    ")),
        }
    }
    if number > 1 {
        println!("Run `{CLI} diagnose --fix <number>` to take one of these actions.");
    }
}

/// Everything wrong with the stack now, in the order a person would fix it.
fn findings(root: &Path, stack: &Stack) -> Vec<Finding> {
    let mut found = Vec::new();
    let plain = |message: String| Finding {
        summary: message,
        details: Vec::new(),
        actions: Vec::new(),
    };
    for part in Part::ALL {
        if running_part(root, part).is_some() {
            // Its own servers hold its ports: look at the ones that failed.
            for (name, code) in failed(root, part) {
                found.push(diagnosis::exited(
                    &name,
                    None,
                    code,
                    &stack.error_logs(&name),
                ));
            }
        } else if part == Part::Web || !crate::ai_with_web(root) {
            for problem in stack.diagnose(PLATFORM.as_ref(), part) {
                found.push(match problem.finding {
                    Some(finding) => finding,
                    None => plain(problem.message),
                });
            }
        }
    }
    let https = stack
        .ports()
        .iter()
        .any(|(_, setting)| setting.ends_with("https_port"));
    if https
        && let Ok(authority) = stack.authority()
        && !PLATFORM.is_ca_trusted(authority.der()).unwrap_or(true)
    {
        found.push(Finding {
            summary: "Browsers warn on the stack's HTTPS addresses: its certificate authority is not trusted yet.".to_owned(),
            details: Vec::new(),
            actions: vec![Action::Trust],
        });
    }
    if https
        && let Some(profiles) = firefox_profiles()
        && let Some(finding) = diagnosis::firefox(&profiles)
    {
        found.push(finding);
    }
    found
}

fn firefox_profiles() -> Option<PathBuf> {
    if cfg!(windows) {
        let appdata = std::env::var_os("APPDATA")?;
        Some(PathBuf::from(appdata).join(r"Mozilla\Firefox\Profiles"))
    } else {
        None
    }
}

/// `diagnose [--fix <n>] [--yes]`.
pub(crate) fn diagnose(root: &Path, args: &[String]) -> Result<(), String> {
    let stack = load(root)?;
    let fix = match args.iter().position(|a| a == "--fix") {
        Some(at) => Some(
            args.get(at + 1)
                .and_then(|n| n.parse::<usize>().ok())
                .filter(|&n| n > 0)
                .ok_or(concat!(
                    "--fix needs an action number from `",
                    haskone_brand::cli!(),
                    " diagnose`"
                ))?,
        ),
        None => None,
    };
    let yes = args.iter().any(|a| a == "--yes");
    let expect = match args.iter().position(|a| a == "--expect") {
        Some(at) => Some(args.get(at + 1).ok_or("--expect needs the action's text")?),
        None => None,
    };
    let found = findings(root, &stack);
    let Some(wanted) = fix else {
        if args.iter().any(|a| a == "--json") {
            println!("{}", json(&found));
            return Ok(());
        }
        if found.is_empty() {
            println!("No problems found.");
            return Ok(());
        }
        println!("Found:");
        let mut number = 1;
        for finding in &found {
            number = print(finding, number);
        }
        if number > 1 {
            println!("Run `{CLI} diagnose --fix <number>` to take one of these actions.");
        }
        return Ok(());
    };
    // Numbered as the listing numbers them; found afresh, so a stale number
    // names whatever is wrong now, which the confirmation shows.
    let action = found
        .iter()
        .flat_map(|f| &f.actions)
        .nth(wanted - 1)
        .ok_or_else(|| {
            format!("There is no action {wanted} now; run `{CLI} diagnose` to list them.")
        })?;
    // A caller that confirmed the action itself names it: a number that
    // has come to mean another action since does nothing.
    if let Some(expect) = expect
        && *expect != action.describe()
    {
        return Err(format!(
            "Action {wanted} is now: {}\nNothing was done; look at the findings again.",
            action.describe()
        ));
    }
    match action {
        Action::EndProcess { pid, path, .. } => {
            let path = path.as_ref().ok_or_else(|| {
                format!(
                    "Process {pid}'s program could not be read, so it is not ended from here; end it in the task manager."
                )
            })?;
            if !confirm(&action.describe(), yes)? {
                return Ok(());
            }
            PLATFORM
                .end_process(*pid, path)
                .map_err(|e| e.to_string())?;
            println!("Ended process {pid}.");
        }
        Action::UsePort { section, key, port } => {
            if !confirm(&action.describe(), yes)? {
                return Ok(());
            }
            stack::set_number(root, &[section], key, i64::from(*port)).map_err(|p| p.message)?;
            println!("Set [{section}] {key} = {port}.");
        }
        Action::Install { service, .. } => {
            if !confirm(&action.describe(), yes)? {
                return Ok(());
            }
            crate::versions::install(root, Some(service), None)?;
        }
        Action::Trust => {
            if !confirm(&action.describe(), yes)? {
                return Ok(());
            }
            crate::sites::trust(&stack)?;
        }
        Action::StopService { .. } | Action::ReadLog { .. } | Action::Manual { .. } => {
            println!("This one is done outside {CLI}:\n  {}", action.describe());
        }
    }
    Ok(())
}

/// The findings for a program to read (`diagnose --json`), each action
/// with the number `--fix` takes and whether `--fix` carries it out.
fn json(found: &[Finding]) -> String {
    let mut number = 0;
    let list: Vec<serde_json::Value> = found
        .iter()
        .map(|finding| {
            let actions: Vec<serde_json::Value> = finding
                .actions
                .iter()
                .map(|action| {
                    number += 1;
                    let (kind, runs) = match action {
                        Action::EndProcess { .. } => ("endProcess", true),
                        Action::UsePort { .. } => ("usePort", true),
                        Action::StopService { .. } => ("stopService", false),
                        Action::ReadLog { .. } => ("readLog", false),
                        Action::Manual { .. } => ("manual", false),
                        Action::Install { .. } => ("install", true),
                        Action::Trust => ("trust", true),
                    };
                    let service = match action {
                        Action::Install { service, .. } => service.as_str(),
                        _ => "",
                    };
                    serde_json::json!({
                        "number": number,
                        "kind": kind,
                        "text": action.describe(),
                        "runs": runs,
                        "service": service,
                    })
                })
                .collect();
            serde_json::json!({
                "summary": finding.summary,
                "details": finding.details,
                "actions": actions,
            })
        })
        .collect();
    serde_json::Value::Array(list).to_string()
}

/// Asks the user to confirm `what`; `yes` answers for them.
fn confirm(what: &str, yes: bool) -> Result<bool, String> {
    println!("{what}");
    if yes {
        return Ok(true);
    }
    print!("Do it? [y/N] ");
    let _ = std::io::stdout().flush();
    let mut answer = String::new();
    std::io::stdin()
        .lock()
        .read_line(&mut answer)
        .map_err(|e| format!("cannot read the answer: {e}"))?;
    let yes = matches!(answer.trim(), "y" | "Y" | "yes" | "Yes");
    if !yes {
        println!("Nothing changed.");
    }
    Ok(yes)
}
