# Tasks of the workspace. Each tool keeps its own tasks in crates/<tool>/Makefile; call them as `make <tool>.<task>`,
# for example `make lexcite.benchmark`.

.PHONY: build test quality

build:            ## Build every binary of the workspace in release mode
	cargo build --release --workspace

test:             ## Run the tests of every crate
	cargo test --workspace

quality:          ## Formatting and lints, as CI runs them
	cargo fmt --all --check
	cargo clippy --workspace --all-targets -- -D warnings

lexcite.%:
	$(MAKE) -C crates/lexcite $*

lextree.%:
	$(MAKE) -C crates/lextree $*
