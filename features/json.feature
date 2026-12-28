Feature: display command results as JSON

  Background:
    Given the environment variable CLICOLOR_FORCE is "1"

  Scenario: no commands
    When I run "conc --show=json"
    Then STDOUT is JSON:
      """
      []
      """
    And STDERR is empty
    And the exit code is 0

  Scenario: concurrent commands preserve both streams and escape special characters
    Given the environment variable MESSAGE is '"one"\n\\two'
    When I run "conc --show=json 'printf $MESSAGE' 'echo out; echo error >&2; exit 7'"
    Then STDOUT is JSON in any order:
      """
      [
        {
          "name": "printf $MESSAGE",
          "command_line": "{shell} 'printf $MESSAGE'",
          "exit_code": 0,
          "error": null,
          "stdout": "\"one\"\n\\two",
          "stderr": ""
        },
        {
          "name": "echo out; echo error >&2; exit 7",
          "command_line": "{shell} 'echo out; echo error >&2; exit 7'",
          "exit_code": 7,
          "error": "Command exited with code 7.",
          "stdout": "out\n",
          "stderr": "error\n"
        }
      ]
      """
    And STDERR is empty
    And the exit code is 7

  Scenario: --error-on-output reports either stream and preserves command exit codes
    When I run "conc --show=json --error-on-output 'echo out' 'echo warning >&2' 'echo out; exit 7'"
    Then STDOUT is JSON in any order:
      """
      [
        {
          "name": "echo out",
          "command_line": "{shell} 'echo out'",
          "exit_code": 0,
          "error": "Command produced output with --error-on-output enabled.",
          "stdout": "out\n",
          "stderr": ""
        },
        {
          "name": "echo warning >&2",
          "command_line": "{shell} 'echo warning >&2'",
          "exit_code": 0,
          "error": "Command produced output with --error-on-output enabled.",
          "stdout": "",
          "stderr": "warning\n"
        },
        {
          "name": "echo out; exit 7",
          "command_line": "{shell} 'echo out; exit 7'",
          "exit_code": 7,
          "error": "Command produced output with --error-on-output enabled.",
          "stdout": "out\n",
          "stderr": ""
        }
      ]
      """
    And STDERR is empty
    And the exit code is 7

  Scenario: sequential commands respect redirection and --error-on-output
    When I run "conc --show=json --sequential --stderr-to-stdout --error-on-output 'echo out; echo error >&2' 'exit 0'"
    Then STDOUT is JSON:
      """
      [
        {
          "name": "echo out; echo error >&2",
          "command_line": "{shell} 'echo out; echo error >&2'",
          "exit_code": 0,
          "error": "Command produced output with --error-on-output enabled.",
          "stdout": "out\nerror\n",
          "stderr": ""
        },
        {
          "name": "exit 0",
          "command_line": "{shell} 'exit 0'",
          "exit_code": 0,
          "error": null,
          "stdout": "",
          "stderr": ""
        }
      ]
      """
    And STDERR is empty
    And the exit code is 1

  @unix
  Scenario: the shell cannot be started
    Given the environment variable PATH is ""
    When I run "conc --show=json 'echo one'"
    Then STDOUT is JSON:
      """
      [
        {
          "name": "echo one",
          "command_line": "{shell} 'echo one'",
          "exit_code": 1,
          "error": "{error}",
          "stdout": "",
          "stderr": ""
        }
      ]
      """
    And STDERR is empty
    And the exit code is 1
