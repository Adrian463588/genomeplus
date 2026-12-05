"""Build AG3 Variant Intelligence wireframe & clean design spec via FigCraft MCP."""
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

    for idx, (mode, label) in enumerate([("light", "HGVS & VCF Explorer"), ("dark", "DeepVariant Species Guard")]):
        p = TOKENS[mode]
        on_primary = "#FFFFFF" if mode == "light" else "#20242D"
        root = f"VariantIntel / {label}"
        node(root, "frame", x=idx * 1240, y=0, width=1180, height=780, fills=[p["canvas"]],
             layout="horizontal", gap=24, padding=24)

        rail = f"{root} / GroupedSidebar"
        stack(rail, root, p["panel"], 244, 732, gap=10, padding=16)
        copy(f"{rail} / Brand", rail, "GenomePlus", p["ink"], 20, 210)
        copy(f"{rail} / Project", rail, "CURRENT: GIAB · HG002", p["muted"], 12, 210)
        for sec in ["DATA · Overview, Samples, Dataset Hub", "ANALYZE · QC, Sequence, Browser, Variants", "RESEARCH · Expression, Advanced, Breeding", "WORKFLOWS · Pipelines, Reports"]:
            box = f"{rail} / Sec / {sec[:6]}"
            stack(box, rail, p["lavender"] if sec.startswith("ANALYZE") else p["canvas"], 212, 52, gap=4, padding=10, corner=8)
            copy(f"{box} / Txt", box, sec, p["ink"], 11, 190)

        main = f"{root} / Main"
        stack(main, root, p["canvas"], 864, 732, gap=16, padding=0, corner=0)
        copy(f"{main} / Breadcrumb", main, "Analyze / Variants / Variant Intelligence", p["muted"], 13, 460)
        copy(f"{main} / Title", main, "Variants & HGVS Intelligence", p["ink"], 26, 480)
        copy(f"{main} / Sub", main, "Indexed VCF/gVCF blocks, clean-room 3'-shift HGVS validation, ClinVar join, and gated DeepVariant registry.", p["muted"], 14, 820)

        card1 = f"{main} / HGVS"
        stack(card1, main, p["panel"], 864, 210, gap=12, padding=18)
        copy(f"{card1} / H", card1, "HGVS Nomenclature Validator & 3' Normalizer", p["ink"], 17, 780)
        in_row = f"{card1} / In"
        stack(in_row, card1, p["canvas"], 820, 52, gap=12, padding=8, layout="horizontal", corner=8)
        copy(f"{in_row} / Expr", in_row, "NG_029146.1:g.6494delG  ->  Normalized: NG_029146.1:g.6496del (+2bp 3'-shift)", p["ink"], 13, 560)
        btn = f"{in_row} / B"
        stack(btn, in_row, p["primary"], 210, 36, gap=4, padding=8, layout="horizontal", corner=8)
        copy(f"{btn} / L", btn, "Validate & 3'-Shift", on_primary, 13, 190)
        badge = f"{card1} / Tag"
        stack(badge, card1, p["sage"], 820, 48, gap=6, padding=10, corner=8)
        copy(f"{badge} / T", badge, "VALID HGVS · Reference base verified against project FASTA (.fai)", p["ink"], 13, 780)

        card2 = f"{main} / DV"
        stack(card2, main, p["panel"], 864, 370, gap=12, padding=18)
        copy(f"{card2} / H", card2, "DeepVariant 1.10.0 Model Registry & gVCF Reference Block Summary", p["ink"], 17, 780)
        if mode == "light":
            for r_i, (txt, bg) in enumerate([
                ("WGS (Homo sapiens) · Published HG003 SNP F1 0.9961 / INDEL F1 0.9960", p["blue"]),
                ("gVCF sample.g.vcf · 1 variant · 2 <*> ref blocks (20 bp span) · Mean GQ 43.5", p["sage"]),
            ]):
                r = f"{card2} / R{r_i}"
                stack(r, card2, bg, 820, 56, gap=8, padding=12, layout="horizontal", corner=8)
                copy(f"{r} / T", r, txt, p["ink"], 13, 780)
        else:
            w = f"{card2} / Guard"
            stack(w, card2, p["peach"], 820, 88, gap=6, padding=14, corner=8)
            copy(f"{w} / T", w, "E_SPECIES_MODEL_UNSUPPORTED: Built-in DeepVariant model 'WGS' supports Homo sapiens only; 'Coffea arabica' requires explicit custom checkpoint.", p["ink"], 13, 790)

    tool(server, "batch", label="GenomePlus AG3 Variant Intelligence", commands=commands)
    print(tool(server, "save_file", path=str(ROOT / "variant-intel.figcraft")))


if __name__ == "__main__":
    with subprocess.Popen([EXE, "mcp", "--headless", "--automation-read-root", str(ROOT),
                           "--automation-write-root", str(ROOT)], stdin=subprocess.PIPE,
                          stdout=subprocess.PIPE, text=True, encoding="utf-8") as server:
        try:
            build(server)
        finally:
            server.stdin.close()
