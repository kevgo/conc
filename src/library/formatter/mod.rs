mod failed;
mod json;
mod names;
mod output;
mod text;
mod verbose;

use super::Show;
use super::subshell::{CallResult, RunError};

type TaskResult = Result<CallResult, RunError>;

pub(super) trait Formatter {
    /// Called once per command in completion order, including failed launches.
    fn task_finished(&mut self, result: TaskResult);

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
