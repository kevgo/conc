use super::text::{print_error, print_name, print_output};
use super::{Formatter, TaskResult};

pub(super) struct Output {
    pub stderr_to_stdout: bool,
}

impl Formatter for Output {
    fn task_finished(&mut self, result: TaskResult) {
        match result {
            Ok(call) => {
                print_name(&call);
                print_output(&call, self.stderr_to_stdout);
            }
            Err(err) => print_error(&err),
        }
    }
}
