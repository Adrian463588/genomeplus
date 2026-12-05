"""Build Dataset Hub wireframe & clean design spec via FigCraft MCP."""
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

    def stack(alias, parent, color, width, height, gap=14, padding=20, layout="vertical", corner=12):
        node(alias, "frame", parent, width=width, height=height, fills=[color],
             layout=layout, gap=gap, padding=padding, cornerRadius=corner)

    for idx, (mode, label) in enumerate([("light", "Verified Releases"), ("dark", "Tamper & Empty Guard")]):
        p = TOKENS[mode]
        root = f"DatasetHub / {label}"
        node(root, "frame", x=idx * 1240, y=0, width=1180, height=760, fills=[p["canvas"]],
             layout="horizontal", gap=24, padding=24)

        rail = f"{root} / GroupedSidebar"
        stack(rail, root, p["panel"], 244, 712, gap=10, padding=16)
        copy(f"{rail} / Brand", rail, "GenomePlus", p["ink"], 20, 210)
        copy(f"{rail} / Project", rail, "CURRENT: GIAB · chr20", p["muted"], 12, 210)
        for sec in ["DATA · Overview, Samples, Dataset Hub", "ANALYZE · QC, Browser, Variants", "RESEARCH · Expression, Advanced, Breeding", "WORKFLOWS · Pipelines, Reports"]:
            box = f"{rail} / Sec / {sec[:6]}"
            stack(box, rail, p["lavender"] if sec.startswith("DATA") else p["canvas"], 212, 48, gap=4, padding=10, corner=8)
            copy(f"{box} / Txt", box, sec, p["ink"], 12, 190)

        main = f"{root} / Main"
        stack(main, root, p["canvas"], 864, 712, gap=16, padding=0, corner=0)
        copy(f"{main} / Breadcrumb", main, "Data / Dataset Hub", p["muted"], 13, 400)
        copy(f"{main} / Title", main, "Dataset Hub", p["ink"], 26, 400)
        copy(f"{main} / Sub", main, "Offline-locked genomic dataset registry with SHA-256 verification and provenance.", p["muted"], 14, 780)

        card1 = f"{main} / Actions"
        stack(card1, main, p["panel"], 864, 172, gap=12, padding=18)
        copy(f"{card1} / H", card1, "Register dataset release or import Schema v4 manifest", p["ink"], 17, 780)
        row = f"{card1} / Row"
        stack(row, card1, p["canvas"], 820, 56, gap=12, padding=10, layout="horizontal", corner=8)
        for btn_i, (btxt, bg, fg) in enumerate([
            ("Provision offline demo", p["primary"], "#FFFFFF"),
            ("Import genome.toml / json", p["lavender"], p["ink"]),
            ("Register local dataset", p["blue"], p["ink"]),
        ]):
            b = f"{row} / B{btn_i}"
            stack(b, row, bg, 240, 38, gap=4, padding=10, layout="horizontal", corner=8)
            copy(f"{b} / L", b, btxt, fg, 13, 220)

        card2 = f"{main} / Table"
        stack(card2, main, p["panel"], 864, 412, gap=12, padding=18)
        copy(f"{card2} / H", card2, "Registered releases & SHA-256 verification", p["ink"], 17, 780)
        if mode == "light":
            for r_i, (rname, rstate, bg) in enumerate([
                ("genomeplus-offline-fixtures v2026.12.0 · 3 files · 89 KB", "VERIFIED", p["sage"]),
                ("rice-3k-chr01 v1.0.2 · CC0-1.0 · Lock exported", "VERIFIED", p["sage"]),
            ]):
                r = f"{card2} / R{r_i}"
                stack(r, card2, bg, 820, 62, gap=8, padding=12, layout="horizontal", corner=8)
                copy(f"{r} / Txt", r, f"{rname}  [{rstate}]", p["ink"], 14, 780)
        else:
            r = f"{card2} / Alert"
            stack(r, card2, p["peach"], 820, 88, gap=6, padding=14, corner=8)
            copy(f"{r} / Txt", r, "TAMPERED DETECTED: Sha256 mismatch on cached blob (expected a4f1... != observed 9e02...). Export blocked.", p["ink"], 14, 780)

    tool(server, "batch", label="GenomePlus AG1 Dataset Hub", commands=commands)
    print(tool(server, "save_file", path=str(ROOT / "dataset-hub.figcraft")))


if __name__ == "__main__":
    with subprocess.Popen([EXE, "mcp", "--headless", "--automation-read-root", str(ROOT),
                           "--automation-write-root", str(ROOT)], stdin=subprocess.PIPE,
                          stdout=subprocess.PIPE, text=True, encoding="utf-8") as server:
        try:
            build(server)
        finally:
            server.stdin.close()
