"""Build AG6 Comparative Genomics wireframe via FigCraft MCP."""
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

    for idx, (mode, label) in enumerate([("light", "Orthosnap Subgroups & SHAs"), ("dark", "HMMER Guard & Paralogs")]):
        p = TOKENS[mode]
        on_primary = "#FFFFFF" if mode == "light" else "#20242D"
        root = f"Comparative / {label}"
        node(root, "frame", x=idx * 1240, y=0, width=1180, height=780, fills=[p["canvas"]],
             layout="horizontal", gap=24, padding=24)

        rail = f"{root} / GroupedSidebar"
        stack(rail, root, p["panel"], 244, 732, gap=10, padding=16)
        copy(f"{rail} / Brand", rail, "GenomePlus", p["ink"], 20, 210)
        copy(f"{rail} / Project", rail, "CURRENT: Aspergillus OG5", p["muted"], 12, 210)
        for sec in ["DATA · Overview, Samples, Hub", "ANALYZE · QC, Sequence, Browser, Variants", "RESEARCH · Expression, Advanced, Breeding, Cohort, Comparative", "WORKFLOWS · Workflows, Reports"]:
            box = f"{rail} / Sec / {sec[:6]}"
            stack(box, rail, p["lavender"] if sec.startswith("RESEARCH") else p["canvas"], 212, 54, gap=4, padding=10, corner=8)
            copy(f"{box} / Txt", box, sec, p["ink"], 11, 190)

        main = f"{root} / Main"
        stack(main, root, p["canvas"], 864, 732, gap=16, padding=0, corner=0)
        copy(f"{main} / Breadcrumb", main, "Research / Comparative genomics", p["muted"], 13, 500)
        copy(f"{main} / Title", main, "Comparative Genomics", p["ink"], 26, 480)
        copy(f"{main} / Sub", main, "Orthosnap single-copy pruning, paralog ambiguity audit, Orthofisher HMMER tblout import, and sequence SHAs.", p["muted"], 14, 820)

        ctrl = f"{main} / Ctrl"
        stack(ctrl, main, p["panel"], 864, 140, gap=12, padding=18)
        copy(f"{ctrl} / H", ctrl, "Newick Gene Tree + FASTA / HMMER tblout", p["ink"], 16, 780)
        row = f"{ctrl} / Row"
        stack(row, ctrl, p["canvas"], 820, 52, gap=12, padding=8, layout="horizontal", corner=8)
        for b_i, (btxt, bg, fg) in enumerate([
            ("Prune Single-Copy OGs", p["primary"], on_primary),
            ("Import HMMER tblout", p["lavender"], p["ink"]),
        ]):
            btn = f"{row} / B{b_i}"
            stack(btn, row, bg, 250, 36, gap=4, padding=8, layout="horizontal", corner=8)
            copy(f"{btn} / L", btn, btxt, fg, 13, 230)

        body = f"{main} / Body"
        stack(body, main, p["panel"], 864, 470, gap=12, padding=18)
        if mode == "light":
            copy(f"{body} / H", body, "Persisted Ortholog Groups & SHA-256 Member Provenance", p["ink"], 17, 780)
            s = f"{body} / S"
            stack(s, body, p["sage"], 820, 74, gap=6, padding=12, corner=8)
            copy(f"{s} / T", s, "orthosnap.0 · 3 single-copy taxa · sha256:4a9c... · paralog_ambiguity_count explicitly flagged", p["ink"], 13, 790)
        else:
            copy(f"{body} / H", body, "HMMER Capability Gate & Paralog Ambiguity", p["ink"], 17, 780)
            w = f"{body} / W"
            stack(w, body, p["peach"], 820, 94, gap=6, padding=14, corner=8)
            copy(f"{w} / T", w, "HMMER unavailable on Windows PATH; pre-computed --tblout import ready. Paralogous leaves tagged explicitly.", p["ink"], 13, 790)

    tool(server, "batch", label="GenomePlus AG6 Comparative Genomics", commands=commands)
    print(tool(server, "save_file", path=str(ROOT / "comparative.figcraft")))


if __name__ == "__main__":
    with subprocess.Popen([EXE, "mcp", "--headless", "--automation-read-root", str(ROOT),
                           "--automation-write-root", str(ROOT)], stdin=subprocess.PIPE,
                          stdout=subprocess.PIPE, text=True, encoding="utf-8") as server:
        try:
            build(server)
        finally:
            server.stdin.close()
