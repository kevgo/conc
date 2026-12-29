use super::text::{print_error, print_output};
use super::{Formatter, TaskResult};

pub(super) struct Failed {
    pub stderr_to_stdout: bool,
}

impl Formatter for Failed {
    fn task_finished(&mut self, result: TaskResult) {
        match result {
            Ok(call) if call.conc_exit_code != 0 => print_output(&call, self.stderr_to_stdout),
            Ok(_) => {}
            Err(err) => print_error(&err),
        }
    }
}
