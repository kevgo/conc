use super::{CallResult, Formatter, TaskResult};
use colored::Colorize;
use std::io::{self, Write};

pub(super) struct Verbose {
    pub stderr_to_stdout: bool,
}

impl Formatter for Verbose {
    fn task_finished(&mut self, result: TaskResult) {
        if let Some(call) = call_or_print_error(result) {
            print_name(&call);
            let _ = writeln!(io::stdout(), "{}", call.command_line);
            print_output(&call, self.stderr_to_stdout);
        }
    }
}

pub(super) struct Output {
    pub stderr_to_stdout: bool,
}

impl Formatter for Output {
    fn task_finished(&mut self, result: TaskResult) {
        if let Some(call) = call_or_print_error(result) {
            print_name(&call);
            print_output(&call, self.stderr_to_stdout);
        }
    }
}

pub(super) struct Names {
    pub stderr_to_stdout: bool,
}

impl Formatter for Names {
    fn task_finished(&mut self, result: TaskResult) {
        let Some(call) = call_or_print_error(result) else {
            return;
        };
        if call.conc_exit_code == 0 {
            let _ = writeln!(io::stdout(), "{}", call.name);
        } else {
            print_name(&call);
            print_output(&call, self.stderr_to_stdout);
        }
    }
}

pub(super) struct Failed {
    pub stderr_to_stdout: bool,
}

impl Formatter for Failed {
    fn task_finished(&mut self, result: TaskResult) {
        let Some(call) = call_or_print_error(result) else {
            return;
        };
        if call.conc_exit_code != 0 {
            print_output(&call, self.stderr_to_stdout);
        }
    }
}

/// All text modes report a command that could not be started the same way.
fn call_or_print_error(result: TaskResult) -> Option<CallResult> {
    match result {
        Ok(call) => Some(call),
        Err(err) => {
            let _ = writeln!(io::stdout(), "{}", err.to_string().red());
            None
        }
    }
}

fn print_name(call: &CallResult) {
    let mut name = call.name.bold();
    if call.conc_exit_code != 0 {
        name = name.red();
    }
    let _ = writeln!(io::stdout(), "{name}");
}

fn print_output(call: &CallResult, stderr_to_stdout: bool) {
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
