use super::run_error::RunError;
use crate::Executable;
use nonempty::NonEmpty;
use std::process::Output;
use std::sync::mpsc::Sender;

/// Runs the given sequence of executables and communicates the results through the given MPSC sender.
pub fn run(
    runnable: NonEmpty<Executable>,
    sender: &Sender<Result<CallResult, RunError>>,
    error_on_output: bool,
) {
    for executable in runnable {
        let result = execute(executable, error_on_output);
        let failed = !matches!(&result, Ok(call) if call.conc_exit_code == 0);
        let _ = sender.send(result);
        if failed {
            break;
        }
    }
}

/// Runs the given executable
fn execute(executable: Executable, error_on_output: bool) -> Result<CallResult, RunError> {
    let command_line = executable.command_line();
    let Executable { mut command, name } = executable;
    match command.output() {
        Ok(output) => {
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
        Err(error) => Err(RunError {
            name,
            command_line,
            error,
        }),
    }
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

fn to_exitcode_u8(value: i32) -> u8 {
    if value == i32::MIN {
        return 255;
    }
    u8::try_from(value.abs()).unwrap_or(255)
}

#[cfg(test)]
mod tests {
    use super::*;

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
