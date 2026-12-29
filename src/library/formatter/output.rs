use super::text::{call_or_print_error, print_name, print_output};
use super::{Formatter, TaskResult};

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
