#!/usr/bin/env python3
"""Write the fingerprint fixture the platform checks `IdentifiedWork::fingerprintOf` against.

usage: python3 scripts/export_fingerprint_fixture.py [out.jsonl]

Each line is `{"numbers": [...], "date": "YYYY-MM-DD", "fingerprint": "..."}`, taken from `lexcite normalize` over the
corpus titles of `dataset/works.csv` and over a few titles built to stress the rule (upper case, a space inside a number,
a no-break space, several numbers that sort differently as text and as numbers). Copy the file to
`api/tests/Fixtures/Lexcite/fingerprints.jsonl` in the platform and run its parity test.
"""
import csv
import json
import subprocess
import sys

EDGE_TITLES = [
    "Arrêté interministériel n° 9 et n° 10 du 5 mai 2020",
    "Loi n° 16 - 009 du 15 juillet 2016",
    "LOI N° 16/009 DU 15 JUILLET 2016",
    "Décret n° 14/014 bis du 8 mai 2014",
    "Arrêté ministériel n° CAB/MIN/FIN/001/2020 et n° 002/CAB/MIN/2020 du 3 mars 2020",
    "Ordonnance-loi n° 10/002 du 20 août 2010",
    "Loi n° 16/009 du 15 juillet 2016",
    "Loi n° 11-002 du 20 janvier 2011 portant révision de certains articles de la Constitution",
    "Loi n° 11/002 du 20 janvier 2011 portant révision de certains articles de la Constitution",
    "Arrêté interministériel n° 020/CAB/VPM/ETPS/WM/2015 et CAB/MIN/FINANCES/2015/0143 du 12 mai 2015",
]


def normalize(lines):
    out = subprocess.run(
        ["target/release/lexcite", "normalize", "--format", "jsonl"],
        input="\n".join(json.dumps({"title": t}) for t in lines),
        capture_output=True,
        text=True,
        check=True,
    ).stdout
    return [json.loads(line) for line in out.splitlines()]


def main():
    target = sys.argv[1] if len(sys.argv) > 1 else "fingerprints.jsonl"
    titles = [r["title"] for r in csv.DictReader(open("dataset/works.csv", encoding="utf-8"))]
    records = {}
    for row in normalize(titles + EDGE_TITLES):
        date = row.get("date")
        if row.get("fingerprint") and date and len(date) == 10:
            records[(tuple(row["numbers"]), date)] = row["fingerprint"]
    with open(target, "w", encoding="utf-8") as f:
        for (numbers, date), fingerprint in sorted(records.items()):
            f.write(json.dumps({"numbers": list(numbers), "date": date, "fingerprint": fingerprint}, ensure_ascii=False) + "\n")
    print(f"{target}: {len(records)} records")


if __name__ == "__main__":
    main()
