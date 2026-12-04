"""Exercise the packaged Windows application through its native picker and WebView2."""
import argparse
import json
import os
from pathlib import Path
import socket
import subprocess
import time
from urllib.error import URLError
from urllib.request import urlopen

from playwright.sync_api import expect, sync_playwright
import win32con
import win32gui
import win32process


def eventually(operation, seconds=25):
    deadline = time.monotonic() + seconds
    while time.monotonic() < deadline:
        value = operation()
        if value:
            return value
        time.sleep(.15)
    raise RuntimeError("Timed out waiting for " + operation.__name__)


def picker(process, file):
    def locate_dialog():
        matches = []

        def visit(handle, _):
            if (win32gui.IsWindowVisible(handle)
                    and win32process.GetWindowThreadProcessId(handle)[1] == process.pid
                    and win32gui.GetClassName(handle) == "#32770"):
                matches.append(handle)
            return True

        win32gui.EnumWindows(visit, None)
        for handle in matches:
            editors = []

            def edit(control, _):
                if win32gui.GetClassName(control) == "Edit" and win32gui.IsWindowVisible(control):
                    editors.append(control)
                return True

            win32gui.EnumChildWindows(handle, edit, None)
            if editors and win32gui.GetDlgItem(handle, 1):
                return handle, editors[-1]
        return None

    handle, editor = eventually(locate_dialog)
    win32gui.SendMessage(editor, win32con.WM_SETTEXT, 0, str(file))
    win32gui.PostMessage(handle, win32con.WM_COMMAND, 1, win32gui.GetDlgItem(handle, 1))
    eventually(lambda: not win32gui.IsWindow(handle) or not win32gui.IsWindowVisible(handle))


def launch(exe, chromium):
    with socket.socket() as listener:
        listener.bind(("127.0.0.1", 0))
        port = listener.getsockname()[1]
    env = dict(os.environ, WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=f"--remote-debugging-port={port}")
    process = subprocess.Popen([str(exe)], env=env)
    endpoint = f"http://127.0.0.1:{port}"

    def ready():
        if process.poll() is not None:
            raise RuntimeError(f"Native GenomePlus exited {process.returncode}")
        try:
            with urlopen(endpoint + "/json/version", timeout=1) as response:
                return response.status == 200
        except (OSError, URLError):
            return False

    try:
        eventually(ready)
        browser = chromium.connect_over_cdp(endpoint)
        page = browser.contexts[0].pages[0]
        return process, browser, page
    except BaseException:
        stop(process)
        raise


def stop(process):
    if process.poll() is None:
        process.terminate()
    process.wait(timeout=10)


def smoke(exe, dataset, evidence, preserved_project):
    errors = []
    project = f"Galaxy D01 validation {time.strftime('%Y%m%d-%H%M%S')}"
    with sync_playwright() as playwright:
        process, browser, page = launch(exe, playwright.chromium)
        page.on("pageerror", lambda error: errors.append(str(error)))
        try:
            expect(page.get_by_role("heading", name="Quality control", exact=True)).to_be_visible()
            if preserved_project:
                expect(page.get_by_role("button", name=preserved_project, exact=True)).to_be_visible()
            page.get_by_role("button", name="New project", exact=True).click()
            page.get_by_label("Project name", exact=True).fill(project)
            page.get_by_role("button", name="Save project", exact=True).click()
            expect(page.get_by_role("button", name=project, exact=True)).to_be_visible()
            page.get_by_role("button", name="Import FASTQ", exact=True).click()
            picker(process, dataset)
            expect(page.get_by_text(dataset.name, exact=True).first).to_be_visible(timeout=20_000)
            page.get_by_role("button", name="Run QC", exact=True).click()
            result = page.get_by_role("region", name="Quality control result")
            expect(result.get_by_text("812", exact=True)).to_be_visible(timeout=20_000)
            expect(result.get_by_text("240,352", exact=True)).to_be_visible()
            expect(result.get_by_text("44.43%", exact=True)).to_be_visible()
            expect(result.get_by_text("27.68", exact=True)).to_be_visible()
            result.get_by_role("button", name="Export report").click()
            destination = evidence / f"{project.rsplit(' ', 1)[1]}-native-export.json"
            picker(process, destination)
            expect(page.get_by_text("Report saved.", exact=True)).to_be_visible(timeout=20_000)
            exported = json.loads(destination.read_text(encoding="utf-8"))
            assert exported["metrics"]["reads"] == 812
            assert exported["input"]["sha256"] == "14ac615fdf35d4c63d4f97db4f0f19c1886d89209398a19b6a1df3919d299a21"
            for file_format, expected in [("csv", "reads,,812"), ("html", "<h1>GenomePlus QC report</h1>")]:
                result.get_by_label("Export format").select_option(file_format)
                result.get_by_role("button", name="Export report").click()
                target = destination.with_suffix("." + file_format)
                picker(process, target)
                expect(page.get_by_text("Report saved.", exact=True)).to_be_visible(timeout=20_000)
                assert expected in target.read_text(encoding="utf-8")
            result.get_by_label("Export format").select_option("json")
            page.emulate_media(color_scheme="light")
            page.screenshot(path=evidence / "native-qc-light.png", full_page=True)
            page.emulate_media(color_scheme="dark")
            page.screenshot(path=evidence / "native-qc-dark.png", full_page=True)
            for width in [320, 375, 768, 1024, 1440]:
                page.set_viewport_size({"width": width, "height": 900})
                dimensions = page.evaluate("""() => ({
                    layout: document.documentElement.clientWidth,
                    scroll: document.documentElement.scrollWidth,
                    viewport: window.innerWidth
                })""")
                assert dimensions["scroll"] <= dimensions["layout"], (width, dimensions)
            page.set_viewport_size({"width": 1180, "height": 800})
            page.get_by_role("button", name="Find local models").click()
            expect(page.get_by_role("alert").filter(has_text="Enable Ollama local-only mode")).to_be_visible(timeout=12_000)
            variant_path = dataset.parent.parent / "D07" / "S4.vcf.gz"
            page.get_by_role("button", name="Variants", exact=True).click()
            page.get_by_role("button", name="Choose VCF and index").click()
            picker(process, variant_path)
            picker(process, variant_path.with_name(variant_path.name + ".tbi"))
            page.get_by_label("Region (one-based, inclusive)").fill("chr6:151944357-151944400")
            page.get_by_role("button", name="Query region").click()
            expect(page.get_by_role("table", name="Indexed source calls").get_by_role("row")).to_have_count(5)
            page.screenshot(path=evidence / "native-variants-dark.png", full_page=True)
            page.get_by_label("PASS calls only").check()
            page.get_by_role("button", name="Query region").click()
            expect(page.get_by_text("No calls match this interval and filter.")).to_be_visible()
            assert not errors, errors
        finally:
            browser.close()
            stop(process)
        process, browser, page = launch(exe, playwright.chromium)
        try:
            page.get_by_role("button", name=project, exact=True).click()
            expect(page.get_by_role("region", name="Quality control result").get_by_text("812", exact=True)).to_be_visible()
        finally:
            browser.close()
            stop(process)
    for extension in ["json", "csv", "html"]:
        destination.with_suffix("." + extension).replace(evidence / f"native-qc-export.{extension}")
    print(json.dumps({"project": project, "native_import": "PASS", "qc": "PASS", "export_formats": ["json", "csv", "html"],
                      "preserved_project": preserved_project,
                      "indexed_variants": "PASS",
                      "restart": "PASS", "viewport_widths": [320, 375, 768, 1024, 1440],
                      "ollama_cloud_guard": "PASS", "page_errors": errors}, indent=2))


args = argparse.ArgumentParser(description=__doc__)
args.add_argument("exe", type=Path)
args.add_argument("dataset", type=Path)
args.add_argument("evidence", type=Path)
args.add_argument("--preserved-project")
values = args.parse_args()
values.evidence.mkdir(parents=True, exist_ok=True)
smoke(values.exe.resolve(strict=True), values.dataset.resolve(strict=True), values.evidence.resolve(), values.preserved_project)
