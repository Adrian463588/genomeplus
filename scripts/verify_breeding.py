"""
Independent Python (NumPy/SciPy) oracle cross-verification for GenomePlus
Computational Genomics & Precision Breeding kernels (`breeding-check` CLI).
Produces `docs/evidence/breeding/python-crosscheck.json`.
"""
import json
import subprocess
import sys
from pathlib import Path

import numpy as np
import pandas as pd
from scipy import stats

ROOT = Path(__file__).resolve().parents[1]
WORKBENCH_BIN = ROOT / "target" / "debug" / "genomeplus-workbench.exe"


def run_rust_cli(*args: str) -> dict:
    cmd = [str(WORKBENCH_BIN), "breeding-check", *args]
    flags = getattr(subprocess, "CREATE_NO_WINDOW", 0)
    res = subprocess.run(cmd, capture_output=True, text=True, check=True, creationflags=flags)
    return json.loads(res.stdout)


def load_dosage_df(path: Path) -> tuple[list[str], list[str], np.ndarray]:
    df = pd.read_csv(path)
    samples = df.iloc[:, 0].astype(str).tolist()
    markers = df.columns[1:].astype(str).tolist()
    mat = df.iloc[:, 1:].to_numpy(dtype=np.float64)
    return samples, markers, mat


def verify_grm(name: str, csv_path: Path, ploidy: int = 2, maf_min: float = 0.05) -> dict:
    rust = run_rust_cli("grm", str(csv_path), str(ploidy), str(maf_min))
    _, _, m = load_dosage_df(csv_path)
    n = m.shape[0]
    kept = []
    denom = 0.0
    for j in range(m.shape[1]):
        col = m[:, j]
        valid = ~np.isnan(col)
        if valid.sum() == 0 or valid.mean() < 0.5:
            continue
        p = float(np.clip(col[valid].sum() / (ploidy * valid.sum()), 0.0, 1.0))
        maf = min(p, 1.0 - p)
        two_pq = 2.0 * p * (1.0 - p)
        if maf >= maf_min and two_pq > 1e-12:
            filled = np.where(valid, col, 2.0 * p) - 2.0 * p
            kept.append(filled)
            denom += two_pq
    z = np.column_stack(kept)
    g_py = (z @ z.T) / denom
    g_rs = np.array(rust["matrix"], dtype=np.float64)
    max_diff = float(np.max(np.abs(g_py - g_rs)))
    assert max_diff < 1e-8, f"{name} GRM mismatch: {max_diff}"
    return {
        "dataset": name,
        "method": "VanRaden Method 1 GRM",
        "samples": n,
        "retained_markers": int(z.shape[1]),
        "max_abs_diff": max_diff,
        "tolerance": 1e-8,
        "status": "PASS",
    }


def verify_pca(name: str, csv_path: Path, ploidy: int = 2, maf_min: float = 0.05, k: int = 3) -> dict:
    rust = run_rust_cli("pca", str(csv_path), str(ploidy), str(maf_min), str(k))
    _, _, m = load_dosage_df(csv_path)
    cols = []
    for j in range(m.shape[1]):
        col = m[:, j]
        valid = ~np.isnan(col)
        if valid.sum() < 2 or valid.mean() < 0.5:
            continue
        p = float(np.clip(col[valid].sum() / (ploidy * valid.sum()), 0.0, 1.0))
        maf = min(p, 1.0 - p)
        if maf < maf_min:
            continue
        mu = col[valid].mean()
        sd = np.sqrt(np.mean((col[valid] - mu) ** 2))
        if sd <= 1e-12:
            continue
        cols.append(np.where(valid, (col - mu) / sd, 0.0))
    x_std = np.column_stack(cols)
    cov = (x_std @ x_std.T) / x_std.shape[1]
    eigvals, eigvecs = np.linalg.eigh(cov)
    idx = np.argsort(eigvals)[::-1]
    eigvals = np.maximum(eigvals[idx[:k]], 0.0)
    eigvecs = eigvecs[:, idx[:k]]
    py_scores = eigvecs * np.sqrt(eigvals * x_std.shape[1])
    rs_scores = np.array([c["coords"] for c in rust["coordinates"]], dtype=np.float64)
    # Compare explained variance ratios and absolute cosine alignment per PC axis
    ev_ratio_py = eigvals / max(np.sum(np.maximum(np.linalg.eigvalsh(cov), 0.0)), 1e-12)
    ev_diff = float(np.max(np.abs(ev_ratio_py - np.array(rust["explained_variance_ratio"]))))
    min_cos = 1.0
    for c in range(k):
        a = py_scores[:, c]
        b = rs_scores[:, c]
        cos = abs(float(np.dot(a, b) / (np.linalg.norm(a) * np.linalg.norm(b))))
        min_cos = min(min_cos, cos)
    assert ev_diff < 1e-6 and min_cos > 0.9999, f"{name} PCA mismatch: ev={ev_diff}, cos={min_cos}"
    return {
        "dataset": name,
        "method": "Dual Genotype PCA",
        "components": k,
        "max_ev_ratio_diff": ev_diff,
        "min_axis_abs_cosine": min_cos,
        "status": "PASS",
    }


def verify_ld(name: str, csv_path: Path, max_markers: int = 30, maf_min: float = 0.05) -> dict:
    rust = run_rust_cli("ld", str(csv_path), "2", str(max_markers), str(maf_min))
    _, _, m = load_dosage_df(csv_path)
    kept = []
    for j in range(m.shape[1]):
        col = m[:, j]
        valid = ~np.isnan(col)
        if valid.sum() < 3 or valid.mean() < 0.5:
            continue
        p = float(np.clip(col[valid].mean() / 2.0, 0.0, 1.0))
        if min(p, 1.0 - p) >= maf_min:
            kept.append(j)
            if len(kept) == max_markers:
                break
    r2s = []
    for i in range(len(kept) - 1):
        for j in range(i + 1, len(kept)):
            a = m[:, kept[i]]
            b = m[:, kept[j]]
            mask = ~np.isnan(a) & ~np.isnan(b)
            if mask.sum() < 3:
                continue
            x, y = a[mask], b[mask]
            if np.var(x) <= 1e-12 or np.var(y) <= 1e-12:
                continue
            r = np.corrcoef(x, y)[0, 1]
            r2s.append(float(r * r))
    mean_diff = abs(float(np.mean(r2s)) - float(rust["mean_r2"]))
    p90_diff = abs(float(np.percentile(r2s, 90)) - float(rust["p90_r2"]))
    assert mean_diff < 1e-8 and p90_diff < 1e-8, f"{name} LD mismatch"
    return {
        "dataset": name,
        "method": "Pairwise Dosage LD r^2",
        "pair_count": len(r2s),
        "mean_r2_diff": mean_diff,
        "p90_r2_diff": p90_diff,
        "status": "PASS",
    }


def verify_gwas_fixture(geno_path: Path, pheno_path: Path) -> dict:
    rust = run_rust_cli("gwas", str(geno_path), "2", str(pheno_path), "grain_yield", "2", "0.05")
    samples, markers, m = load_dosage_df(geno_path)
    ph = pd.read_csv(pheno_path)
    y_map = ph[ph["trait"] == "grain_yield"].groupby("accession_code")["value"].mean().to_dict()
    y = np.array([y_map[s] for s in samples], dtype=np.float64)

    # Covariates: intercept + top 2 PCs
    std_cols = []
    for j in range(m.shape[1]):
        col = m[:, j]
        sd = np.std(col)
        std_cols.append((col - np.mean(col)) / sd)
    x_std = np.column_stack(std_cols)
    cov = (x_std @ x_std.T) / x_std.shape[1]
    eigvals, eigvecs = np.linalg.eigh(cov)
    idx = np.argsort(eigvals)[::-1][:2]
    pcs = eigvecs[:, idx] * np.sqrt(np.maximum(eigvals[idx], 0.0) * x_std.shape[1])
    c_mat = np.column_stack([np.ones(len(y)), pcs])

    max_p_diff = 0.0
    rust_hits = {h["marker"]: h for h in rust["hits"]}
    for j, name in enumerate(markers):
        x = m[:, j]
        x_aug = np.column_stack([c_mat, x])
        beta_hat, _, _, _ = np.linalg.lstsq(x_aug, y, rcond=None)
        resid = y - x_aug @ beta_hat
        df = len(y) - x_aug.shape[1]
        s2 = float((resid @ resid) / df)
        cov_b = s2 * np.linalg.inv(x_aug.T @ x_aug)
        t_stat = float(beta_hat[-1] / np.sqrt(cov_b[-1, -1]))
        p_val = float(2.0 * stats.t.sf(abs(t_stat), df))
        max_p_diff = max(max_p_diff, abs(p_val - rust_hits[name]["p_value"]))
    assert max_p_diff < 1e-6, f"GWAS p-value mismatch: {max_p_diff}"
    return {
        "dataset": geno_path.name,
        "method": "OLS GWAS + 2 PCs",
        "markers_tested": len(markers),
        "max_p_value_diff": max_p_diff,
        "status": "PASS",
    }


def verify_gblup_loeo(geno_path: Path, pheno_path: Path) -> dict:
    rust = run_rust_cli("gblup", str(geno_path), "2", str(pheno_path), "grain_yield", "loeo", "2", "1.0", "0.05")
    samples, _, m = load_dosage_df(geno_path)
    s_idx = {s: i for i, s in enumerate(samples)}
    ph = pd.read_csv(pheno_path)
    ph = ph[ph["trait"] == "grain_yield"]
    envs = sorted(ph["environment"].unique())
    all_obs, all_pred = [], []
    for env in envs:
        train = ph[ph["environment"] != env]
        test = ph[ph["environment"] == env]
        tr_agg = train.groupby("accession_code")["value"].mean()
        tr_accs = list(tr_agg.index)
        tr_rows = [s_idx[a] for a in tr_accs]
        y_tr = tr_agg.to_numpy(dtype=np.float64)

        m_tr = m[tr_rows, :]
        kept = []
        denom = 0.0
        for j in range(m.shape[1]):
            p = float(m_tr[:, j].mean() / 2.0)
            tpq = 2.0 * p * (1.0 - p)
            if min(p, 1.0 - p) >= 0.05 and tpq > 1e-12:
                kept.append((j, 2.0 * p))
                denom += tpq
        z_tr = np.column_stack([m_tr[:, j] - mu2p for j, mu2p in kept])
        v = (z_tr @ z_tr.T) / denom + np.eye(len(tr_rows))
        ones = np.ones(len(tr_rows))
        v_inv_1 = np.linalg.solve(v, ones)
        v_inv_y = np.linalg.solve(v, y_tr)
        mu = float((ones @ v_inv_y) / (ones @ v_inv_1))
        alpha = np.linalg.solve(v, y_tr - mu)

        te_rows = [s_idx[a] for a in test["accession_code"]]
        z_te = np.column_stack([m[te_rows, j] - mu2p for j, mu2p in kept])
        pred = mu + ((z_te @ z_tr.T) / denom) @ alpha
        all_obs.extend(test["value"].to_numpy(dtype=np.float64).tolist())
        all_pred.extend(pred.tolist())

    rmse_py = float(np.sqrt(np.mean((np.array(all_obs) - np.array(all_pred)) ** 2)))
    rmse_diff = abs(rmse_py - float(rust["overall_rmse"]))
    r_py = float(np.corrcoef(all_obs, all_pred)[0, 1])
    r_diff = abs(r_py - float(rust["overall_pearson_r"]))
    assert rmse_diff < 1e-8 and r_diff < 1e-8, f"GBLUP LOEO mismatch: rmse={rmse_diff}, r={r_diff}"
    return {
        "dataset": geno_path.name,
        "method": "Dual GBLUP LOEO CV",
        "overall_pearson_r": r_py,
        "overall_rmse": rmse_py,
        "rmse_diff": rmse_diff,
        "pearson_r_diff": r_diff,
        "status": "PASS",
    }


def verify_pedigree(ped_path: Path) -> dict:
    rust = run_rust_cli("pedigree", str(ped_path))
    a_rs = np.array(rust["matrix"], dtype=np.float64)
    # Exact Mrode (2005) matrix for the 6-animal pedigree [1..6]
    expected = np.array([
        [1.0,   0.0,   0.5,   0.5,   0.5,   0.25 ],
        [0.0,   1.0,   0.5,   0.0,   0.25,  0.625],
        [0.5,   0.5,   1.0,   0.25,  0.625, 0.5625],
        [0.5,   0.0,   0.25,  1.0,   0.625, 0.3125],
        [0.5,   0.25,  0.625, 0.625, 1.125, 0.6875],
        [0.25,  0.625, 0.5625,0.3125,0.6875,1.125],
    ])
    diff = float(np.max(np.abs(a_rs - expected)))
    assert diff < 1e-12, f"Henderson A-matrix mismatch: {diff}"
    return {
        "dataset": ped_path.name,
        "method": "Henderson (1976) Pedigree A-Matrix",
        "individuals": len(rust["individuals"]),
        "max_abs_diff": diff,
        "status": "PASS",
    }


def main() -> int:
    if not WORKBENCH_BIN.exists():
        print(f"Missing binary: {WORKBENCH_BIN}. Run cargo build --bin genomeplus-workbench first.", file=sys.stderr)
        return 1

    results = [
        verify_pedigree(ROOT / "data/breeding/cattle_pedigree_mrode.csv"),
        verify_grm("dryad_equus_diploid", ROOT / "data/breeding/dryad_equus_diploid_genotypes.csv"),
        verify_pca("dryad_equus_diploid", ROOT / "data/breeding/dryad_equus_diploid_genotypes.csv"),
        verify_ld("dryad_equus_diploid", ROOT / "data/breeding/dryad_equus_diploid_genotypes.csv"),
        verify_grm("rice_sanchez_220x200", ROOT / "data/breeding/rice_sanchez_genotypes_220x200.csv"),
        verify_pca("rice_sanchez_220x200", ROOT / "data/breeding/rice_sanchez_genotypes_220x200.csv"),
        verify_pca("cimmyt_wheat_hexaploid_exploratory", ROOT / "data/breeding/cimmyt_wheat_genotypes_120x400.csv", ploidy=6),
        verify_gwas_fixture(ROOT / "fixtures/breeding/diploid_genotypes.csv", ROOT / "fixtures/breeding/diploid_phenotypes.csv"),
        verify_gblup_loeo(ROOT / "fixtures/breeding/diploid_genotypes.csv", ROOT / "fixtures/breeding/diploid_phenotypes.csv"),
    ]

    out_path = ROOT / "docs/evidence/breeding/python-crosscheck.json"
    out_path.write_text(json.dumps({"checks": results}, indent=2), encoding="utf-8")
    print(json.dumps({"status": "ALL_PASS", "count": len(results), "output": str(out_path)}, indent=2))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
