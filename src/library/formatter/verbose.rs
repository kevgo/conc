use super::text::{call_or_print_error, print_name, print_output};
use super::{Formatter, TaskResult};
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
