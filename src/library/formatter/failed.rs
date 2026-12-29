use super::text::{call_or_print_error, print_output};
use super::{Formatter, TaskResult};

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
