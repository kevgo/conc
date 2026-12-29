use super::text::{print_name, print_output};
use super::{Formatter, TaskResult};
use colored::Colorize;
use std::io::{self, Write};

pub(super) struct Verbose {
    pub stderr_to_stdout: bool,
}

impl Formatter for Verbose {
    fn task_finished(&mut self, result: TaskResult) {
        match result {
            Ok(call) => {
                print_name(&call);
                let _ = writeln!(io::stdout(), "{}", call.command_line);
                print_output(&call, self.stderr_to_stdout);
            }
            Err(err) => {
                let _ = writeln!(io::stdout(), "{}", err.to_string().red());
            }
        }
    }
}
