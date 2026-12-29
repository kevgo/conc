use std::io;

pub struct LaunchError {
    /// display version of the command that failed to execute
    pub name: String,
    /// the full command line that failed to execute
    pub command_line: String,
    /// the error that occurred while executing the command
    pub error: io::Error,
}

impl std::fmt::Display for LaunchError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Cannot execute '{}': {}", self.name, self.error)
    }
}
