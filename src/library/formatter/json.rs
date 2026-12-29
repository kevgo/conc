use super::{CallResult, Formatter, LaunchError};
use crate::JsonCommandResult;
use std::io::{self, Write};
use std::process::Output;

pub(super) struct Json {
    stderr_to_stdout: bool,
    results: Vec<JsonCommandResult>,
}

impl Json {
    pub(super) fn new(stderr_to_stdout: bool) -> Self {
        Self {
            stderr_to_stdout,
            results: Vec::new(),
        }
    }

    fn command_result(&self, call: CallResult) -> JsonCommandResult {
        let Output {
            mut stdout,
            mut stderr,
            status,
        } = call.output;
        if self.stderr_to_stdout {
            stdout.append(&mut stderr);
        }
        let exit_code = status.code();
        let error = match exit_code {
            _ if call.error_from_output => {
                Some("Command produced output with --error-on-output enabled.".to_owned())
            }
            Some(0) => None,
            Some(code) => Some(format!("Command exited with code {code}.")),
            None => Some(format!("Command terminated by {status}.")),
        };
        JsonCommandResult {
            command_line: call.command_line,
            error,
            exit_code: exit_code.unwrap_or(1),
            name: call.name,
            stderr: String::from_utf8_lossy(&stderr).into_owned(),
            stdout: String::from_utf8_lossy(&stdout).into_owned(),
        }
    }

    fn write_to<W: Write>(&self, mut writer: W) -> io::Result<()> {
        serde_json::to_writer(&mut writer, &self.results)?;
        writeln!(writer)
    }
}

impl Formatter for Json {
    fn command_succeeded(&mut self, call: CallResult) {
        self.results.push(self.command_result(call));
    }

    fn command_failed(&mut self, call: CallResult) {
        self.results.push(self.command_result(call));
    }

    fn command_launch_failed(&mut self, error: LaunchError) {
        self.results.push(JsonCommandResult {
            command_line: error.command_line,
            error: Some(error.error.to_string()),
            exit_code: 1,
            name: error.name,
            stderr: String::new(),
            stdout: String::new(),
        });
    }

    fn all_finished(self: Box<Self>) -> Result<(), String> {
        self.write_to(io::stdout().lock())
            .map_err(|err| format!("Cannot write JSON: {err}"))
    }
}
