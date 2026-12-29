use crate::library::formatter::text::{print_name, print_output};

use super::{CallResult, Formatter};

pub(super) struct Output {
    pub stderr_to_stdout: bool,
}

impl Formatter for Output {
    fn command_succeeded(&mut self, call: CallResult) {
        print_name(&call);
        print_output(&call, self.stderr_to_stdout);
    }

    fn command_failed(&mut self, call: CallResult) {
        print_name(&call);
        print_output(&call, self.stderr_to_stdout);
    }
}
