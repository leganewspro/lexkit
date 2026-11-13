"""Compares lextree clean output with the PHP oracle output, line by line."""
import json, sys
php = [json.loads(l) for l in open(sys.argv[1])]
rs = [json.loads(l) for l in open(sys.argv[2])]
norm = lambda c: c if isinstance(c, dict) else {}
bad = [(a['id'], k) for a, b in zip(php, rs) for k, ok in (('text', a['text'] == b['text']), ('counts', norm(a['counts']) == b['counts']), ('samples', a['samples'] == b['samples'])) if not ok]
print(f"{len(php)} texts, {len(bad)} differences", bad[:5])
sys.exit(1 if bad or len(php) != len(rs) else 0)
