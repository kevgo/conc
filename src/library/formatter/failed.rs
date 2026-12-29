use super::{CallResult, Formatter, print_name, print_output};

pub(super) struct Failed {
    pub stderr_to_stdout: bool,
}

impl Formatter for Failed {
    fn command_succeeded(&mut self, _call: CallResult) {}

    fn command_failed(&mut self, call: CallResult) {
        print_name(&call);
        print_output(&call, self.stderr_to_stdout);
    }
}
