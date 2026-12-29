use super::{CallResult, TaskResult};
use colored::Colorize;
use std::io::{self, Write};

/// All text modes report a command that could not be started the same way.
pub(super) fn call_or_print_error(result: TaskResult) -> Option<CallResult> {
    match result {
        Ok(call) => Some(call),
        Err(err) => {
            let _ = writeln!(io::stdout(), "{}", err.to_string().red());
            None
        }
    }
}

pub(super) fn print_name(call: &CallResult) {
    let mut name = call.name.bold();
    if call.conc_exit_code != 0 {
        name = name.red();
    }
    let _ = writeln!(io::stdout(), "{name}");
}

pub(super) fn print_output(call: &CallResult, stderr_to_stdout: bool) {
    write_stream(&mut io::stdout(), &call.output.stdout);
    if stderr_to_stdout {
        write_stream(&mut io::stdout(), &call.output.stderr);
    } else {
        write_stream(&mut io::stderr(), &call.output.stderr);
    }
}

fn write_stream(writer: &mut dyn Write, output: &[u8]) {
    if !output.is_empty() {
        let _ = writer.write_all(output);
        if !output.ends_with(b"\n") {
            let _ = writer.write_all(b"\n");
        }
    }
}
