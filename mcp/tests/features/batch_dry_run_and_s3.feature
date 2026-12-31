# Purpose: Verify batch dry-run previews and local AWS S3 profile and validation errors.
Feature: Batch dry-run previews and S3 local checks
  As an AI agent using MCP file and S3 tools
  I want dry-run previews without modifying disk and strict local validation on S3 inputs
  So that unsafe writes and invalid parameters are caught cleanly

  Scenario: Batch copy, move, and delete dry-run report previews without touching disk
    Given a temporary directory
    And a file "alpha.txt" with content "alpha"
    And a file "beta.txt" with content "beta"
    When I dry-run batch copy "alpha.txt, missing.txt" into "dest"
    Then the result flag "dry_run" should be true
    And the result should contain "alpha.txt"
    And the file "dest/alpha.txt" should not exist
    When I dry-run batch move "alpha.txt, beta.txt" into "moved"
    Then the result flag "dry_run" should be true
    And the file "alpha.txt" should exist
    When I dry-run batch delete "alpha.txt, beta.txt"
    Then the result flag "dry_run" should be true
    And the file "alpha.txt" should exist
    And the file "beta.txt" should exist

  Scenario: S3 list_profiles reads AWS config while invalid transfer inputs fail locally
    Given a temporary directory
    And a file ".aws/credentials" with content "[work]\naws_access_key_id = test\n"
    And a file ".aws/config" with content "[profile work]\nregion = eu-central-1\n"
    When I list AWS profiles
    Then profile 1 should be "work" in region "eu-central-1"
    When I try S3 list_objects with profile "" and bucket "demo-bucket"
    Then the operation should fail
    When I try S3 download from profile "work" bucket "b" key "k" to "../outside.txt"
    Then the operation should fail
    When I try S3 upload local "no_such_local.txt" with profile "work" bucket "b" key "k"
    Then the operation should fail
