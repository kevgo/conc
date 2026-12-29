mod failed;
mod json;
mod names;
mod output;
mod text;
mod verbose;

use super::Show;
use super::subshell::{CallResult, LaunchError};
use colored::Colorize;
use std::io;
use std::io::Write;

pub(super) trait Formatter {
    /// called when the command succeeds under conc's exit rules
    fn command_succeeded(&mut self, call: CallResult);

    /// called when the command ran but failed under conc's exit rules
    fn command_failed(&mut self, call: CallResult);

    /// called when the command could not be started
    fn command_launch_failed(&mut self, error: LaunchError) {
        print_error(&error);
    }

    /// called when all tasks have executed
    fn all_finished(self: Box<Self>) -> Result<(), String> {
        Ok(())
    }
}

pub(super) fn new(show: Show, stderr_to_stdout: bool) -> Box<dyn Formatter> {
    match show {
        Show::Failed => Box::new(failed::Failed { stderr_to_stdout }),
        Show::Json => Box::new(json::Json::new(stderr_to_stdout)),
        Show::Names => Box::new(names::Names { stderr_to_stdout }),
        Show::Output => Box::new(output::Output { stderr_to_stdout }),
        Show::Verbose => Box::new(verbose::Verbose { stderr_to_stdout }),
    }
}

pub(super) fn print_error(err: &LaunchError) {
    let _ = writeln!(io::stdout(), "{}", err.to_string().red());
}

pub(super) fn print_name(call: &CallResult) {
    let mut name = call.name.bold();
    if !call.succeeded() {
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
