Feature: display command results as JSON

  Scenario: no commands
    When I run
      """
      conc --show=json
      """
    Then STDOUT is JSON
      """
      []
      """
    And STDERR is empty
    And the exit code is 0

  Scenario: sequential commands retain completion order after a failure
    When I run
      """
      conc --show=json --sequential 'exit 3' 'echo next'
      """
    Then STDOUT is JSON
      """
      [
        {
          "name": "exit 3",
          "command_line": "{shell} 'exit 3'",
          "exit_code": 3,
          "error": "Command exited with code 3.",
          "stdout": "",
          "stderr": ""
        },
        {
          "name": "echo next",
          "command_line": "{shell} 'echo next'",
          "exit_code": 0,
          "error": null,
          "stdout": "next\n",
          "stderr": ""
        }
      ]
      """
    And STDERR is empty
    And the exit code is 3

  Scenario: multiple commands
    When I run
      """
      conc --show=json 'echo one' 'echo two' 'echo three'
      """
    Then STDOUT is JSON in any order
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
