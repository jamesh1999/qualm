# Changelog

This changelog follows the [Common Changelog](https://common-changelog.org/) style guide.
The project adheres to [Semantic Versioning](https://semver.org/).

## 0.5.0 - 2026-12-19
### Added
* Match the paths provided to the `check` command against the glob paths in any loaded rules.

## 0.4.0 - 2026-12-19
### Added
* Add a dependency on `clap`.
* Add a skeleton CLI with `version`, `check` and `eval` commands.

## 0.3.0 - 2026-12-19
### Added
* Add a dependency on `rig`.
* Add a `rig` client which reads the configuration from the environment
  and sends a one-shot prompt to the configured backend.

## 0.2.0 - 2026-12-17

### Added
* Add parsing of lint rules.
  These are Markdown files with YAML front matter to provide names / descriptions / example cases.
  They are loaded recursively within a directory.

## 0.1.0 - 2026-12-17

### Added
* Add the repo skeleton.
