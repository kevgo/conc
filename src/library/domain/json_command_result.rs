use serde::{Deserialize, Serialize};

/// data for one command in the JSON array
#[derive(Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct JsonCommandResult {
    /// The full command line, including the shell when used.
    pub command_line: String,

    /// The failure message, or `null` on success.
    pub error: Option<String>,

    /// The command's exit code, or 1 if no exit code was available.
    pub exit_code: i32,

    /// The command's display name.
    pub name: String,

    /// Captured standard error, empty when redirected to standard output.
    pub stderr: String,

    /// Captured standard output.
    pub stdout: String,
}
