# Releasing lexcite

A release is a tag `vX.Y.Z` on `main`. The workflow in `.github/workflows/release.yml` checks that the tag matches `version` in `Cargo.toml`, runs the
tests, builds a static binary for `x86_64-unknown-linux-musl` and `aarch64-unknown-linux-musl`, and publishes both tarballs with a `.sha256` file each on the
GitHub release. A published release never changes.

## Cut a release

1. Set `version` in `Cargo.toml`, move the notes of `CHANGELOG.md` under `## X.Y.Z - date`, and run `cargo test` and `make benchmark`.
2. If a field of the `normalize` or `cite` output is removed, renamed or changes meaning, raise `OUTPUT_SCHEMA_VERSION` in `src/lib.rs`.
3. Commit, then `git tag vX.Y.Z` and `git push origin main vX.Y.Z`.
4. When the workflow is green, read the digest of each tarball from its `.sha256` file on the release page.

## Use it in the platform

The platform images pin the version and the digest of the tarball for their architecture. In the same commit, change:

- the version and the two digests in `api/Dockerfile.prod` and `api/Dockerfile.dev`;
- `corpus.lexcite.version` in `api/config/domains/corpus.yaml`;
- `LexciteOutputDecoder::SCHEMA_VERSION` when the release raised `OUTPUT_SCHEMA_VERSION`;
- the fingerprint fixture, with `python3 scripts/export_fingerprint_fixture.py ../platform/api/tests/Fixtures/Lexcite/fingerprints.jsonl`.

The reader refuses a binary whose version or output schema is not the pinned one, so a mismatch fails loudly in the gates and never in production.
