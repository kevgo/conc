# conc

_Conc_ runs multiple CLI commands concurrently,
returns the first non-zero exit code it encounters, and filters command output.

It is intended for development scripts and CI pipelines.

[![linux](https://github.com/kevgo/conc/actions/workflows/ci_linux.yml/badge.svg)](https://github.com/kevgo/conc/actions/workflows/ci_linux.yml)
[![windows](https://github.com/kevgo/conc/actions/workflows/ci_windows.yml/badge.svg)](https://github.com/kevgo/conc/actions/workflows/ci_windows.yml)

## usage

Pass the commands to execute as strings.

```text
conc "echo one" "echo two" "echo three"
```

This executes the following commands concurrently:

- `echo one`
- `echo two`
- `echo three`

For readability, you can put each command on its own line:

```text
conc "echo one" \
     "echo two" \
     "echo three"
```

Conc is intended for cross-platform use cases.
All commands are executed inside a Unix shell,
so you can use Unix shell features:

```text
conc "echo one && echo two | grep on > file"
```

Conc uses `sh` on Linux/macOS and `bash.exe` on Windows,
falling back to `cmd.exe`.

## output verbosity

When running linters, tests, or compilers,
you often only care whether everything passed and want detailed output only
for problems.
Use `--show` to choose how _conc_ displays command results.

- `--show=verbose` prints the name, command line,
  and output of every command after it finishes
- `--show=output` (default) prints the name and output of every command
  after it finishes
- `--show=names` prints the name of every command after it finishes,
  and only the output of failed commands
- `--show=failed` prints only the name and output of failed commands
- `--show=json` prints all command results as a JSON array on STDOUT

Flags for _conc_ must appear before the first command to execute:

```bash
conc --show=failed "echo one" "echo two"
```

## JSON output

`conc --show=json "echo one"` produces the following output on Unix,
formatted here for readability.

```json
[
  {
    "name": "echo one",
    "command_line": "sh -c 'echo one'",
    "exit_code": 0,
    "error": null,
    "stdout": "one\n",
    "stderr": ""
  }
]
```

Results appear in completion order.
Invalid UTF-8 in the output is replaced with `�`.
Success happens if `error` is `null`.
`exit_code` reports the command's exit code, or 1 if no exit code was available.

## output redirection

Use `--stderr-to-stdout` to redirect STDERR to STDOUT.

```bash
conc --stderr-to-stdout` 'echo hello >&2'
```

Without the flag, this command writes "hello" to STDERR.
With the flag enabled, it prints "hello" to STDOUT instead.

## colors

_Conc_ emits ANSI colors when STDOUT and STDERR are connected to a TTY.
You can override this behavior using environment variables:

- `CLICOLOR_FORCE=1` always enables color output,
  even when not connected to a TTY
- `NO_COLOR=1` disables colors

## error on output

Some tools report findings via STDOUT or STDERR
but still exit with a success code.
The `--error-on-output` flag treats any output as failure.

```text
conc --error-on-output "echo foo"
```

This exits with status code 1 because the command produced output.

If you want this behavior only for specific commands,
wrap them in a nested _conc_ call.
For example, to enable error on output only for `command 2`:

```text
conc "command 1" \
     "conc --error-on-output 'command 2'" \
     "command 3"
```

## sequential execution

Use `--sequential` to run the commands one after the other, in the order given,
instead of concurrently.
This is useful when the commands interfere with each other or
when you want their output in a predictable order.

```bash
conc --sequential "echo one" "echo two" "echo three"
```

All commands run, even if an earlier one fails.
_Conc_ still filters their output and returns the highest exit code.

## API

To select JSON output in Rust, set `show: conc::Show::Json` in `conc::RunArgs`.

For details on how to use `conc` programmatically from Rust see the
[documentation](https://docs.rs/concurrent_shell_commands/latest/conc/).

## alternatives

- [gnu parallel](https://www.gnu.org/software/parallel):
  also runs commands concurrently, but does not reliably propagate a single,
  meaningful exit code suitable for scripts
