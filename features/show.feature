Feature: run multiple commands concurrently

  Scenario: --show=verbose
    When I run
      """
      conc --show=verbose 'echo one'
      """
    Then STDOUT contains:
      """
      echo one
      {shell} 'echo one'
      one
      """
    And the exit code is 0

  Scenario: --show=output
    When I run
      """
      conc --show=output 'echo one' 'echo two' 'echo three'
      """
    Then STDOUT contains:
      """
      echo one
      one
      """
    And STDOUT contains:
      """
      echo two
      two
      """
    And STDOUT contains:
      """
      echo three
      three
      """
    And the exit code is 0

  Scenario: --show=names
    When I run
      """
      conc --show=names 'echo one' 'echo two' 'echo three'
      """
    Then STDOUT contains:
      """
      echo one
      """
    And STDOUT contains:
      """
      echo two
      """
    And STDOUT contains:
      """
      echo three
      """
    And the exit code is 0

  Scenario: --show=names --error-on-output
    When I run
      """
      conc --show=names --error-on-output 'echo one' 'echo two' 'echo three'
      """
    Then STDOUT contains:
      """
      echo one
      one
      """
    And STDOUT contains:
      """
      echo two
      two
      """
    And STDOUT contains:
      """
      echo three
      three
      """
    And the exit code is 1

  Scenario: --show=failed
    When I run
      """
      conc --show=failed 'echo one' 'echo two' 'echo three'
      """
    Then the output is empty
    And the exit code is 0

  Scenario: --show=failed with a mix of successful and failed commands
    When I run
      """
      conc --show=failed --stderr-to-stdout 'echo hidden' 'printf out; printf err >&2; exit 2'
      """
    Then STDOUT contains:
      """
      printf out; printf err >&2; exit 2
      out
      err
      """
    And STDERR is empty
    And the exit code is 2

  Scenario: --show=failed names a command that fails silently
    When I run
      """
      conc --show=failed 'exit 1'
      """
    Then STDOUT contains:
      """
      exit 1
      """
    And STDERR is empty
    And the exit code is 1
