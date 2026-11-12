BIN := ../../target/release/lexcite
WORKS := dataset/works.csv
OUT := out

.PHONY: build test parse normalize cite benchmark baseline sample dataset clean

build:            ## Build the release binary of lexcite
	cargo build --release -p lexcite

test:             ## Run the unit tests, edge cases and gold records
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
	python3 scripts/benchmark.py

baseline: build   ## Save this run as the new baseline
	python3 scripts/benchmark.py --update-baseline

sample: build     ## Draw the 400-title calibration set into gold/v1 (overwrites drafts)
	python3 scripts/sample_gold.py

dataset:          ## Export the platform's works, relations, identified works, jurisdictions and Work Types, then regenerate the lexicon lists
	sh scripts/export-dataset.sh
	python3 scripts/gen_jurisdictions.py
	python3 scripts/gen_work_types.py

clean:            ## Remove build output and generated files
	cargo clean -p lexcite
	rm -rf $(OUT) benchmarks/latest.json
