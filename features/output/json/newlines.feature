Feature: JSON output preserves newlines

  Scenario: preserves newlines in output
    When I run
      """
      conc --show=json 'printf one' 'echo two'
      """
    Then STDOUT is JSON in any order:
      """
      [
        {
          "name": "echo two",
          "command_line": "{shell} 'echo two'",
          "exit_code": 0,
          "error": null,
          "stdout": "two\n",
          "stderr": ""
        },
        {
          "name": "printf one",
          "command_line": "{shell} 'printf one'",
          "exit_code": 0,
          "error": null,
          "stdout": "one",
          "stderr": ""
        }
      ]
      """
    And STDERR is empty
    And the exit code is 0

  Scenario: newlines in program arguments
    When I run
      """
      conc --show=json 'printf one' 'echo two'
      """
    Then STDOUT is JSON in any order:
      """
      [
        {
          "name": "echo two",
          "command_line": "{shell} 'echo two'",
          "exit_code": 0,
          "error": null,
          "stdout": "two\n",
          "stderr": ""
        },
        {
          "name": "printf one",
          "command_line": "{shell} 'printf one'",
          "exit_code": 0,
          "error": null,
          "stdout": "one",
          "stderr": ""
        }
      ]
      """
    And STDERR is empty
    And the exit code is 0
