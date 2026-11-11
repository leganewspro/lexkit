# Changelog

## 0.2.0 - 2026-11-11

### Added

- `legal-titles` binary with three commands: `parse` (Annotation Specification v1 records), `normalize` (identity key,
  Identified Work fingerprint, canonical title) and `cite` (citations and relations in free text, with `--index` to
  resolve them to Works). Input as lines, CSV or JSONL; output as JSONL.
- Platform Work Type keys and Relation Types beside the specification's values, taken from the platform's
  `WorkTypeCatalogue` and `RelationInductionCatalogue`.
- Judicial titles as the platform stores them: decisions named after the parties without a dash, spelled-out rolls
  (`Rôle Constitutionnel 1699`, `Recours en Annulation 1101`), procedural notices, parties as claimant and respondent,
  and a court hint for titles whose court moved to the Work metadata.
- Document kinds found in the corpus: Édit, Communiqué, Note, Note d'orientation, Statuts, Lettre, Arrangement, Avis au
  public, Conseil des ministres, `Ordonnance d'organisation judiciaire`, `A.M.` and `A.I.M.`.
- Number lists joined by commas or written without a joiner, a second number after `et` without its prefix, and a date
  written right after a number without `du`.
- NFC in `canonical`, and decomposed accents in titles.
- `dataset/` with the platform's Works, Work Relations and Identified Works, and `scripts/export-dataset.sh` to refresh it.

### Changed

- Records are serialised with serde and validate against `schema/annotation.schema.v1.json` for all 5,306 corpus titles.
- Impossible calendar dates are kept as written and marked `ocr_suspected`.

## 0.1.0

- Standard-library parser for the eight gold records and EC09 to EC20 of the specification.
