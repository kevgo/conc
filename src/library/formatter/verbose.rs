use super::text::{print_name, print_output};
use super::{CallResult, Formatter};
use std::io::{self, Write};

pub(super) struct Verbose {
    pub stderr_to_stdout: bool,
}

impl Verbose {
    fn print_call(&self, call: &CallResult) {
        print_name(call);
        let _ = writeln!(io::stdout(), "{}", call.command_line);
        print_output(call, self.stderr_to_stdout);
    }
}

impl Formatter for Verbose {
    fn command_succeeded(&mut self, call: CallResult) {
        self.print_call(&call);
    }

    fn command_failed(&mut self, call: CallResult) {
        self.print_call(&call);
    }
}
