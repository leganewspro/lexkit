# lexkit

Rule-based tools that read Congolese legal texts without a model: the same input always gives the same output, every
value points back to the characters it came from, and a wrong reading can be traced to the rule that produced it.

| Tool | Reads | Writes |
| --- | --- | --- |
| [lexcite](crates/lexcite/README.md) | Titles and statements | Annotation records, identity keys, citations and the relation each states |
| [lextree](crates/lextree/README.md) | Whole texts | A Working Text of paragraphs, lists and tables, with a report of every edit |

Both read and write JSON lines with a `schema_version`, so the Leganews platform runs them as short-lived processes and
pins their output, not their version. The shared [lexkit](crates/lexkit/src/lib.rs) crate holds what both use: text as
code points with a folded copy of the same length, JSON lines input and output, and French inflection. It holds no
domain record.

## Layout

```
Cargo.toml          the workspace: one version for every crate, shared dependencies, release profile
CHANGELOG.md        one changelog, a section per release
docs/release.md     how a release is cut and how the platform installs it
crates/lexkit/      shared library
crates/lexcite/     titles and citations: source, tests, schemas, dataset, gold records, benchmark
crates/lextree/     cleanup and structure: source, tests, the platform's fixtures, parity scripts
```

## Work on it

Requires Rust 1.99 or later.

```bash
make build                # every binary, in release mode
make test                 # the tests of every crate
make quality              # formatting and lints, as CI runs them
make lexcite.benchmark    # a tool's own task: make <tool>.<task>
```

A change to `crates/lexkit` can break both tools, so run `make test` for the workspace, not one crate. Each tool keeps
its own gate: `make lexcite.benchmark` for lexcite and `make lextree.parity` for the cleanup.

To add a tool, add `crates/<tool>` with `version.workspace = true`, a binary of the same name, a `README.md` and a
`Makefile`, then add it to the loop of `.github/workflows/release.yml` and to the root `Makefile`.
