mod failed;
mod json;
mod names;
mod output;
mod text;
mod verbose;

use super::Show;
use super::subshell::{CallResult, LaunchError};

pub(super) trait Formatter {
    /// called when the command succeeds under conc's exit rules
    fn command_succeeded(&mut self, call: CallResult);

    /// called when the command ran but failed under conc's exit rules
    fn command_failed(&mut self, call: CallResult);

    /// called when the command could not be started
    fn command_launch_failed(&mut self, error: LaunchError) {
        text::print_error(&error);
    }

    /// Emit any buffered results, even when no commands ran.
    fn all_finished(self: Box<Self>) -> Result<(), String> {
        Ok(())
    }
}

pub(super) fn new(show: Show, stderr_to_stdout: bool) -> Box<dyn Formatter> {
    match show {
        Show::Verbose => Box::new(verbose::Verbose { stderr_to_stdout }),
        Show::Output => Box::new(output::Output { stderr_to_stdout }),
        Show::Names => Box::new(names::Names { stderr_to_stdout }),
        Show::Failed => Box::new(failed::Failed { stderr_to_stdout }),
        Show::Json => Box::new(json::Json::new(stderr_to_stdout)),
    }
}
