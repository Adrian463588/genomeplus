"""Join a bounded ClinVar GRCh38 snapshot to normalized HG002 research calls."""
import argparse
from collections import defaultdict
import gzip
import hashlib
import json
from pathlib import Path


def digest(path):
    with path.open("rb") as source:
        return hashlib.file_digest(source, "sha256").hexdigest()


def records(path):
    with gzip.open(path, "rt", encoding="utf-8") as source:
        for line in source:
            if line.startswith("#"):
                continue
            chrom, pos, identifier, ref, alt, _, _, info, *_ = line.rstrip("\r\n").split("\t")
            # ClinVar values are retained at the source-record level. Multi-allelic evidence
            # needs explicit per-allele decoding before attachment.
            if "," not in alt and all(base in "ACGT" for base in ref + alt):
                yield (chrom.removeprefix("chr"), int(pos), ref, alt), identifier, info


def annotate(calls, snapshot, benchmark, output):
    provenance = json.loads(benchmark.read_text(encoding="utf-8"))
    if provenance["assembly"] != "GRCh38 chr20" or provenance["sha256"].get(calls.name) != digest(calls):
        raise ValueError("Calls do not match the benchmark's recorded GRCh38 input.")
    with gzip.open(snapshot, "rt", encoding="utf-8") as file:
        header = []
        for line in file:
            if not line.startswith("#"):
                break
            header.append(line.rstrip())
    if not any(line.startswith("##reference=") and "GRCh38" in line for line in header):
        raise ValueError("ClinVar VCF must declare GRCh38.")
    date = next((line.removeprefix("##fileDate=") for line in header if line.startswith("##fileDate=")), "")
    if not date:
        raise ValueError("ClinVar VCF must declare its snapshot date.")
    targets = {key for key, _, _ in records(calls)}
    annotations = defaultdict(list)
    for key, variation_id, info in records(snapshot):
        if key not in targets:
            continue
        values = dict(pair.split("=", 1) for pair in info.split(";") if "=" in pair)
        annotations[key].append({
            "variation_id": variation_id,
            "submitted_significance": values.get("CLNSIG"),
            "review_status": values.get("CLNREVSTAT"),
            "conditions": values.get("CLNDN"),
            "conflict_details": values.get("CLNSIGCONF"),
        })
    result = {
        "source": "NCBI ClinVar GRCh38 VCF",
        "snapshot_date": date, "snapshot_sha256": digest(snapshot), "calls_sha256": digest(calls),
        "region": provenance["region"], "method": "Exact chromosome, position, REF and ALT matching",
        "total_calls": len(targets), "annotated_calls": len(annotations),
        "predictions_available": False, "research_use_only": True,
        "records": [
            {"chromosome": chrom, "position": position, "ref": ref, "alt": alt,
             "evidence": annotations.get((chrom, position, ref, alt), [])}
            for chrom, position, ref, alt in sorted(targets)
        ],
    }
    with output.open("x", encoding="utf-8") as stream:
        json.dump(result, stream, indent=2)
        stream.write("\n")
    print(json.dumps({key: value for key, value in result.items() if key != "records"}, indent=2))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("calls", "snapshot", "benchmark", "output"):
        parser.add_argument(name, type=Path)
    values = parser.parse_args()
    annotate(values.calls, values.snapshot, values.benchmark, values.output)
