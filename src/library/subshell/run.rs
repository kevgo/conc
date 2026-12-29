use super::LaunchError;
use crate::Executable;
use nonempty::NonEmpty;
use std::process::Output;
use std::sync::mpsc::Sender;

/// Runs the given sequence of executables and communicates the results through the given MPSC sender.
pub fn run(
    runnable: NonEmpty<Executable>,
    sender: &Sender<Result<CallResult, LaunchError>>,
    error_on_output: bool,
) {
    for executable in runnable {
        let result = execute(executable, error_on_output);
        let succeeded = result.as_ref().is_ok_and(CallResult::succeeded);
        let _ = sender.send(result);
        if !succeeded {
            break;
        }
    }
}

/// Returns the captured output even when the command exits unsuccessfully.
fn execute(executable: Executable, error_on_output: bool) -> Result<CallResult, LaunchError> {
    let command_line = executable.command_line();
    let Executable { mut command, name } = executable;
    let output = match command.output() {
        Ok(output) => output,
        Err(error) => {
            return Err(LaunchError {
                name,
                command_line,
                error,
            });
        }
    };
    let error_from_output =
        error_on_output && (!output.stdout.is_empty() || !output.stderr.is_empty());
    let exit_code = to_exitcode_u8(output.status.code().unwrap_or(1));
    Ok(CallResult {
        name,
        command_line,
        conc_exit_code: exit_code.max(u8::from(error_from_output)),
        error_from_output,
        output,
    })
}

/// represents the result of running an `Executable`
pub struct CallResult {
    pub name: String,
    pub command_line: String,
    /// conc's exit code for this command, including the error-on-output rule
    pub conc_exit_code: u8,
    pub error_from_output: bool,
    pub output: Output,
}

impl CallResult {
    pub fn succeeded(&self) -> bool {
        self.conc_exit_code == 0
    }
}

fn to_exitcode_u8(value: i32) -> u8 {
    if value == i32::MIN {
        return 255;
    }
    u8::try_from(value.abs()).unwrap_or(255)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shell_executable;

    #[test]
    fn nonzero_exit_preserves_output_and_exit_code() {
        let result = execute(shell_executable("printf out; exit 3"), false);
        assert!(matches!(
            result,
            Ok(call) if !call.succeeded() && call.conc_exit_code == 3 && call.output.stdout == b"out"
        ));
    }

    #[test]
    fn error_on_output_preserves_successful_process_status() {
        let result = execute(shell_executable("echo out"), true);
        assert!(matches!(
            result,
            Ok(call) if !call.succeeded() && call.error_from_output && call.output.status.success()
        ));
    }

    #[test]
    fn missing_executable_is_a_launch_error() {
        let dir = tempfile::tempdir().unwrap();
        let executable = Executable {
            name: "missing".to_owned(),
            command: std::process::Command::new(dir.path().join("missing")),
        };
        let result = execute(executable, false);
        assert!(matches!(result, Err(err) if err.name == "missing"));
    }

    #[test]
    fn test_safe_convert_to_u8() {
        assert_eq!(to_exitcode_u8(0), 0);
        assert_eq!(to_exitcode_u8(1), 1);
        assert_eq!(to_exitcode_u8(-1), 1);
        assert_eq!(to_exitcode_u8(255), 255);
        assert_eq!(to_exitcode_u8(-255), 255);
        assert_eq!(to_exitcode_u8(256), 255);
        assert_eq!(to_exitcode_u8(-256), 255);
        assert_eq!(to_exitcode_u8(i32::MAX), 255);
        assert_eq!(to_exitcode_u8(i32::MIN), 255);
    }
}
