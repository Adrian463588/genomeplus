"""Independently calculate Galaxy D01 statistics and compare Rust CLI JSON."""
from collections import Counter
from hashlib import md5, sha256
import gzip
from itertools import zip_longest
import json
import math
from pathlib import Path
import sys

source, result = map(Path, sys.argv[1:])
raw = source.read_bytes()
assert md5(raw).hexdigest() == "d6031015b00efe22e9023191c017b5b8"
with gzip.open(source, "rt", encoding="ascii") as reads:
    records = list(zip(*([iter(reads)] * 4), strict=True))
sequences = [sequence.strip().upper() for _, sequence, _, _ in records]
qualities = [quality.rstrip("\r\n").encode("ascii") for _, _, _, quality in records]
assert all(len(bases) == len(scores) for bases, scores in zip(sequences, qualities, strict=True))
counts = Counter("".join(sequences))
canonical = sum(counts[base] for base in "ACGT")
gc = counts["G"] + counts["C"]
bases = sum(counts.values())
expected = {
    "reads": len(records),
    "bases": bases,
    "canonical_bases": canonical,
    "ambiguous_bases": bases - canonical,
    "n_bases": counts["N"],
    "gc_bases": gc,
    "gc_fraction": gc / canonical,
    "mean_phred": sum(sum(quality) for quality in qualities) / bases - 33,
    "phred_encoding": 33,
    "read_lengths": dict(Counter(str(len(sequence)) for sequence in sequences)),
}
actual = json.loads(result.read_text(encoding="utf-8-sig"))
for name, value in expected.items():
    assert math.isclose(value, actual[name], abs_tol=1e-12) if isinstance(value, float) else value == actual[name], name
positions = list(zip_longest(*qualities))
assert len(positions) == len(actual["per_position_mean_phred"])
assert len(positions) == len(actual["per_position_observations"])
for index, position in enumerate(positions):
    called = [score for score in position if score is not None]
    assert len(called) == actual["per_position_observations"][index]
    assert math.isclose(sum(called) / len(called) - 33, actual["per_position_mean_phred"][index], abs_tol=1e-12)
print(json.dumps({"sha256": sha256(raw).hexdigest(), "positions_compared": len(positions), **expected}, indent=2))
