"""Build AG9 Workflow Studio & Unified MultiQC wireframe via FigCraft MCP."""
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

    for idx, (mode, label) in enumerate([("light", "Typed DAG & Checkpoint Resume"), ("dark", "Unified MultiQC Export")]):
        p = TOKENS[mode]
        on_primary = "#FFFFFF" if mode == "light" else "#20242D"
        root = f"WorkflowStudio / {label}"
        node(root, "frame", x=idx * 1240, y=0, width=1180, height=780, fills=[p["canvas"]],
             layout="horizontal", gap=24, padding=24)

        rail = f"{root} / GroupedSidebar"
        stack(rail, root, p["panel"], 244, 732, gap=10, padding=16)
        copy(f"{rail} / Brand", rail, "GenomePlus", p["ink"], 20, 210)
        copy(f"{rail} / Project", rail, "CURRENT: DAG Pipeline v1", p["muted"], 12, 210)
        for sec in ["DATA · Overview, Samples, Hub", "ANALYZE · QC, Sequence, Browser, Variants", "RESEARCH · Expression, Advanced, Breeding, Cohort, Comparative, Evolution, SciAI", "WORKFLOWS · Workflows, Reports"]:
            box = f"{rail} / Sec / {sec[:6]}"
            stack(box, rail, p["lavender"] if sec.startswith("WORKFLOWS") else p["canvas"], 212, 54, gap=4, padding=10, corner=8)
            copy(f"{box} / Txt", box, sec, p["ink"], 11, 190)

        main = f"{root} / Main"
        stack(main, root, p["canvas"], 864, 732, gap=16, padding=0, corner=0)
        copy(f"{main} / Breadcrumb", main, "Workflows / Workflows & Reports", p["muted"], 13, 500)
        copy(f"{main} / Title", main, "Typed DAG Studio & MultiQC Reports", p["ink"], 26, 560)
        copy(f"{main} / Sub", main, "Topological cycle guard, SHA-256 checkpoint resume, descendant cancellation, and MultiQC HTML/JSON/CSV.", p["muted"], 14, 820)

        ctrl = f"{main} / Ctrl"
        stack(ctrl, main, p["panel"], 864, 140, gap=12, padding=18)
        copy(f"{ctrl} / H", ctrl, "Clean-Room OwnGenome Architecture (No Docker Required)", p["ink"], 16, 780)
        row = f"{ctrl} / Row"
        stack(row, ctrl, p["canvas"], 820, 52, gap=12, padding=8, layout="horizontal", corner=8)
        for b_i, (btxt, bg, fg) in enumerate([
            ("Execute / Resume DAG", p["primary"], on_primary),
            ("Export MultiQC Bundle", p["lavender"], p["ink"]),
        ]):
            btn = f"{row} / B{b_i}"
            stack(btn, row, bg, 250, 36, gap=4, padding=8, layout="horizontal", corner=8)
            copy(f"{btn} / L", btn, btxt, fg, 13, 230)

        body = f"{main} / Body"
        stack(body, main, p["panel"], 864, 470, gap=12, padding=18)
        if mode == "light":
            copy(f"{body} / T", body, "qc -> align -> variants -> multiqc · Checkpoint reused (reused=1) with identical SHA-256", p["ink"], 16, 800)
            note = f"{body} / Note"
            stack(note, body, p["sage"], 820, 62, gap=6, padding=14, corner=8)
            copy(f"{note} / Txt", note, "Cancellation stops transitive descendants cleanly; zero partial outputs persisted.", p["ink"], 13, 780)
        else:
            copy(f"{body} / T", body, "Unified MultiQC Summary · Consistent HTML, JSON, and CSV digests", p["ink"], 16, 780)
            warn = f"{body} / Warn"
            stack(warn, body, p["peach"], 820, 62, gap=6, padding=14, corner=8)
            copy(f"{warn} / Txt", warn, "Every checkpoint links input_digest and output_digest across HTML tables and JSON/CSV exports.", p["ink"], 13, 780)

    out_path = ROOT / "workflow-studio.figcraft"
    tool(server, "batch", label="GenomePlus AG9 Workflow Studio", commands=commands)
    print(tool(server, "save_file", path=str(out_path)))
    return out_path


def main():
    with subprocess.Popen(
        [EXE, "mcp", "--headless", "--automation-read-root", str(ROOT), "--automation-write-root", str(ROOT)],
        stdin=subprocess.PIPE, stdout=subprocess.PIPE,
        text=True, encoding="utf-8",
    ) as server:
        try:
            fig_path = build(server)
        finally:
            if server.stdin:
                server.stdin.close()
    preview = ROOT.parent / "docs" / "evidence" / "ag9" / "ui-preview.png"
    preview.parent.mkdir(parents=True, exist_ok=True)
    subprocess.run([EXE, "render", str(fig_path), "--out", str(preview)], check=True)
    print(f"Saved {fig_path} and rendered {preview}")


if __name__ == "__main__":
    main()
