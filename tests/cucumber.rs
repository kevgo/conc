#![allow(clippy::panic)]
use cucumber::gherkin::Step;
use cucumber::{World as _, given, then, when};
use serde_json::Value;
use std::collections::HashMap;
use tokio::process::Command;

#[derive(Debug, Default, cucumber::World)]
struct World {
    workspace: Option<tempfile::TempDir>,
    env: HashMap<String, String>,
    output: Option<std::process::Output>,
    want_stdout: Vec<String>,
    want_stderr: Vec<String>,
    stdout_checked: bool,
}

#[given("I'm in an empty folder")]
fn in_empty_folder(world: &mut World) {
    world.workspace = Some(tempfile::tempdir().unwrap());
}

#[given(expr = "the environment variable {word} is {string}")]
fn set_env(world: &mut World, name: String, value: String) {
    world.env.insert(name, value);
}

#[when("I run")]
async fn i_run(world: &mut World, step: &Step) {
    let command = step.docstring().unwrap().trim();
    let mut args = shellwords::split(command).unwrap().into_iter();
    let mut executable = args.next().unwrap();
    if executable == "conc" {
        let cwd = std::env::current_dir().unwrap();
        let conc_path = cwd.join("target/debug/conc");
        executable = conc_path.to_string_lossy().to_string();
    }
    let mut command = Command::new(executable);
    command.args(args).envs(&world.env);
    if let Some(workspace) = &world.workspace {
        command.current_dir(workspace);
    }
    world.output = Some(command.output().await.unwrap());
}

#[then(expr = "the exit code is {int}")]
fn the_exit_code_is(world: &mut World, expected: i32) {
    let Some(output) = world.output.as_ref() else {
        panic!("No command ran");
    };
    assert_eq!(output.status.code().unwrap(), expected);
}

#[then("STDOUT contains:")]
fn stdout_contains(world: &mut World, step: &Step) {
    let want_block = step.docstring().unwrap().trim();
    world.want_stdout.push(want_block.to_owned());
}

#[then("STDOUT is JSON:")]
#[then("STDOUT is JSON in any order:")]
fn stdout_is_json(world: &mut World, step: &Step) {
    let output = world.output.as_ref().unwrap();
    world.stdout_checked = true;
    let mut have: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    let mut want: Vec<Value> = serde_json::from_str(step.docstring().unwrap()).unwrap();
    if step.value.contains("in any order") {
        for results in [&mut have, &mut want] {
            results.sort_by(|a, b| a["name"].as_str().cmp(&b["name"].as_str()));
        }
    }
    for (result, expected) in have.iter_mut().zip(&want) {
        // The Windows shell may be installed under a machine-specific path.
        let command_line = result["command_line"].as_str().unwrap();
        let (_, args) = command_line.split_once(SHELL).unwrap();
        result["command_line"] = format!("{{shell}}{args}").into();
        if expected["error"] == "{error}" {
            assert_ne!(result["error"].as_str().unwrap(), "");
            result["error"] = "{error}".into();
        }
    }
    pretty::assert_eq!(have, want);
}

#[then("STDERR contains:")]
fn stderr_contains(world: &mut World, step: &Step) {
    let want_block = step.docstring().unwrap().trim();
    world.want_stderr.push(want_block.to_owned());
}

/// the program and first argument used to run commands in a shell, per platform
#[cfg(unix)]
const SHELL: &str = "sh -c";

/// the program and first argument used to run commands in a shell, per platform
#[cfg(windows)]
const SHELL: &str = "bash.exe -c";

#[then("the output is empty")]
fn the_output_is_empty(world: &mut World) {
    let Some(output) = world.output.as_ref() else {
        panic!("No command ran");
    };
    assert!(
        output.stdout.is_empty(),
        "Expected stdout to be empty but got: {}",
        String::from_utf8_lossy(&output.stdout)
    );
    assert!(
        output.stderr.is_empty(),
        "Expected stderr to be empty but got: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[then("STDERR is empty")]
fn stderr_is_empty(world: &mut World) {
    let Some(output) = world.output.as_ref() else {
        panic!("No command ran");
    };
    assert!(
        output.stderr.is_empty(),
        "Expected stderr to be empty but got: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    World::cucumber()
        .after(|_feature, _rule, _scenario, _ev, world| {
            Box::pin(async move {
                let Some(world) = world else {
                    panic!("No world");
                };
                let Some(output) = world.output.as_ref() else {
                    panic!("No command ran");
                };
                if !world.stdout_checked {
                    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
                    test_helpers::verify_output("stdout", stdout, &world.want_stdout, SHELL);
                }
                let stderr = String::from_utf8_lossy(&output.stderr).to_string();
                test_helpers::verify_output("stderr", stderr, &world.want_stderr, SHELL);
            })
        })
        .filter_run_and_exit("features", |_, _, scenario| {
            cfg!(unix) || !scenario.tags.iter().any(|tag| tag == "unix")
        })
        .await;
}
