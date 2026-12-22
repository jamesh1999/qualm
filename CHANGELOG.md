# Changelog

This changelog follows the [Common Changelog](https://common-changelog.org/) style guide.
The project adheres to [Semantic Versioning](https://semver.org/).

## 0.4.2 - 2026-12-22

### Added

- Add a `maxTokens` backend setting, which limits the number of output tokens of a completion.
- Add an `0x2` flag to the exit code which indicates an LLM call failed.

### Changed

- No longer abort the whole lint run when a single LLM call fails. The error is logged instead.
- Fall back to 8192 output tokens for Anthropic models,
  instead of rig's limit of 2048 which truncated responses.

## 0.4.1 - 2026-12-21

### Changed

- Base the `check` default path and rule glob matching on the repository root
  rather than the current directory.
- Read local rules from the `.qualm/rules` directory at the repository root.

## 0.4.0 - 2026-12-21

### Added

- Add a dependency on `ignore`.

### Changed

- Read and respect a `.qualmignore` file when collecting files.
- Respect `.gitignore` when collecting files within a Git repository,
  along with git's global excludes file and `.git/info/exclude`.

## 0.3.1 - 2026-12-21

### Changed

- Read the rules from `~/.config/qualm/rules` as well as the local `rules` directory.
- Read the prompts from `~/.config/qualm/prompts`.

## 0.3.0 - 2026-12-21

### Changed

- **Breaking:** Read the config from `~/.config/qualm/qualm.json` instead of the environment.
  This configures the backend and the maximum concurrency and it must be provided.
  The API keys can still be read from environment variables.

## 0.2.0 - 2026-12-21

### Added

- Add a dependency on `sha2`.
- Cache violations under `qualm` in the XDG cache directory.
  Each entry is named after the hash of the file and prompt which produced it.
  When a cache entry exists, no new LLM call is made.

### Changed

- Parallelise LLM calls for `check`.
  Concurrency can be configured using the `QUALM_MAX_CONCURRENCY` environment variable.

## 0.1.1 - 2026-12-21

### Added

- Add a `flake.nix` with the rust tools and `treefmt-nix` to format all Rust / Markdown files.

### Changed

- Reformat the project.

## 0.1.0 - 2026-12-20

### Changed

- Make the `check` command report only the lines which actually violate a rule
  and exit with status 1 when it finds any.
- Make the `check` command default to the current directory when no paths are
  given.

## 0.0.6 - 2026-12-19

### Added

- Add dependencies on `schemars` and `serde_json`.

### Changed

- Call the language model via the `rig` completions API rather than the agent API.
  This now sends the line-numbered file, the rule being applied, a system prompt
  and the completion request.
  The output is constrained to a list of violations.

## 0.0.5 - 2026-12-19

### Added

- Match the paths provided to the `check` command against the glob paths in any loaded rules.

## 0.0.4 - 2026-12-19

### Added

- Add a dependency on `clap`.
- Add a skeleton CLI with `version`, `check` and `eval` commands.

## 0.0.3 - 2026-12-19

### Added

- Add a dependency on `rig`.
- Add a `rig` client which reads the configuration from the environment
  and sends a one-shot prompt to the configured backend.

## 0.0.2 - 2026-12-17

### Added

- Add parsing of lint rules.
  These are Markdown files with YAML front matter to provide names / descriptions / example cases.
  They are loaded recursively within a directory.

## 0.0.1 - 2026-12-17

### Added

- Add the repo skeleton.
