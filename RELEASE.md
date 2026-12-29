# Making a release

- update dependencies
- in a branch:
  - update [CHANGELOG.md](CHANGELOG.md)
  - update all occurrences of `0.12.0`
  - run `cargo audit`
    - if needed: `cargo install cargo-audit --locked`
  - ship into `main`

- create a new tag:

  ```bash
  git sync --all && git checkout main && git tag v0.12.0 && git push --tags
  ```

- the CI server creates the release fully automatically

- publish to crates.io:

  ```sh
  cargo publish
  ```
