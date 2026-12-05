"""Build AG4 Cohort Genotype-Phenotype Explorer wireframe & clean design spec via FigCraft MCP."""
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

    for idx, (mode, label) in enumerate([("light", "Unit-Safe Cohort & Trios"), ("dark", "Pedigree Cycle & Missing Guard")]):
        p = TOKENS[mode]
        on_primary = "#FFFFFF" if mode == "light" else "#20242D"
        root = f"Cohort / {label}"
        node(root, "frame", x=idx * 1240, y=0, width=1180, height=780, fills=[p["canvas"]],
             layout="horizontal", gap=24, padding=24)

        rail = f"{root} / GroupedSidebar"
        stack(rail, root, p["panel"], 244, 732, gap=10, padding=16)
        copy(f"{rail} / Brand", rail, "GenomePlus", p["ink"], 20, 210)
        copy(f"{rail} / Project", rail, "CURRENT: Coffee Trio Cohort", p["muted"], 12, 210)
        for sec in ["DATA · Overview, Samples, Hub", "ANALYZE · QC, Sequence, Browser, Variants", "RESEARCH · Expression, Advanced, Breeding, Cohort", "WORKFLOWS · Workflows, Reports"]:
            box = f"{rail} / Sec / {sec[:6]}"
            stack(box, rail, p["lavender"] if sec.startswith("RESEARCH") else p["canvas"], 212, 52, gap=4, padding=10, corner=8)
            copy(f"{box} / Txt", box, sec, p["ink"], 11, 190)

        main = f"{root} / Main"
        stack(main, root, p["canvas"], 864, 732, gap=16, padding=0, corner=0)
        copy(f"{main} / Breadcrumb", main, "Research / Cohort explorer", p["muted"], 13, 460)
        copy(f"{main} / Title", main, "Cohort Genotype–Phenotype Explorer", p["ink"], 26, 520)
        copy(f"{main} / Sub", main, "GPF-adapted unit-separated trait summaries, pedigree cycle/taxon audit, and missingness-safe trio VCF queries.", p["muted"], 14, 820)

        card1 = f"{main} / FilterBar"
        stack(card1, main, p["panel"], 864, 148, gap=12, padding=18)
        copy(f"{card1} / H", card1, "Cohort facets (Species · Ploidy · Trait · VCF Trio Match)", p["ink"], 16, 780)
        row = f"{card1} / Row"
        stack(row, card1, p["canvas"], 820, 54, gap=12, padding=8, layout="horizontal", corner=8)
        for b_i, (btxt, bg, fg) in enumerate([
            ("Query Cohort Traits", p["primary"], on_primary),
            ("Audit Pedigree Cycles", p["lavender"], p["ink"]),
            ("Match VCF Trios", p["blue"], p["ink"]),
        ]):
            btn = f"{row} / B{b_i}"
            stack(btn, row, bg, 240, 38, gap=4, padding=10, layout="horizontal", corner=8)
            copy(f"{btn} / L", btn, btxt, fg, 13, 220)

        card2 = f"{main} / Results"
        stack(card2, main, p["panel"], 864, 460, gap=12, padding=18)
        if mode == "light":
            copy(f"{card2} / H", card2, "Separated (trait_name, unit) summaries & Mendelian trio transmissions", p["ink"], 17, 800)
            for r_i, (txt, bg) in enumerate([
                ("CupScore (pts) · 28 accessions · 24 observed / 4 missing (NA preserved) · Mean 85.40", p["sage"]),
                ("chr1:10 A>G  child 0/1  sire 0/0  dam 0/0  ->  DE_NOVO_CANDIDATE", p["blue"]),
                ("chr1:30 G>A  child 0/1  sire ./.  dam 0/0  ->  AMBIGUOUS_MISSING (never coerced to 0/0)", p["lavender"]),
            ]):
                r = f"{card2} / R{r_i}"
                stack(r, card2, bg, 820, 62, gap=6, padding=12, layout="horizontal", corner=8)
                copy(f"{r} / T", r, txt, p["ink"], 13, 790)
        else:
            copy(f"{card2} / H", card2, "Pedigree graph cycle & cross-species/ploidy mismatch audit", p["ink"], 17, 780)
            w = f"{card2} / W"
            stack(w, card2, p["peach"], 820, 110, gap=6, padding=14, corner=8)
            copy(f"{w} / T", w, "CYCLE DETECTED across [A, B] · PLOIDY MISMATCH: C1 (4x) x C3 (2x)", p["ink"], 13, 790)

    tool(server, "batch", label="GenomePlus AG4 Cohort Explorer", commands=commands)
    print(tool(server, "save_file", path=str(ROOT / "cohort-explorer.figcraft")))


if __name__ == "__main__":
    with subprocess.Popen([EXE, "mcp", "--headless", "--automation-read-root", str(ROOT),
                           "--automation-write-root", str(ROOT)], stdin=subprocess.PIPE,
                          stdout=subprocess.PIPE, text=True, encoding="utf-8") as server:
        try:
            build(server)
        finally:
            server.stdin.close()
