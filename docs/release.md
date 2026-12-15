# Releasing lexkit

`.github/workflows/ci.yml` checks every push to `main` and every pull request: `cargo fmt --all --check`, clippy with warnings as errors, and the
tests of every crate. A change to the shared `lexkit` crate can break both tools, so every crate is tested whatever the change touches.

Every crate has the version in `[workspace.package]` of the root `Cargo.toml`, and one release publishes every tool. A release is a tag `vX.Y.Z` on
`main`. The workflow in `.github/workflows/release.yml` checks that the tag matches that version, runs the tests, builds a static binary of each tool
for `x86_64-unknown-linux-musl` and `aarch64-unknown-linux-musl`, and publishes `lexcite-vX.Y.Z-<target>.tar.gz` and
`lextree-vX.Y.Z-<target>.tar.gz`, each with a `.sha256` file, on one GitHub release. That release becomes the latest one. A published release never
changes.

## Cut a release

1. Set `version` in `[workspace.package]`, move the notes of `CHANGELOG.md` under `## X.Y.Z - date`, and run `make test`,
   `make lexcite.benchmark` (with `LEXCITE_CORPUS` set) and, when the cleanup changed, the parity check against the platform.
2. Raise a tool's output schema when a field of its output is removed, renamed or changes meaning: `OUTPUT_SCHEMA_VERSION` in
   `crates/lexcite/src/lib.rs` for `normalize`, `cite` and `identify`, and in `crates/lextree/src/lib.rs` for `clean`. lextree's `toc` output and
   the outline `apply` reads have their own version, `SCHEMA_VERSION` in `crates/lextree/src/toc.rs`, and so does the unit tree `apply` writes,
   `SCHEMA_VERSION` in `crates/lextree/src/structure.rs`. A change of the cleanup rules also raises `RULES_VERSION` in
   `crates/lextree/src/clean/mod.rs`.
3. Commit, then `git tag vX.Y.Z` and `git push origin main vX.Y.Z`.
4. When the workflow is green, read the digest of each tarball from its `.sha256` file on the release page.

A release that changes only one tool still gives the other a new version number with the same output. The platform checks a tool's output schema,
not its version, so it builds with that release unchanged.

## Use it from another program

Pin a tool's output contract, not its version: run the binary once at build time and check that `schema_version` (and,
for `lextree clean`, `rules_version`) is the one your code reads. A release that only adds a field to the output
changes nothing for you. A release that raises a schema or rules version needs your reader updated in the same
window. Each tarball is named `<tool>-<tag>-<target>.tar.gz`, so pick the asset of the tool you need by name.
