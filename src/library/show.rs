/// the different ways the command output can be displayed
#[derive(Copy, Debug, Eq, PartialEq, Clone)]
pub enum Show {
    /// Display the names of the executed commands, the full command lines, and their output.
    Verbose,

    /// Display the names of the executed commands and their output.
    Output,

    /// Display the names of the executed commands and only the output of failed commands.
    Names,

    /// Display only the output of failed commands.
    Failed,

    /// Display all results as a JSON array after the last command finishes.
    Json,
}
