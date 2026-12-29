Feature: display command results as JSON

  Scenario: output to STDOUT
    When I run
      """
      conc --show=json 'echo one' 'echo two'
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
        }
      ]
      """
    And STDERR is empty
    And the exit code is 0

  Scenario: output to STDERR
    When I run
      """
      conc --show=json 'echo one >&2' 'echo two >&2'
      """
    Then STDOUT is JSON in any order
      """
      [
        {
          "name": "echo one >&2",
          "command_line": "{shell} 'echo one >&2'",
          "exit_code": 0,
          "error": null,
          "stdout": "",
          "stderr": "one\n"
        },
        {
          "name": "echo two >&2",
          "command_line": "{shell} 'echo two >&2'",
          "exit_code": 0,
          "error": null,
          "stdout": "",
          "stderr": "two\n"
        }
      ]
      """
    And STDERR is empty
    And the exit code is 0

  Scenario: output to both
    When I run
      """
      conc --show=json 'echo output; echo error >&2'
      """
    Then STDOUT is JSON
      """
      [
        {
          "name": "echo output; echo error >&2",
          "command_line": "{shell} 'echo output; echo error >&2'",
          "exit_code": 0,
          "error": null,
          "stdout": "output\n",
          "stderr": "error\n"
        }
      ]
      """
    And STDERR is empty
    And the exit code is 0

  Scenario: redirect STDERR to STDOUT for a failing command
    When I run
      """
      conc --show=json --stderr-to-stdout 'printf out; printf err >&2; exit 2'
      """
    Then STDOUT is JSON
      """
      [
        {
          "name": "printf out; printf err >&2; exit 2",
          "command_line": "{shell} 'printf out; printf err >&2; exit 2'",
          "exit_code": 2,
          "error": "Command exited with code 2.",
          "stdout": "outerr",
          "stderr": ""
        }
      ]
      """
    And STDERR is empty
    And the exit code is 2
