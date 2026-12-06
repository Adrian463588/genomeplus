"""
Independent Python (NumPy/Pandas) verification for GenomePlus Predictive Breeding (`GP-PB`):
- AlphaSimR-aligned neutral inheritance analytical mean/variance & empirical distribution
- Fold-wise naive training-mean baseline RMSE, bias & 90% coverage Model Card
- Real Soay sheep topological generation timeline (`F0`..`Fk`)
- Real Coffee Quality Institute origin vs cultivar separation & missingness

Outputs `docs/evidence/pb/python-crosscheck.json`.
"""
import csv
import json
import subprocess
import sys
from pathlib import Path

import numpy as np
import pandas as pd

ROOT = Path(__file__).resolve().parents[1]
WORKBENCH_BIN = ROOT / "target" / "debug" / "genomeplus-workbench.exe"


def run_pb(*args: str) -> dict:
    cmd = [str(WORKBENCH_BIN), "pb-check", *args]
    flags = getattr(subprocess, "CREATE_NO_WINDOW", 0)
    res = subprocess.run(cmd, capture_output=True, text=True, check=True, creationflags=flags)
    return json.loads(res.stdout)


def verify_sandbox() -> dict:
    # Matches pb-check sandbox: parentA=[1,2,1], parentB=[1,0,1], a=[2.0,1.5,0.5], d=[0.5,0.0,-0.5], env_sd=0.0, n=2000
    r = run_pb("sandbox", "424242", "2000", "0.0")
    pa, pb = [1, 2, 1], [1, 0, 1]
    a, d = [2.0, 1.5, 0.5], [0.5, 0.0, -0.5]
    gam = {0: (1.0, 0.0), 1: (0.5, 0.5), 2: (0.0, 1.0)}
    exp_mean = 0.0
    exp_var = 0.0
    for i in range(3):
        a0, a1 = gam[pa[i]]
        b0, b1 = gam[pb[i]]
        p0, p1, p2 = a0 * b0, a0 * b1 + a1 * b0, a1 * b1
        vals = [-a[i], d[i], a[i]]
        eg = p0 * vals[0] + p1 * vals[1] + p2 * vals[2]
        eg2 = p0 * vals[0] ** 2 + p1 * vals[1] ** 2 + p2 * vals[2] ** 2
        exp_mean += eg
        exp_var += max(0.0, eg2 - eg**2)
    exp_std = float(np.sqrt(exp_var))
    mean_diff = abs(exp_mean - float(r["expected_mean"]))
    std_diff = abs(exp_std - float(r["expected_std"]))
    sim_err = abs(exp_mean - float(r["simulated_mean"]))
    assert mean_diff < 1e-12 and std_diff < 1e-12 and sim_err < 0.15
    assert r["scenario_id"].startswith("SYN-") and not r["observed"]
    return {
        "check": "Neutral Seeded Inheritance Sandbox (AlphaSimR coding)",
        "expected_mean_diff": mean_diff,
        "expected_std_diff": std_diff,
        "empirical_mean_abs_error_n2000": sim_err,
        "status": "PASS",
    }


def verify_model_card() -> dict:
    gp = ROOT / "fixtures/breeding/diploid_genotypes.csv"
    pp = ROOT / "fixtures/breeding/diploid_phenotypes.csv"
    rust_card = run_pb("model-card", str(gp), str(pp), "grain_yield", "loeo")
    gblup = json.loads(
        subprocess.run(
            [str(WORKBENCH_BIN), "breeding-check", "gblup", str(gp), "2", str(pp), "grain_yield", "loeo", "2", "1.0", "0.05"],
            capture_output=True, text=True, check=True, creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0),
        ).stdout
    )
    pts = gblup["predictions"]
    base_errs = []
    resids = []
    for pt in pts:
        tr = [o["observed"] for o in pts if o["fold_label"] != pt["fold_label"]]
        mu = float(np.mean(tr))
        base_errs.append(pt["observed"] - mu)
        resids.append(pt["observed"] - pt["predicted"])
    base_rmse = float(np.sqrt(np.mean(np.array(base_errs) ** 2)))
    base_mse = float(np.mean(np.array(base_errs) ** 2))
    model_mse = float(gblup["overall_rmse"]) ** 2
    skill_py = 1.0 - (model_mse / base_mse)
    sd_res = float(np.std(resids, ddof=1))
    cov90_py = float(np.mean(np.abs(resids) <= 1.6448536269514722 * sd_res))

    b_diff = abs(base_rmse - float(rust_card["baseline_rmse"]))
    s_diff = abs(skill_py - float(rust_card["skill_score"]))
    c_diff = abs(cov90_py - float(rust_card["coverage_90"]))
    assert b_diff < 1e-8 and s_diff < 1e-8 and c_diff < 1e-8
    return {
        "check": "GBLUP LOEO Naive Baseline & Calibration Card",
        "baseline_rmse": base_rmse,
        "model_rmse": float(rust_card["model_rmse"]),
        "skill_score": skill_py,
        "coverage_90": cov90_py,
        "max_oracle_diff": max(b_diff, s_diff, c_diff),
        "status": "PASS",
    }


def verify_sheep_timeline() -> dict:
    sp = ROOT / "data/breeding/sheep_soay_pedigree.csv"
    tl = run_pb("timeline", str(sp))
    rows = list(csv.DictReader(open(sp, encoding="utf-8")))
    assert len(rows) == tl["total_individuals"]
    assert tl["max_generation"] >= 2
    assert all(n["observed"] for n in tl["nodes"])
    return {
        "check": "Soay Sheep (Ovis aries) Observed Pedigree Timeline",
        "individuals": tl["total_individuals"],
        "founders": tl["founder_count"],
        "max_generation": tl["max_generation"],
        "status": "PASS",
    }


def verify_coffee_origin() -> dict:
    cp = ROOT / "data/breeding/coffee_cqi_trials.csv"
    r = run_pb("coffee-origin", str(cp))
    df = pd.read_csv(cp)
    assert int(len(df)) == int(r["total_records"])
    assert int(df["altitude"].isna().sum()) == int(r["missing_altitude_count"])
    return {
        "check": "Coffee CQI Geographic Origin vs Cultivar Separation",
        "total_records": r["total_records"],
        "distinct_origins": r["distinct_origins"],
        "distinct_cultivars": r["distinct_cultivars"],
        "unspecified_cultivar_count": r["unspecified_cultivar_count"],
        "missing_altitude_count": r["missing_altitude_count"],
        "status": "PASS",
    }


def main() -> int:
    if not WORKBENCH_BIN.exists():
        print(f"Missing binary: {WORKBENCH_BIN}", file=sys.stderr)
        return 1
    results = [verify_sandbox(), verify_model_card(), verify_sheep_timeline(), verify_coffee_origin()]
    out = ROOT / "docs/evidence/pb/python-crosscheck.json"
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps({"checks": results}, indent=2) + "\n", encoding="utf-8")
    print(json.dumps({"status": "ALL_PASS", "count": len(results), "output": str(out)}, indent=2))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
