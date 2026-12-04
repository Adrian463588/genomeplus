"""Compare an indexed VCF query with a direct pass over the original VCF."""
from collections import Counter
import gzip
import json
from pathlib import Path
import sys

sample, result = map(Path, sys.argv[1:])
indexed = json.loads(result.read_text(encoding="utf-8-sig"))
assert indexed["next_offset"] is None
chromosome, region = indexed["region"].split(":")
start, end = map(int, region.split("-"))
expected = []
with gzip.open(sample, "rt", encoding="utf-8") as lines:
    for line in lines:
        if line.startswith("#CHROM"):
            assert line.split()[9:] == indexed["sample_names"]
        if line.startswith("#"):
            continue
        fields = line.rstrip("\r\n").split("\t")
        if fields[0] == chromosome and start <= int(fields[1]) <= end:
            expected.append((fields[0], int(fields[1]), fields[2], fields[3], fields[4], fields[6]))
actual = [(row["chromosome"], row["position"], row["id"], row["reference"], row["alternate"], row["filter"])
          for row in indexed["rows"]]
assert Counter(actual) == Counter(expected)
assert expected, "Benchmark must contain observed source records."
print(json.dumps({"region": indexed["region"], "records": len(actual),
                  "unique_positions": len({row[1] for row in actual}),
                  "reference_declared": indexed["reference"]}, indent=2))
