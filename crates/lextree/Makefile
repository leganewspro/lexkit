BIN := ../../target/release/lextree

.PHONY: build test entities

build:            ## Build the release binary of lextree
	cargo build --release -p lextree

test:             ## Run the unit tests, the platform's cases, the fixtures and the command line tests (LEXTREE_FIXTURES adds more)
	cargo test -p lextree

entities:         ## Regenerate src/clean/entities.rs from PHP's html_entity_decode
	curl -sfL https://html.spec.whatwg.org/entities.json -o /tmp/lextree-entities.json
	php scripts/gen_entities.php /tmp/lextree-entities.json > src/clean/entities.rs
	cargo fmt -p lextree
