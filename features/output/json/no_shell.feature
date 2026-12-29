Feature: display command results as JSON

  @unix
  Scenario: the shell cannot be started
    Given the environment variable PATH is ""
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
          "exit_code": 1,
          "error": "{error}",
          "stdout": "",
          "stderr": ""
        }
      ]
      """
    And STDERR is empty
    And the exit code is 1
