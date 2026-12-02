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
   `make lexcite.benchmark` and, when the cleanup changed, `crates/lextree/scripts/parity.sh`.
2. Raise a tool's output schema when a field of its output is removed, renamed or changes meaning: `OUTPUT_SCHEMA_VERSION` in
   `crates/lexcite/src/lib.rs` for `normalize`, `cite` and `identify`, and in `crates/lextree/src/lib.rs` for `clean`. lextree's `toc` output and
   the outline `apply` reads have their own version, `SCHEMA_VERSION` in `crates/lextree/src/toc.rs`, and so does the unit tree `apply` writes,
   `SCHEMA_VERSION` in `crates/lextree/src/structure.rs`. A change of the cleanup rules also raises `RULES_VERSION` in
   `crates/lextree/src/clean/mod.rs`.
3. Commit, then `git tag vX.Y.Z` and `git push origin main vX.Y.Z`.
4. When the workflow is green, read the digest of each tarball from its `.sha256` file on the release page.

A release that changes only one tool still gives the other a new version number with the same output. The platform checks a tool's output schema,
not its version, so it builds with that release unchanged.

## Use it in the platform

The platform images download the latest release when they are built, so a release that keeps the output compatible needs no change in the platform. The
platform pins the contract, not the version: the image build runs `lexcite normalize` and fails when `schema_version` is not the one the platform reads
(`LEXCITE_SCHEMA_VERSION` in `api/Dockerfile.prod` and `api/Dockerfile.dev`, and `LexciteOutputDecoder::SCHEMA_VERSION`). The installer picks the
asset `lexcite-<tag>-<target>.tar.gz` by name, so the lextree tarballs in the same release do not disturb it.

When a release raises lexcite's `OUTPUT_SCHEMA_VERSION`, the platform images stop building until the platform reads the new schema. In one commit, change:

- `LexciteOutputDecoder::SCHEMA_VERSION` and the two `LEXCITE_SCHEMA_VERSION` arguments, which a test keeps equal;
- the PHP objects that mirror the output (generated from, or checked against, `crates/lexcite/schema/output/*.json`).

A release that adds a field to the output changes nothing in the platform.

lextree works the same way. The image build runs `lextree clean` and fails when `schema_version` or `rules_version` is not the one the platform
reads (`LEXTREE_SCHEMA_VERSION` and `LEXTREE_RULES_VERSION`, `LextreeOutputDecoder::SCHEMA_VERSION` and `CleanupRule::CATALOGUE_VERSION`). A
release that raises `RULES_VERSION` therefore needs the platform change in the same window: the new rule codes in `CleanupRule` and their labels,
and both version arguments. Release lexkit first, then merge the platform change, since the platform build reads the latest release.
