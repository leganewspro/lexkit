#!/usr/bin/env sh
# Compares `lextree clean` with the platform's PHP cleanup on every stored text of the dev database.
#
# Needs the platform checkout (PLATFORM, default ../../../platform) with its Composer dependencies, a local PHP 8.5
# with intl and mbstring, and the dev database container. The texts stay in a temporary directory.
#
#   scripts/parity.sh [container] [database]
set -eu

HERE="$(cd "$(dirname "$0")" && pwd)"
PLATFORM="${PLATFORM:-$HERE/../../../../platform}"
CONTAINER="${1:-leganews-postgres-1}"
DATABASE="${2:-app}"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT

docker exec "$CONTAINER" psql -U postgres -d "$DATABASE" -At \
    -c "select json_build_object('id', id, 'text', body)::text from expression_units where body <> '' order by expression_id, position" \
    > "$WORK/corpus.jsonl"
PLATFORM="$PLATFORM" php -d memory_limit=2G "$HERE/php_oracle.php" < "$WORK/corpus.jsonl" > "$WORK/php.jsonl"
cargo build --release -p lextree --quiet
start=$(date +%s)
"$HERE/../../../target/release/lextree" clean < "$WORK/corpus.jsonl" > "$WORK/rust.jsonl"
echo "lextree clean seconds: $(( $(date +%s) - start ))"
python3 "$HERE/parity.py" "$WORK/php.jsonl" "$WORK/rust.jsonl"
