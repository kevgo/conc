Feature: JSON output never outputs ANSI colors

  Scenario: CLICOLOR_FORCE=1
    Given the environment variable CLICOLOR_FORCE is "1"
    When I run
      """
      conc --show=json 'echo one'
      """
    Then STDOUT is JSON:
      """
      [
        {
          "name": "echo one",
          "command_line": "{shell} 'echo one'",
          "exit_code": 0,
          "error": null,
          "stdout": "one\n",
          "stderr": ""
        }
      ]
      """
    And STDERR is empty
    And the exit code is 0
