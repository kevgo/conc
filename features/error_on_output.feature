Feature: error on output

  Scenario: enabled, no output
    Given I'm in an empty folder
    When I run
      """
      conc --error-on-output 'mkdir test'
      """
    Then STDOUT contains:
      """
      mkdir test
      """
    And the exit code is 0

  Scenario: enabled, with STDOUT
    When I run
      """
      conc --error-on-output 'echo one'
      """
    Then STDOUT contains:
      """
      echo one
      one
      """
    And the exit code is 1

  Scenario: enabled, with STDERR
    When I run
      """
      conc --error-on-output 'echo one >&2'
      """
    Then STDOUT contains:
      """
      echo one >&2
      """
    And STDERR contains:
      """
      one
      """
    And the exit code is 1

  Scenario: disabled, no output
    Given I'm in an empty folder
    When I run
      """
      conc 'mkdir test'
      """
    Then STDOUT contains:
      """
      mkdir test
      """
    And the exit code is 0

  Scenario: disabled, with STDOUT
    When I run
      """
      conc 'echo one'
      """
    Then STDOUT contains:
      """
      echo one
      one
      """
    And the exit code is 0

  Scenario: disabled, with STDERR
    When I run
      """
      conc 'echo one >&2'
      """
    Then STDOUT contains:
      """
      echo one >&2
      """
    And STDERR contains:
      """
      one
      """
    And the exit code is 0
