# Qualm

An LLM powered linter for rules which cannot be specified by conventional means.

## Usage

Qualm provides two commands:

| Command                  | Description                                                                                                                                                                             |
| ------------------------ | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `qualm check [paths]...` | Checks the given files and directories against the rules, printing each violation found. Defaults to the repository root. Exits with non-zero status if there are any, and 0 otherwise. |
| `qualm eval`             | Placeholder...                                                                                                                                                                          |

## Configuration

Qualm reads its settings from a JSON file in the `qualm` folder of the XDG configuration directory,
which defaults to `~/.config/qualm/qualm.json`:

```json
{
    "maxConcurrency": 4,
    "backend": {
        "type": "anthropic",
        "model": "claude-haiku-5-5",
        "apiKey": "sk-ant-..."
    }
}
```

| Field               | Type   | Required | Description                                                |
| ------------------- | ------ | -------- | ---------------------------------------------------------- |
| `maxConcurrency`    | number | no       | The number of completions to run in parallel. (Default: 4) |
| `backend.type`      | string | yes      | The provider: `anthropic`, `gemini` or `openai`.           |
| `backend.model`     | string | yes      | The model to query for completions.                        |
| `backend.apiKey`    | string | no       | The provider API key.                                      |
| `backend.baseUrl`   | string | no       | The provider endpoint.                                     |
| `backend.maxTokens` | number | no       | The maximum number of output tokens of a completion.       |

The `openai` type covers an OpenAI server or an OpenAI-compatible one such as Ollama or vLLM,
which `baseUrl` points at.
The other types accept `baseUrl` too, for custom deployments.

When `backend.apiKey` is unset it is inferred from the environment following the backend type:

- `anthropic` - `ANTHROPIC_API_KEY`
- `gemini` - `GEMINI_API_KEY`
- `openai` - `OPENAI_API_KEY`
  This keeps keys out of the settings file.

### Ignoring files

Qualm collects the files to check in much the same way Git does:

- `.gitignore` files are respected within a Git repository,
  along with git's global excludes file and `.git/info/exclude`.
- A `.qualmignore` file uses the same syntax as `.gitignore` and takes
  precedence over all other ignore files.
  It is respected whether or not a repository is present.
- Hidden files and directories are never collected.
- Symlinks are resolved to the object they point to,
  and symlinked directories are not descended into, as with git.

### Rules

Lint rules are read from `~/.config/qualm/rules` or from `.qualm/rules` at the repository root.
They are Markdown files with a YAML front matter block:

| Field         | Type          | Required | Description                                                                   |
| ------------- | ------------- | -------- | ----------------------------------------------------------------------------- |
| `id`          | string        | no       | Stable rule identifier. Defaults to the filename without the `.md` extension. |
| `name`        | string        | yes      | A human readable name.                                                        |
| `description` | string        | no       | Short rule summary.                                                           |
| `paths`       | list of globs | yes      | Globs describing which files the rule applies to.                             |
| `enabled`     | bool          | no       | Whether the rule is enabled. Defaults to `true`.                              |
| `examples`    | list          | no       | Positive and negative examples of the rule's application.                     |

Each entry in `examples` is a record with a `name`, a `violation` flag telling
whether the snippet shows the rule being violated, and the `input` code snippet
itself.

The Markdown body of the file, everything after the front matter block, becomes
the rule's prompt and is passed to the LLM.

For example, `.qualm/rules/semantic-line-breaking.md`:

```markdown
---
id: semantic-line-breaking
name: Semantic line breaking
description: Write one sentence per line in Markdown prose.
paths:
    - "**/*.md"
enabled: true
examples:
    - name: one sentence per line
      violation: false
      input: |
          Qualm lints rules written in natural language.
          Every sentence owns its line.
    - name: mid-sentence wrapping
      violation: true
      input: |
          Qualm lints rules written in
          natural language.
    - name: long sentence broken at a clause boundary
      violation: false
      input: |
          Qualm checks each rule against every file its paths match,
          so a single careless rule can misreport violations everywhere.
---

Write one sentence per line.
Do not break a line in the middle of a sentence.
Keep each sentence on a single line, however long it becomes.
If a sentence exceeds the line length limit, you may break it,
but only at a sensible place such as a boundary between clauses.
This keeps changes confined to the sentences they alter, making reviews and merges easier.
```

## Development

### Building

Build the project with:

```sh
cargo build
```

Logging is controlled with the `RUST_LOG` environment variable and defaults to
the `warn` level.

### Linting

`rustfmt` and `prettier` (for Markdown files) are configured to run with:

```sh
nix fmt
```

### Testing

Run the test suite with:

```sh
cargo test
```

### Coverage

Test coverage is measured with [cargo-llvm-cov](https://github.com/tisonku/cargo-llvm-cov):

```sh
rustup component add llvm-tools-preview
cargo install cargo-llvm-cov
cargo llvm-cov --summary-only
```

[![Common Changelog](https://common-changelog.org/badge.svg)](https://common-changelog.org)
