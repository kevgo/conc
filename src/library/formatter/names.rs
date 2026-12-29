use super::text::{call_or_print_error, print_name, print_output};
use super::{Formatter, TaskResult};
use std::io::{self, Write};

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
