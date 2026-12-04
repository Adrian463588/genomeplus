"""Build the editable GenomePlus workbench prototype through FigCraft MCP."""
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

    def copy(alias, parent, text, color, size):
        node(alias, "text", parent, text, width=500, height=size + 10,
             fontSize=size, fills=[color])

    def stack(alias, parent, color, width, height, gap=16):
        node(alias, "frame", parent, width=width, height=height, fills=[color],
             layout="vertical", gap=gap, padding=24)

    for number, (mode, state) in enumerate([("light", "Empty"), ("light", "Reading"),
                                             ("light", "Error"), ("dark", "Result"),
                                             ("light", "Variants")]):
        palette = TOKENS[mode]
        root = f"{mode.title()} / {state}"
        node(root, "frame", x=(number % 2) * 1160, y=(number // 2) * 780,
             width=1120, height=744, fills=[palette["canvas"]],
             layout="horizontal", gap=24, padding=24)
        rail, content, surface = (f"{root} / {name}" for name in ("Projects", "Main", "QC"))
        stack(rail, root, palette["panel"], 228, 696)
        copy(f"{rail} / Brand", rail, "GenomePlus", palette["ink"], 22)
        copy(f"{rail} / Local", rail, "Local research workspace", palette["muted"], 14)
        copy(f"{rail} / Heading", rail, "Projects", palette["ink"], 18)
        copy(f"{rail} / Create", rail, "New project", palette["primary"], 16)
        stack(content, root, palette["canvas"], 820, 696)
        copy(f"{content} / Title", content, "Variants" if state == "Variants" else "Quality control", palette["ink"], 32)
        description = "Query a local BGZF VCF and Tabix index." if state == "Variants" else "Inspect read quality before downstream analysis."
        copy(f"{content} / Description", content, description, palette["muted"], 16)
        stack(surface, content, palette["panel"], 768, 386)
        copy(f"{surface} / Title", surface, "Indexed variant track" if state == "Variants" else "FASTQ datasets", palette["ink"], 20)
        message = {
            "Empty": "Import a FASTQ or FASTQ.gz file to run quality control.",
            "Reading": "Reading FASTQ records. You can cancel this run.",
            "Error": "A FASTQ record is incomplete. Choose a valid file and try again.",
            "Result": "Per-base quality (Phred+33)  ·  report and provenance",
            "Variants": "Choose VCF and index  ·  Region (one-based, inclusive)",
        }[state]
        copy(f"{surface} / State", surface, message, palette["muted"], 16)
        if state == "Empty":
            button = f"{surface} / Import"
            node(button, "frame", surface, width=170, height=48, fills=[palette["primary"]],
                 layout="horizontal", padding=12, cornerRadius=8)
            copy(f"{button} / Label", button, "Import FASTQ", "#FFFFFF", 16)

    tool(server, "batch", label="GenomePlus workbench states", commands=commands)
    print(tool(server, "save_file", path=str(ROOT / "workbench.figcraft")))
    print(tool(server, "inspect_document", depth=1, fields=["name", "width", "height"]))


if __name__ == "__main__":
    with subprocess.Popen([EXE, "mcp", "--headless", "--automation-read-root", str(ROOT),
                           "--automation-write-root", str(ROOT)], stdin=subprocess.PIPE,
                          stdout=subprocess.PIPE, text=True, encoding="utf-8") as server:
        try:
            build(server)
        finally:
            server.stdin.close()
