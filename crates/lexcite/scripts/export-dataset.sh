#!/usr/bin/env sh
# Export the corpus titles of the Leganews platform into dataset/.
#
# Reads the dev database of the platform (container leganews-postgres-1, database app)
# and writes its CSV files. Run it from the repository root after a platform import.
#
#   scripts/export-dataset.sh [container] [database]

set -eu

CONTAINER="${1:-leganews-postgres-1}"
DATABASE="${2:-app}"
OUT="$(dirname "$0")/../dataset"
mkdir -p "$OUT"

psql() {
    docker exec "$CONTAINER" psql -U postgres -d "$DATABASE" -v ON_ERROR_STOP=1 -c "$1"
}

psql "\copy (
    select w.id, w.kind, wt.taxonomy as type, w.title, w.published_on as date,
           j.name as jurisdiction, w.metadata->>'status' as status, w.metadata->>'reference' as reference
    from works w
    left join work_types wt on wt.id = w.type_id
    left join jurisdictions j on j.id::text = w.metadata->>'jurisdictionId'
    order by w.kind, w.published_on nulls last, w.id
) to stdout with csv header" > "$OUT/works.csv"

psql "\copy (
    select r.type as relation, r.source_work_id, s.title as source_title, r.target_work_id, t.title as target_title
    from work_relations r
    join works s on s.id = r.source_work_id
    join works t on t.id = r.target_work_id
    order by r.type, r.source_work_id, r.target_work_id
) to stdout with csv header" > "$OUT/work_relations.csv"

psql "\copy (
    select id, type, numbers::text as numbers, date, title, status, fingerprint
    from identified_works
    order by fingerprint nulls last, id
) to stdout with csv header" > "$OUT/identified_works.csv"

psql "\copy (
    select t.taxonomy, t.name, t.kind, t.active, p.taxonomy as parent
    from work_types t
    left join work_types p on p.id = t.parent_id
    order by t.kind, t.taxonomy
) to stdout with csv header" > "$OUT/work_types.csv"

psql "\copy (
    select taxonomy, name, short_name, branch
    from jurisdictions
    where active
    order by branch, taxonomy
) to stdout with csv header" > "$OUT/jurisdictions.csv"

wc -l "$OUT"/*.csv
echo "jurisdictions changed? regenerate the lexicon list: python3 scripts/gen_jurisdictions.py"
