use crate::library::formatter::text::{print_name, print_output};

use super::{CallResult, Formatter};
use std::io::{self, Write};

pub(super) struct Names {
    pub stderr_to_stdout: bool,
}

impl Formatter for Names {
    fn command_succeeded(&mut self, call: CallResult) {
        let _ = writeln!(io::stdout(), "{}", call.name);
    }

    fn command_failed(&mut self, call: CallResult) {
        print_name(&call);
        print_output(&call, self.stderr_to_stdout);
    }
}
