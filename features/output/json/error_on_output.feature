Feature: JSON output handles error-on-output

  Scenario: no output
    Given I'm in an empty folder
    When I run
      """
      conc --show=json --error-on-output 'mkdir test'
      """
    Then STDOUT is JSON
      """
      [
        {
          "name": "mkdir test",
          "command_line": "{shell} 'mkdir test'",
          "error": null,
          "exit_code": 0,
          "stdout": "",
          "stderr": ""
        }
      ]
      """
    And STDERR is empty
    And the exit code is 0

  Scenario: STDOUT has content
    When I run
      """
      conc --show=json --error-on-output 'echo out'
      """
    Then STDOUT is JSON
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
    And the exit code is 1

  Scenario: STDERR has content
    When I run
      """
      conc --show=json --error-on-output 'echo out >&2'
      """
    Then STDOUT is JSON
      """
      [
        {
          "name": "echo out >&2",
          "command_line": "{shell} 'echo out >&2'",
          "exit_code": 0,
          "error": "Command produced output with --error-on-output enabled.",
          "stdout": "",
          "stderr": "out\n"
        }
      ]
      """
    And STDERR is empty
    And the exit code is 1
