BIN := ../../target/release/lexcite
# The corpus is not part of this repository: set LEXCITE_CORPUS to a directory holding works.csv,
# work_relations.csv, citations.v1.jsonl, gold/v1/ and baseline.json for parse, normalize, cite, benchmark and sample.
CORPUS ?= $(LEXCITE_CORPUS)
WORKS := $(CORPUS)/works.csv
OUT := out

.PHONY: build test parse normalize cite benchmark baseline sample clean

build:            ## Build the release binary of lexcite
	cargo build --release -p lexcite

test:             ## Run the unit tests and edge cases
	cargo test -p lexcite

parse: build      ## Annotate every corpus title (out/records.jsonl)
	@mkdir -p $(OUT)
	$(BIN) parse -i $(WORKS) --stats > $(OUT)/records.jsonl

normalize: build  ## Identity keys and canonical title of every title (out/normalized.jsonl)
	@mkdir -p $(OUT)
	$(BIN) normalize -i $(WORKS) > $(OUT)/normalized.jsonl

cite: build       ## Citations in every title, resolved against the corpus (out/citations.jsonl)
	@mkdir -p $(OUT)
	$(BIN) cite --title -i $(WORKS) --index $(WORKS) > $(OUT)/citations.jsonl

benchmark: build  ## Score against gold records and the saved baseline
	python3 scripts/benchmark.py --corpus "$(CORPUS)"

baseline: build   ## Save this run as the new baseline
	python3 scripts/benchmark.py --corpus "$(CORPUS)" --update-baseline

sample: build     ## Draw the 400-title calibration set into the corpus gold/v1 (overwrites drafts)
	LEXCITE_CORPUS="$(CORPUS)" python3 scripts/sample_gold.py

clean:            ## Remove build output and generated files
	cargo clean -p lexcite
	rm -rf $(OUT) benchmarks/latest.json
