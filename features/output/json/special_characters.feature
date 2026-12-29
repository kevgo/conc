Feature: JSON output preserves special characters

  Scenario: applications emit newlines
    When I run
      """
      conc --show=json 'printf one' 'echo two'
      """
    Then STDOUT is JSON in any order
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

  Scenario: application calls contain newlines
    Given the environment variable MESSAGE is 'one\ntwo'
    When I run
      """
      conc --show=json 'printf $MESSAGE'
      """
    Then STDOUT is JSON in any order
      """
      [
        {
          "name": "printf $MESSAGE",
          "command_line": "{shell} 'printf $MESSAGE'",
          "exit_code": 0,
          "error": null,
          "stdout": "one\ntwo",
          "stderr": ""
        }
      ]
      """
    And STDERR is empty
    And the exit code is 0

  Scenario: application calls contain other special characters
    Given the environment variable MESSAGE is '"one"\\two'
    When I run
      """
      conc --show=json 'printf $MESSAGE'
      """
    Then STDOUT is JSON in any order
      """
      [
        {
          "name": "printf $MESSAGE",
          "command_line": "{shell} 'printf $MESSAGE'",
          "exit_code": 0,
          "error": null,
          "stdout": "\"one\"\\two",
          "stderr": ""
        }
      ]
      """
    And STDERR is empty
    And the exit code is 0
