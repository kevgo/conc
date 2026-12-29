Feature: JSON output handles error-on-output

  @this
  Scenario: STDOUT has content
    When I run
      """
      conc --show=json --error-on-output 'echo out'
      """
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
        }
      ]
      """
    And STDERR is empty
    And the exit code is 7

  Scenario: --error-on-output reports either stream and preserves command exit codes
    When I run
      """
      conc --show=json --error-on-output 'echo out' 'echo warning >&2' 'echo out; exit 7'
      """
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
