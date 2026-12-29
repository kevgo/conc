# conc changelog

## 0.12.2

- "--show=failed" now also outputs the failed command line

## 0.12.1

- update dependencies

## 0.12.0

- JSON output

## 0.11.0

New API based on the `nonempty` crate

## 0.10.2

`--sequential` flag

## 0.10.1

Export `shell_command`

## 0.10.0

Always runs all processes in a Bash environment on all platforms,
including Windows. Only falls back to cmd.exe if no Bash is available.

## 0.9.1

New API function: `Sequence::from_vec`

## 0.9.0

The conc API now exposes only a single `Sequence` struct that guarantees that there is always at least one element.

## 0.8.0

Renamed `--show=all` to `--show=output`.

## 0.7.0

The new `--show=verbose` flag prints the full commands executed.

## 0.6.1

- `Runnable` emits a more readable `Debug` format

## 0.6.0

- new API methods: `Runnable.len()` and `Runnable.is_empty()`

## 0.5.0

- the API allows that some of the executed commands are a sequence of commands

## 0.4.1

- all relevant output including error messages go to STDOUT,
  STDERR is only for internal logging

## 0.4.0

- [--stderr-to-stdout](https://github.com/kevgo/conc#output-redirection) flag

## 0.3.2

Publishes the crate including all source code
and tests to allow the Rust team to include this in crater runs.

## 0.3.1

Rust API updates

## 0.3.0

Improved arguments for `--show`: `all`, `names`, `failed`

## 0.2.0

- `--show=min` flag to only show failed commands

## 0.1.0

- runs given apps concurrently
- runs apps inside a shell
- error-on-output flag
- `--show=failed` flag to only show the output of failed commands
- `--help` command
- `--version` command
