use super::text::{print_name, print_output};
use super::{Formatter, TaskResult};
use colored::Colorize;
use std::io::{self, Write};

pub(super) struct Names {
    pub stderr_to_stdout: bool,
}

impl Formatter for Names {
    fn task_finished(&mut self, result: TaskResult) {
        match result {
            Ok(call) if call.conc_exit_code == 0 => {
                let _ = writeln!(io::stdout(), "{}", call.name);
            }
            Ok(call) => {
                print_name(&call);
                print_output(&call, self.stderr_to_stdout);
            }
            Err(err) => {
                let _ = writeln!(io::stdout(), "{}", err.to_string().red());
            }
        }
    }
}
