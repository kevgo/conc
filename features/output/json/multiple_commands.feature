Feature: display command results as JSON

  Scenario: no commands
    When I run
      """
      conc --show=json
      """
    Then STDOUT is JSON:
      """
      []
      """
    And STDERR is empty
    And the exit code is 0

  Scenario: multiple commands
    When I run
      """
      conc --show=json 'echo one' 'echo two' 'echo three'
      """
    Then STDOUT is JSON in any order:
      """
      [
        {
          "name": "echo one",
          "command_line": "{shell} 'echo one'",
          "exit_code": 0,
          "error": null,
          "stdout": "one\n",
          "stderr": ""
        },
        {
          "name": "echo two",
          "command_line": "{shell} 'echo two'",
          "exit_code": 0,
          "error": null,
          "stdout": "two\n",
          "stderr": ""
        },
        {
          "name": "echo three",
          "command_line": "{shell} 'echo three'",
          "exit_code": 0,
          "error": null,
          "stdout": "three\n",
          "stderr": ""
        }
      ]
      """
    And STDERR is empty
    And the exit code is 0
