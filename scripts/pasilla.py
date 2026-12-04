"""Run a local negative-binomial differential-expression analysis on Pasilla counts."""
import argparse
import hashlib
import importlib.metadata
import json
import os
from pathlib import Path

os.environ.setdefault("OPENBLAS_NUM_THREADS", "2")
os.environ.setdefault("OMP_NUM_THREADS", "2")

import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt
import numpy as np
import pandas as pd
from pydeseq2.dds import DeseqDataSet
from pydeseq2.ds import DeseqStats
from sklearn.decomposition import PCA

VERSION = "0.5.4"
DESIGN = "~ layout + condition"
ALPHA = 0.05


def inputs(count_path, metadata_path):
    if count_path.stat().st_size > 12_000_000 or metadata_path.stat().st_size > 500_000:
        raise ValueError("Use a compact count matrix and sample sheet.")
    counts = pd.read_csv(count_path, sep="\t", index_col="gene_id", nrows=50_001)
    metadata = pd.read_csv(metadata_path, index_col="file")
    metadata.index = metadata.index.str.removesuffix("fb")
    metadata = metadata.rename(columns={"type": "layout"})
    if counts.shape[0] > 50_000 or not 4 <= counts.shape[1] <= 100:
        raise ValueError("Expected at most 50,000 genes and 4–100 samples.")
    if not counts.index.is_unique or counts.index.hasnans or not metadata.index.is_unique:
        raise ValueError("Gene identifiers and sample identifiers must be unique and present.")
    if set(counts.columns) != set(metadata.index):
        raise ValueError("Count matrix columns must match sample identifiers.")
    if any(not pd.api.types.is_integer_dtype(column) for column in counts.dtypes):
        raise ValueError("Counts must be nonnegative integers with no missing values.")
    if counts.lt(0).any().any() or counts.sum(axis=0).eq(0).any():
        raise ValueError("Counts must be nonnegative and each sample must have a positive library size.")
    metadata = metadata.loc[counts.columns, ["layout", "condition"]].copy()
    if metadata.isna().any().any() or set(metadata["condition"]) != {"treated", "untreated"}:
        raise ValueError("The sample sheet requires treatment and sequencing-layout labels.")
    if min(metadata["condition"].value_counts()) < 2:
        raise ValueError("Each treatment group requires at least two samples.")
    if not metadata.groupby("layout")["condition"].nunique().eq(2).all():
        raise ValueError("Each sequencing layout must contain both conditions.")
    selected = counts.loc[counts.sum(axis=1) >= 10]
    if selected.shape[0] < 2:
        raise ValueError("Too few genes have at least 10 total reads.")
    return selected.T, metadata, counts.shape[0]


def plots(output, transformed, meta, result):
    pca = PCA(n_components=2, svd_solver="full").fit(transformed)
    coordinates = pd.DataFrame(pca.transform(transformed), index=meta.index, columns=["PC1", "PC2"]).join(meta)
    coordinates.to_csv(output / "pca.csv")
    fig, axis = plt.subplots(layout="constrained")
    for group, color, marker in [("treated", "#67569a", "o"), ("untreated", "#256154", "^")]:
        rows = coordinates.loc[coordinates["condition"] == group]
        axis.scatter(rows["PC1"], rows["PC2"], label=group, c=color, marker=marker)
        for sample, row in rows.iterrows():
            axis.annotate(sample, (row.PC1, row.PC2), xytext=(4, 3), textcoords="offset points", fontsize=7)
    axis.set(xlabel=f"PC1 ({pca.explained_variance_ratio_[0]:.1%})",
             ylabel=f"PC2 ({pca.explained_variance_ratio_[1]:.1%})", title="Pasilla sample PCA")
    axis.legend()
    fig.savefig(output / "pca.png", dpi=160)
    plt.close(fig)

    variance = transformed.var(axis=0)
    genes = variance[variance > 0].nlargest(24).index
    heatmap = transformed[genes]
    heatmap = (heatmap - heatmap.mean(axis=0)) / heatmap.std(axis=0, ddof=1)
    heatmap.T.to_csv(output / "heatmap.csv")
    fig, axis = plt.subplots(figsize=(7, 7), layout="constrained")
    image = axis.imshow(heatmap.T, aspect="auto", cmap="PuOr_r", vmin=-2, vmax=2)
    axis.set_xticks(range(len(meta)), meta.index, rotation=45, ha="right")
    axis.set_yticks(range(len(genes)), genes, fontsize=7)
    axis.set_title("Highest-variance genes")
    fig.colorbar(image, ax=axis, label="Per-gene standard score")
    fig.savefig(output / "heatmap.png", dpi=160)
    plt.close(fig)

    tested = result.dropna(subset=["padj", "log2FoldChange"])
    significant = tested["padj"] < ALPHA
    fig, axis = plt.subplots(layout="constrained")
    for mask, color, label in [(~significant, "#526071", "Adjusted p ≥ 0.05"),
                               (significant, "#67569a", "Adjusted p < 0.05")]:
        rows = tested[mask]
        axis.scatter(rows["log2FoldChange"], -np.log10(rows["padj"].clip(lower=np.finfo(float).tiny)),
                     c=color, label=label, s=8, alpha=.7)
    axis.set(xlabel="Log₂ fold change (treated / untreated)", ylabel="−log₁₀ adjusted p-value",
             title="Pasilla differential expression")
    axis.legend()
    fig.savefig(output / "volcano.png", dpi=160)
    plt.close(fig)

    return pca.explained_variance_ratio_.tolist()


def main(args):
    if importlib.metadata.version("pydeseq2") != VERSION:
        raise RuntimeError(f"Provision PyDESeq2 {VERSION} for this workflow.")
    counts, meta, total = inputs(args.counts, args.metadata)
    args.output.mkdir(parents=True, exist_ok=False)
    dds = DeseqDataSet(counts=counts, metadata=meta, design=DESIGN, n_cpus=2, refit_cooks=True, quiet=True)
    matrix = np.asarray(dds.obsm["design_matrix"])
    if np.linalg.matrix_rank(matrix) != matrix.shape[1] or matrix.shape[0] <= matrix.shape[1]:
        raise ValueError("The sample design is confounded or lacks residual degrees of freedom.")
    dds.deseq2()
    stats = DeseqStats(dds, contrast=["condition", "treated", "untreated"], alpha=ALPHA,
                      independent_filter=True, cooks_filter=True, n_cpus=2, quiet=True)
    stats.summary()
    result = stats.results_df
    result.to_csv(args.output / "differential-expression.csv")
    transformed = pd.DataFrame(np.log2(dds.layers["normed_counts"] + 1), index=counts.index, columns=counts.columns)
    variance = plots(args.output, transformed, meta, result)
    summary = {"engine": "PyDESeq2", "engine_version": VERSION, "design": DESIGN,
               "contrast": ["condition", "treated", "untreated"], "alpha": ALPHA,
               "samples": meta["condition"].value_counts().to_dict(), "input_genes": total,
               "genes_after_prefilter": len(result), "adjusted_p_values": int(result["padj"].notna().sum()),
               "adjusted_p_below_alpha": int(result["padj"].lt(ALPHA).sum()), "pca_variance_ratio": variance,
               "visualization_transform": "log2(median-ratio-normalized count + 1)",
               "input_sha256": {path.name: hashlib.file_digest(path.open("rb"), "sha256").hexdigest()
                                for path in (args.counts, args.metadata)}}
    (args.output / "summary.json").write_text(json.dumps(summary, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(summary, indent=2))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("counts", "metadata", "output"):
        parser.add_argument(name, type=Path)
    main(parser.parse_args())
