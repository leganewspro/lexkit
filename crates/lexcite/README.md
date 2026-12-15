# Lexcite: Deterministic Citation Detection and Title Normalisation for Congolese Legal Texts

> Follow-up to [Automated Citation Detection in Congolese Legal Texts](https://ieeexplore.ieee.org/document/11299672) (ETNCC 2025)

Our previous work detected citations in Congolese legal titles by annotating 8,400 titles with GPT-4o-mini and training
a spaCy NER model on them. lexcite takes the opposite route: no model, no training data, no network call. It is a
deterministic parser written in Rust that reads a title with closed word lists and explicit decision rules taken from
an annotation specification, and extracts the document type, reference numbers, dates, subject, parties and the acts
the title cites. The same title always gives the same record, every extracted value points back to the characters it
came from, and a wrong reading can be traced to the rule that produced it and fixed there. On top of extraction,
lexcite reduces each title to an identity key, finds the acts any legal text cites together with the relation it
states to each (amends, repeals, implements, based on), and links those citations to known documents. On the 5,306
titles of the Leganews corpus, it gives 4,279 titles (81%) enough fields to identify their act, produces a
schema-valid record for every title, and processes the whole corpus in under half a second on a laptop CPU. It
reproduces the specification's eight gold records exactly, and on a 58-statement citation gold set it finds 68 of 71
citations with no false one and the right relation for each; the three it misses are an act cited by name only. Most
of that set guided development, so a 400-title stratified calibration set is drawn for human annotation to measure
accuracy independently. Linking the citations found in titles yields 152 resolved references,
107 of which are relations the platform did not hold yet. The Leganews corpus these numbers come from is not part of this repository.

## How to cite the previous work

```bib
@INPROCEEDINGS{11299672,
  author={Ngandu, Bernard and Mateus, Jovita and Mbale, Landry and Bagula, Antoine},
  booktitle={2025 International Conference on Emerging Trends in Networks and Computer Communications (ETNCC)},
  title={Automated Citation Detection in Congolese Legal Texts: Leveraging LLM-Based NER for Knowledge Graph Construction},
  year={2025},
  pages={994-999},
  doi={10.1109/ETNCC66224.2025.11299672}
}
```

## Usage

Requires Rust 1.99 or later. Python 3 runs the benchmark scripts.

Run the commands from `crates/lexcite`, or from the repository root as `make lexcite.<task>`.

```bash
cd crates/lexcite
make build
make test
```

1. **Corpus**

The corpus tasks (`parse`, `normalize`, `cite`, `benchmark`, `baseline`, `sample`) read a corpus directory that is not
part of this repository: set `LEXCITE_CORPUS` to a directory holding `works.csv` (columns `id`, `kind`, `type`,
`title`, `date`, `jurisdiction`, `status`, `reference`), `work_relations.csv`, `citations.v1.jsonl`, `gold/v1/` and
`baseline.json`. The commands themselves read any titles you give them.

2. **Parsing**

Each command reads titles (one per line, CSV or JSONL) and writes one JSON object per line.

```bash
make parse       # annotation records of every title (out/records.jsonl)
make normalize   # identity keys and canonical title (out/normalized.jsonl)
make cite        # citations in every title, linked to known works (out/citations.jsonl)

echo "Loi n° 26/017 du 30 juin 2026 modifiant la loi n°17/001 du 08 février 2017" | ../../target/release/lexcite parse
```

3. **Benchmark and annotation**

The benchmark scores extraction and citation detection against hand-checked records, reads the whole corpus, and
fails when a number falls below the saved baseline.

```bash
make benchmark   # compare with the corpus baseline.json
make baseline    # save this run as the new baseline
make sample      # draw the 400-title calibration set into the corpus gold/v1 for annotators
```

4. **Tasks**

```bash
make build       # build the release binary
make test        # unit tests and specification edge cases
make clean       # remove build output and generated files
```

## Documentation

- [Usage](docs/usage.md): commands, input formats and what each output contains
- [Design](docs/design.md): how the parser is organised and the decisions behind it
- [Benchmark](docs/benchmark.md): what is measured, how to annotate, results and known gaps
- [Lexicon](docs/lexicon.md): how to add a Work Type, an operator or a word, and how the tests check it
- [Release](../../docs/release.md): how a release of the workspace is cut
