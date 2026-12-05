"""Build AG2 Sequence Engine wireframe & visual QA preview via FigCraft MCP."""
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

    for idx, (mode, label) in enumerate([("light", "Assembly & Trimmer"), ("dark", "Index & Tool Guard")]):
        p = TOKENS[mode]
        on_primary = "#FFFFFF" if mode == "light" else "#20242D"
        root = f"SeqEngine / {label}"
        node(root, "frame", x=idx * 1240, y=0, width=1180, height=780, fills=[p["canvas"]],
             layout="horizontal", gap=24, padding=24)

        rail = f"{root} / GroupedSidebar"
        stack(rail, root, p["panel"], 244, 732, gap=10, padding=16)
        copy(f"{rail} / Brand", rail, "GenomePlus", p["ink"], 20, 210)
        copy(f"{rail} / Project", rail, "CURRENT: GIAB · chr20", p["muted"], 12, 210)
        for sec in [
            "DATA · Overview, Samples, Dataset Hub",
            "ANALYZE · QC, Sequence engine, Browser, Variants",
            "RESEARCH · Expression, Advanced, Breeding",
            "WORKFLOWS · Workflows, Reports",
        ]:
            box = f"{rail} / Sec / {sec[:6]}"
            stack(box, rail, p["lavender"] if sec.startswith("ANALYZE") else p["canvas"], 212, 52, gap=4, padding=10, corner=8)
            copy(f"{box} / Txt", box, sec, p["ink"], 11, 190)

        main = f"{root} / Main"
        stack(main, root, p["canvas"], 864, 732, gap=16, padding=0, corner=0)
        copy(f"{main} / Breadcrumb", main, "Analyze / Sequence engine", p["muted"], 13, 400)
        copy(f"{main} / Title", main, "Sequence Engine", p["ink"], 26, 400)
        copy(f"{main} / Sub", main, "Streaming BioKIT-parity FASTA continuity, k-mer table, SE FASTQ trimming, and bwa-mem3 companion checks.", p["muted"], 14, 820)

        controls = f"{main} / Controls"
        stack(controls, main, p["panel"], 864, 150, gap=12, padding=18)
        copy(f"{controls} / H", controls, "Source selection & operation", p["ink"], 16, 780)
        row = f"{controls} / Row"
        stack(row, controls, p["canvas"], 820, 56, gap=12, padding=8, layout="horizontal", corner=8)
        for b_i, (btxt, bg, fg) in enumerate([
            ("Compute Assembly QC", p["primary"], on_primary),
            ("Count K-mers (k=5)", p["lavender"], p["ink"]),
            ("Trim SE FASTQ (Q>=20)", p["blue"], p["ink"]),
        ]):
            btn = f"{row} / B{b_i}"
            stack(btn, row, bg, 250, 40, gap=4, padding=10, layout="horizontal", corner=8)
            copy(f"{btn} / L", btn, btxt, fg, 13, 226)

        body = f"{main} / Body"
        stack(body, main, p["panel"], 864, 460, gap=14, padding=18)
        if mode == "light":
            copy(f"{body} / H", body, "Assembly continuity & explicit GC denominators (S. cerevisiae R64)", p["ink"], 17, 800)
            kpi_row = f"{body} / KPIs"
            stack(kpi_row, body, p["canvas"], 820, 74, gap=12, padding=10, layout="horizontal", corner=8)
            for k_i, ktxt in enumerate([
                "N50: 924,431 bp (L50 = 6)",
                "N90: 439,888 bp (L90 = 13)",
                "Size: 12.16 Mb · 17 scaffolds",
            ]):
                kcard = f"{kpi_row} / K{k_i}"
                stack(kcard, kpi_row, p["sage"], 255, 52, gap=4, padding=10, corner=8)
                copy(f"{kcard} / T", kcard, ktxt, p["ink"], 13, 232)
            gc_box = f"{body} / GCNote"
            stack(gc_box, body, p["blue"], 820, 74, gap=6, padding=12, corner=8)
            copy(f"{gc_box} / T", gc_box, "Strict ACGT GC: 38.15%  |  Total-base BioKIT GC: 38.15% (N bases excluded from strict denominator)", p["ink"], 13, 790)
            curve = f"{body} / CurveArea"
            stack(curve, body, p["canvas"], 820, 210, gap=6, padding=14, corner=8)
            copy(f"{curve} / T", curve, "[SVG Scaffold Length & Cumulative Assembly Curve · bounded <=200 points]", p["muted"], 13, 760)
        else:
            copy(f"{body} / H", body, "bwa-mem3 runtime & reference companion status", p["ink"], 17, 800)
            warn = f"{body} / Warn"
            stack(warn, body, p["peach"], 820, 88, gap=6, padding=14, corner=8)
            copy(f"{warn} / T", warn, "bwa-mem3 unavailable on host (Linux/macOS prebuilt). Install via conda/mamba in WSL2. Alignment disabled cleanly.", p["ink"], 13, 790)
            idx_box = f"{body} / CompanionTable"
            stack(idx_box, body, p["canvas"], 820, 220, gap=8, padding=14, corner=8)
            copy(f"{idx_box} / T", idx_box, "Companion check: .bwt.2bit.64 [MISSING]  .pac [MISSING]  .ann [MISSING]  .amb [MISSING]  .0123 [MISSING]", p["muted"], 13, 790)

    tool(server, "batch", label="GenomePlus AG2 Sequence Engine", commands=commands)
    print(tool(server, "save_file", path=str(ROOT / "seq-engine.figcraft")))


if __name__ == "__main__":
    with subprocess.Popen([EXE, "mcp", "--headless", "--automation-read-root", str(ROOT),
                           "--automation-write-root", str(ROOT)], stdin=subprocess.PIPE,
                          stdout=subprocess.PIPE, text=True, encoding="utf-8") as server:
        try:
            build(server)
        finally:
            server.stdin.close()
