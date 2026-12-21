# Qualm

An LLM powered linter for rules which cannot be specified by conventional means.

## Usage

Qualm provides two commands:

| Command                  | Description                                                                                                                                                                        |
| ------------------------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `qualm check [paths]...` | Checks the given files and directories against the rules, printing each violation found. Defaults to the current directory. Exits with status 1 if there are any, and 0 otherwise. |
| `qualm eval`             | Placeholder...                                                                                                                                                                     |

## Rules

Lint rules are Markdown files with a YAML front matter block:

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

For example, `rules/semantic-line-breaking.md`:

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
