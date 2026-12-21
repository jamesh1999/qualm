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
