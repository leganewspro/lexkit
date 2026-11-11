# Releasing lexcite

`.github/workflows/ci.yml` checks every push to `main` and every pull request: `cargo fmt --check`, clippy with warnings as errors, and the tests.

A release is a tag `vX.Y.Z` on `main`. The workflow in `.github/workflows/release.yml` checks that the tag matches `version` in `Cargo.toml`, runs the
tests, builds a static binary for `x86_64-unknown-linux-musl` and `aarch64-unknown-linux-musl`, and publishes both tarballs with a `.sha256` file each on the
GitHub release, which becomes the latest release. A published release never changes.

## Cut a release

1. Set `version` in `Cargo.toml`, move the notes of `CHANGELOG.md` under `## X.Y.Z - date`, and run `cargo test` and `make benchmark`.
2. If a field of the `normalize` or `cite` output is removed, renamed or changes meaning, raise `OUTPUT_SCHEMA_VERSION` in `src/lib.rs`.
3. Commit, then `git tag vX.Y.Z` and `git push origin main vX.Y.Z`.
4. When the workflow is green, read the digest of each tarball from its `.sha256` file on the release page.

## Use it in the platform

The platform images download the latest release when they are built, so a release that keeps the output compatible needs no change in the platform. The
platform pins the contract, not the version: the image build runs `lexcite normalize` and fails when `schema_version` is not the one the platform reads
(`LEXCITE_SCHEMA_VERSION` in `api/Dockerfile.prod` and `api/Dockerfile.dev`, and `LexciteOutputDecoder::SCHEMA_VERSION`).

When a release raises `OUTPUT_SCHEMA_VERSION`, the platform images stop building until the platform reads the new schema. In one commit, change:

- `LexciteOutputDecoder::SCHEMA_VERSION` and the two `LEXCITE_SCHEMA_VERSION` arguments, which a test keeps equal;
- the fingerprint fixture, with `python3 scripts/export_fingerprint_fixture.py ../platform/api/tests/Fixtures/Lexcite/fingerprints.jsonl`.

A release that adds a field to the output changes nothing in the platform.
