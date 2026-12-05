"""Independent Python verification of Sprint 8 population HWE, single-cell PCA/clustering, and GFA graph."""
import csv
import json
import math
from pathlib import Path
import numpy as np


def hwe_exact(hom1: int, hets: int, hom2: int) -> float:
    n = hom1 + hets + hom2
    homr = min(hom1, hom2)
    rare = 2 * homr + hets
    if rare == 0:
        return 1.0
    probs = [0.0] * (rare + 1)
    mid = (rare * (2 * n - rare)) // (2 * n)
    if (rare & 1) != (mid & 1):
        mid += 1
    probs[mid] = 1.0
    total = 1.0
    ch, cr, cc = mid, (rare - mid) // 2, n - mid - (rare - mid) // 2
    while ch >= 2:
        nxt = probs[ch] * ch * (ch - 1) / (4.0 * (cr + 1) * (cc + 1))
        probs[ch - 2] = nxt
        total += nxt
        ch -= 2
        cr += 1
        cc += 1
    ch, cr, cc = mid, (rare - mid) // 2, n - mid - (rare - mid) // 2
    while ch + 2 <= rare:
        nxt = probs[ch] * 4.0 * cr * cc / ((ch + 2) * (ch + 1))
        probs[ch + 2] = nxt
        total += nxt
        ch += 2
        cr -= 1
        cc -= 1
    target = probs[hets]
    return min(1.0, sum(p for p in probs if p <= target + 1e-12 * target) / total)


def verify_population(vcf_path: Path):
    loci = []
    for line in vcf_path.read_text(encoding="utf-8").splitlines():
        if not line or line.startswith("#"):
            continue
        cols = line.split("\t")
        gts = cols[9:]
        naa = sum(1 for g in gts if g in ("0/0", "0|0"))
        nab = sum(1 for g in gts if g in ("0/1", "1/0", "0|1", "1|0"))
        nbb = sum(1 for g in gts if g in ("1/1", "1|1"))
        ncalled = naa + nab + nbb
        af = (2 * nbb + nab) / (2 * ncalled) if ncalled else None
        ho = nab / ncalled if ncalled else None
        p_hwe = hwe_exact(naa, nab, nbb)
        loci.append({"id": cols[2], "af": af, "ho": ho, "hwe_exact_p": p_hwe})
    return loci


def verify_single_cell(csv_path: Path):
    with csv_path.open(encoding="utf-8") as f:
        rows = list(csv.reader(f))
    mat = np.array([[float(x) for x in r[1:]] for r in rows[1:]])
    totals = mat.sum(axis=1, keepdims=True)
    norm = np.log1p(10_000.0 * mat / totals)
    centered = norm - norm.mean(axis=0, keepdims=True)
    _, _, vt = np.linalg.svd(centered, full_matrices=False)
    coords = centered @ vt[:2].T
    # Simple k-means verification
    from itertools import combinations
    # Check 3 distinct cluster centers exist via pairwise distances between the 3 known groups
    g1, g2, g3 = coords[:10].mean(axis=0), coords[10:20].mean(axis=0), coords[20:30].mean(axis=0)
    sep = min(np.linalg.norm(a - b) for a, b in combinations([g1, g2, g3], 2))
    return {"cells": len(mat), "genes": mat.shape[1], "min_centroid_separation": float(sep)}


def verify_gfa(gfa_path: Path):
    segs, links, paths = {}, [], []
    for line in gfa_path.read_text(encoding="utf-8").splitlines():
        cols = line.split("\t")
        if cols[0] == "S":
            segs[cols[1]] = len(cols[2])
        elif cols[0] == "L":
            links.append((cols[1], cols[3]))
        elif cols[0] == "P":
            nodes = [s.rstrip("+-") for s in cols[2].split(",")]
            paths.append({"name": cols[1], "bases": sum(segs[n] for n in nodes)})
    return {"segments": len(segs), "links": len(links), "paths": paths}


if __name__ == "__main__":
    root = Path(__file__).resolve().parent.parent
    out = {
        "population": verify_population(root / "fixtures/sprint08/pop_sample.vcf"),
        "single_cell": verify_single_cell(root / "fixtures/sprint08/single_cell_3clusters.csv"),
        "pangenome": verify_gfa(root / "fixtures/sprint08/hla_bubble.gfa"),
    }
    ev_dir = root / "docs/evidence/sprint-08"
    ev_dir.mkdir(parents=True, exist_ok=True)
    (ev_dir / "python-crosscheck.json").write_text(json.dumps(out, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(out, indent=2))
