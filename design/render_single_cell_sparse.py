"""Build AG5 Single-Cell Omics Sparse CSR & H5AD Explorer wireframe via FigCraft MCP."""
import itertools
import json
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parent
TOKENS = json.loads((ROOT / "tokens.json").read_text(encoding="utf-8"))
SEQUENCE = itertools.count(1)
EXE = r"D:\ArtCraft\FigCraft\figcraft-cli.exe"


def send(server, method, params, response=True):
    packet = {"jsonrpc": "2.0", "method": method, "params": params}
    if response:
        packet["id"] = next(SEQUENCE)
    server.stdin.write(json.dumps(packet) + "\n")
    server.stdin.flush()
    if response:
        reply = json.loads(server.stdout.readline())
        if "error" in reply or reply["result"].get("isError"):
            raise RuntimeError(reply)
        return reply["result"]


def tool(server, name, **arguments):
    result = send(server, "tools/call", {"name": name, "arguments": arguments})
    return result.get("structuredContent") or json.loads(result["content"][0]["text"])


def build(server):
    send(server, "initialize", {"protocolVersion": "2024-11-05",
                               "capabilities": {}, "clientInfo": {"name": "GenomePlus", "version": "0.1"}})
    send(server, "notifications/initialized", {}, response=False)
    commands = []

    def node(alias, kind, parent=None, text=None, **props):
        geometry = {key: props.pop(key) for key in ("x", "y", "width", "height") if key in props}
        settings = {"type": kind, "name": alias, **geometry, "props": props}
        if parent:
            settings["parent"] = {"$ref": parent}
        if text:
            settings["text"] = text
        commands.append({"as": alias, "command": "node.create", "params": settings})

    def copy(alias, parent, text, color, size, width=760):
        node(alias, "text", parent, text, width=width, height=size + 8, fontSize=size, fills=[color])

    def stack(alias, parent, color, width, height, gap=14, padding=18, layout="vertical", corner=12):
        node(alias, "frame", parent, width=width, height=height, fills=[color],
             layout=layout, gap=gap, padding=padding, cornerRadius=corner)

    for idx, (mode, label) in enumerate([("light", "Sparse CSR PCA & Clusters"), ("dark", "H5AD Bound & Runtime Gate")]):
        p = TOKENS[mode]
        on_primary = "#FFFFFF" if mode == "light" else "#20242D"
        root = f"SingleCellSparse / {label}"
        node(root, "frame", x=idx * 1240, y=0, width=1180, height=780, fills=[p["canvas"]],
             layout="horizontal", gap=24, padding=24)

        rail = f"{root} / GroupedSidebar"
        stack(rail, root, p["panel"], 244, 732, gap=10, padding=16)
        copy(f"{rail} / Brand", rail, "GenomePlus", p["ink"], 20, 210)
        copy(f"{rail} / Project", rail, "CURRENT: scRNA-seq PBMC", p["muted"], 12, 210)
        for sec in ["DATA · Overview, Samples, Hub", "ANALYZE · QC, Sequence, Browser, Variants", "RESEARCH · Expression, Advanced, Breeding, Cohort", "WORKFLOWS · Workflows, Reports"]:
            box = f"{rail} / Sec / {sec[:6]}"
            stack(box, rail, p["lavender"] if sec.startswith("RESEARCH") else p["canvas"], 212, 52, gap=4, padding=10, corner=8)
            copy(f"{box} / Txt", box, sec, p["ink"], 11, 190)

        main = f"{root} / Main"
        stack(main, root, p["canvas"], 864, 732, gap=16, padding=0, corner=0)
        copy(f"{main} / Breadcrumb", main, "Research / Gene expression / Sparse Single-Cell", p["muted"], 13, 500)
        copy(f"{main} / Title", main, "Sparse Single-Cell & H5AD Pipeline", p["ink"], 26, 520)
        copy(f"{main} / Sub", main, "Memory-bounded CSR (`<= 5M NNZ`), log1p-CP10K HVG selection, seeded PCA, and k-means pseudobulk.", p["muted"], 14, 820)

        ctrl = f"{main} / Ctrl"
        stack(ctrl, main, p["panel"], 864, 140, gap=12, padding=18)
        copy(f"{ctrl} / H", ctrl, "MatrixMarket (.mtx/.mtx.gz) or .h5ad input · Seed = 42 · k = 3", p["ink"], 16, 780)
        row = f"{ctrl} / Row"
        stack(row, ctrl, p["canvas"], 820, 52, gap=12, padding=8, layout="horizontal", corner=8)
        btn = f"{row} / B0"
        stack(btn, row, p["primary"], 260, 36, gap=4, padding=8, layout="horizontal", corner=8)
        copy(f"{btn} / L", btn, "Run Sparse Single-Cell", on_primary, 13, 240)

        body = f"{main} / Body"
        stack(body, main, p["panel"], 864, 470, gap=12, padding=18)
        if mode == "light":
            copy(f"{body} / H", body, "PCA Scatter (PC1 vs PC2) & Cluster Pseudobulk Summaries", p["ink"], 17, 780)
            s1 = f"{body} / S1"
            stack(s1, body, p["sage"], 820, 62, gap=6, padding=12, corner=8)
            copy(f"{s1} / T", s1, "30 / 31 cells retained (1 MT% > 50% excluded) · 6 HVGs · 3 deterministic clusters (10, 10, 10)", p["ink"], 13, 790)
            plot = f"{body} / Plot"
            stack(plot, body, p["canvas"], 820, 260, gap=8, padding=14, corner=8)
            copy(f"{plot} / T", plot, "[SVG Seeded PCA Scatter (<= 1,500 sampled points colored by cluster) + Top HVG Markers]", p["muted"], 13, 760)
        else:
            copy(f"{body} / H", body, "HDF5 / H5AD Runtime Gate & Memory Cap", p["ink"], 17, 780)
            w = f"{body} / W"
            stack(w, body, p["blue"], 820, 100, gap=6, padding=14, corner=8)
            copy(f"{w} / T", w, "anndata + h5py detected in local venv; .mtx/.mtx.gz runs natively in Rust with 5M NNZ / 50k cell caps.", p["ink"], 13, 790)

    tool(server, "batch", label="GenomePlus AG5 Single-Cell Sparse", commands=commands)
    print(tool(server, "save_file", path=str(ROOT / "single-cell-sparse.figcraft")))


if __name__ == "__main__":
    with subprocess.Popen([EXE, "mcp", "--headless", "--automation-read-root", str(ROOT),
                           "--automation-write-root", str(ROOT)], stdin=subprocess.PIPE,
                          stdout=subprocess.PIPE, text=True, encoding="utf-8") as server:
        try:
            build(server)
        finally:
            server.stdin.close()
