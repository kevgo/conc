Feature: display command results as JSON

  Scenario: sequential commands respect redirection and --error-on-output
    When I run
      """
      conc --show=json --sequential --stderr-to-stdout --error-on-output 'echo out; echo error >&2' 'exit 0'
      """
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
