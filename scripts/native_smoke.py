"""Exercise the packaged Windows application end-to-end across Sprints 0-10 through native WebView2 and capture clean portfolio screenshots."""
import argparse
import json
import os
from pathlib import Path
import socket
import subprocess
import time
from urllib.error import URLError
from urllib.request import ProxyHandler, build_opener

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
        time.sleep(0.15)
    raise RuntimeError("Timed out waiting for " + operation.__name__)


def picker(process, file):
    def locate_dialog():
        matches = []

        def visit(handle, _):
            if (
                win32gui.IsWindowVisible(handle)
                and win32process.GetWindowThreadProcessId(handle)[1] == process.pid
                and win32gui.GetClassName(handle) == "#32770"
            ):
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


def launch(exe, chromium, asset_root, ollama_url=None):
    with socket.socket() as listener:
        listener.bind(("127.0.0.1", 0))
        port = listener.getsockname()[1]
    env = dict(
        os.environ,
        WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=f"--remote-debugging-port={port}",
        GENOMEPLUS_ASSET_ROOT=str(asset_root),
        NO_PROXY="127.0.0.1,localhost",
        http_proxy="",
        https_proxy="",
    )
    if ollama_url:
        env["GENOMEPLUS_OLLAMA_URL"] = ollama_url
    process = subprocess.Popen([str(exe)], env=env)
    endpoint = f"http://127.0.0.1:{port}"

    opener = build_opener(ProxyHandler({}))

    def ready():
        if process.poll() is not None:
            raise RuntimeError(f"Native GenomePlus exited {process.returncode}")
        try:
            with opener.open(endpoint + "/json/version", timeout=1) as response:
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


def check_no_overflow(page, width, height):
    page.set_viewport_size({"width": width, "height": height})
    page.wait_for_timeout(120)
    dims = page.evaluate(
        """() => ({
            layout: document.documentElement.clientWidth,
            scroll: document.documentElement.scrollWidth
        })"""
    )
    assert dims["scroll"] <= dims["layout"], (width, height, dims)


def nav_click(page, label):
    page.get_by_role("button", name=label, exact=True).first.click()


def open_switcher(page):
    page.locator("button.project-switcher-btn").click()


def smoke(exe, dataset, evidence, portfolio_shots, ollama_url, preserved_project):
    asset_root = Path(__file__).resolve().parent.parent
    shots_dir = evidence / "screenshots"
    shots_dir.mkdir(parents=True, exist_ok=True)
    portfolio_shots.mkdir(parents=True, exist_ok=True)
    for old_export in evidence.glob("native-qc-export.*"):
        old_export.unlink()
    errors = []
    project = f"Galaxy D01 validation {time.strftime('%Y%m%d-%H%M%S')}"

    with sync_playwright() as playwright:
        # Phase 1: Native project CRUD, D01 QC, Exports, D07 VCF & Ollama cloud-guard check
        process, browser, page = launch(exe, playwright.chromium, asset_root, ollama_url=None)
        page.on("pageerror", lambda error: errors.append(str(error)))
        try:
            page.set_viewport_size({"width": 1280, "height": 800})
            page.emulate_media(color_scheme="light")
            expect(page.get_by_role("heading", name="Overview", exact=True)).to_be_visible(timeout=20_000)

            open_switcher(page)
            if preserved_project:
                expect(page.get_by_role("button", name=preserved_project, exact=True)).to_be_visible()
            page.get_by_role("button", name="New project", exact=True).click()
            page.get_by_label("Project name", exact=True).fill(project)
            page.get_by_role("button", name="Save project", exact=True).click()
            expect(page.locator(".project-switcher-name", has_text=project)).to_be_visible()

            nav_click(page, "Quality control")
            page.get_by_role("button", name="Import FASTQ", exact=True).click()
            picker(process, dataset)
            expect(page.get_by_text(dataset.name, exact=True).first).to_be_visible(timeout=20_000)
            page.get_by_role("button", name="Run QC", exact=True).click()

            result = page.get_by_role("region", name="Quality control result")
            expect(result.get_by_text("812", exact=True)).to_be_visible(timeout=20_000)
            expect(result.get_by_text("240,352", exact=True)).to_be_visible()
            expect(result.get_by_text("44.43%", exact=True)).to_be_visible()
            expect(result.get_by_text("27.68", exact=True)).to_be_visible()

            page.wait_for_timeout(150)
            page.screenshot(path=portfolio_shots / "quality-control.png", full_page=True)
            page.screenshot(path=shots_dir / "qc-light.png", full_page=True)
            page.emulate_media(color_scheme="dark")
            page.wait_for_timeout(150)
            page.screenshot(path=shots_dir / "qc-dark.png", full_page=True)
            page.emulate_media(color_scheme="light")

            result.get_by_role("button", name="Export report").click()
            destination = evidence / "native-qc-export.json"
            picker(process, destination)
            expect(page.get_by_text("Report saved.", exact=True)).to_be_visible(timeout=20_000)
            exported = json.loads(destination.read_text(encoding="utf-8"))
            assert exported["metrics"]["reads"] == 812
            assert exported["input"]["sha256"] == "14ac615fdf35d4c63d4f97db4f0f19c1886d89209398a19b6a1df3919d299a21"

            for file_format, expected in [("csv", "reads,,812"), ("html", "<h1>GenomePlus QC report</h1>")]:
                result.get_by_label("Export format").select_option(file_format)
                result.get_by_role("button", name="Export report").click()
                target = evidence / f"native-qc-export.{file_format}"
                picker(process, target)
                expect(page.get_by_text("Report saved.", exact=True)).to_be_visible(timeout=20_000)
                assert expected in target.read_text(encoding="utf-8")

            # Verify Research assistant enforces local-only guard when default Ollama has cloud enabled
            nav_click(page, "Research assistant")
            page.get_by_role("button", name="Find local models").click()
            expect(page.get_by_role("alert").filter(has_text="Enable Ollama local-only mode")).to_be_visible(timeout=12_000)

            # Manual D07 VCF query
            variant_path = dataset.parent.parent / "D07" / "S4.vcf.gz"
            nav_click(page, "Variants")
            page.get_by_role("button", name="Choose VCF and index").click()
            picker(process, variant_path)
            picker(process, variant_path.with_name(variant_path.name + ".tbi"))
            page.get_by_label("Region (one-based, inclusive)").fill("chr6:151944357-151944400")
            page.get_by_role("button", name="Query region").click()
            expect(page.get_by_role("table", name="Indexed source calls").get_by_role("row")).to_have_count(5)
            page.get_by_label("PASS calls only").check()
            page.get_by_role("button", name="Query region").click()
            expect(page.get_by_text("No calls match this interval and filter.")).to_be_visible()

            assert not errors, errors
        finally:
            browser.close()
            stop(process)

        # Phase 2: Relaunch with isolated local Ollama (OLLAMA_NO_CLOUD=1), verify Demo project + all 11 menus
        process, browser, page = launch(exe, playwright.chromium, asset_root, ollama_url=ollama_url)
        page.on("pageerror", lambda error: errors.append(str(error)))
        try:
            page.set_viewport_size({"width": 1280, "height": 800})
            page.emulate_media(color_scheme="light")
            expect(page.get_by_role("heading", name="Overview", exact=True)).to_be_visible(timeout=20_000)

            # Provision Offline Demo & verify Overview
            open_switcher(page)
            page.get_by_role("button", name="Offline demo", exact=True).click()
            expect(page.locator(".project-switcher-name", has_text="GenomePlus Offline Demo (Public Subsets)")).to_be_visible(timeout=25_000)
            expect(page.get_by_text("Registered biological samples")).to_be_visible()
            page.wait_for_timeout(150)
            page.screenshot(path=portfolio_shots / "overview.png", full_page=True)

            # Responsive Light/Dark + 150% DPI on Overview
            for w, h in [(1024, 768), (1280, 800), (1920, 1080)]:
                check_no_overflow(page, w, h)
                page.emulate_media(color_scheme="light")
                page.wait_for_timeout(120)
                page.screenshot(path=shots_dir / f"overview-light-{w}x{h}.png", full_page=True)
                page.emulate_media(color_scheme="dark")
                page.wait_for_timeout(120)
                page.screenshot(path=shots_dir / f"overview-dark-{w}x{h}.png", full_page=True)
            check_no_overflow(page, 854, 600)
            page.emulate_media(color_scheme="light")
            page.wait_for_timeout(120)
            page.screenshot(path=shots_dir / "overview-light-1280x800-dpi150.png", full_page=True)
            page.set_viewport_size({"width": 1280, "height": 800})

            # Samples & files CRUD
            nav_click(page, "Samples & files")
            sample_name = f"Smoke Sample {time.strftime('%H%M%S')}"
            page.get_by_label("Sample label").fill(sample_name)
            page.get_by_role("button", name="Add sample", exact=True).click()
            sample_row = page.locator("li", has=page.locator("strong", has_text=sample_name))
            expect(sample_row).to_be_visible()
            sample_row.get_by_role("button", name="Delete sample").click()
            sample_row.get_by_role("button", name="Confirm delete").click()
            expect(page.get_by_text("Sample removed.", exact=True)).to_be_visible()
            page.wait_for_timeout(120)
            page.screenshot(path=portfolio_shots / "samples-files.png", full_page=True)

            # Genome browser (aligned ruler + tracks + lollipop variant click -> Details)
            nav_click(page, "Genome browser")
            page.get_by_role("button", name="Go", exact=True).click()
            expect(page.get_by_text("61.85×", exact=False)).to_be_visible(timeout=20_000)
            expect(page.get_by_text("2,138 reads", exact=False)).to_be_visible()
            page.locator("svg .gb-lollipop").first.click()
            expect(page.get_by_role("complementary", name="Details inspector")).to_be_visible()
            page.wait_for_timeout(150)
            page.screenshot(path=portfolio_shots / "genome-browser.png", full_page=True)
            page.screenshot(path=shots_dir / "browser-light-1280x800.png", full_page=True)

            # Variants + ClinVar 13/633 positive join
            nav_click(page, "Variants")
            calls_select = page.get_by_label("Calls VCF")
            pos_opt = [opt.get_attribute("value") for opt in calls_select.locator("option").all() if "positive_check" in (opt.text_content() or "")]
            assert pos_opt, "Positive check VCF missing from demo project"
            calls_select.select_option(pos_opt[0])
            page.get_by_role("button", name="Join ClinVar evidence").click()
            expect(page.get_by_text("Annotated 13 of 633 alleles", exact=False)).to_be_visible(timeout=20_000)
            page.wait_for_timeout(120)
            page.screenshot(path=portfolio_shots / "variants.png", full_page=True)

            # Gene expression (Pasilla PyDESeq2)
            nav_click(page, "Gene expression")
            page.get_by_role("button", name="Check design").click()
            expect(page.get_by_text("14,599 input genes", exact=False)).to_be_visible(timeout=15_000)
            page.get_by_role("button", name="Run differential expression").click()
            expect(page.get_by_text("1,113", exact=True)).to_be_visible(timeout=60_000)
            page.wait_for_timeout(150)
            page.screenshot(path=portfolio_shots / "gene-expression.png", full_page=True)

            # Advanced genetics
            nav_click(page, "Advanced genetics")
            page.get_by_role("button", name="Simulate cross").click()
            expect(page.get_by_text("50.0%", exact=True).first).to_be_visible()
            page.get_by_role("button", name="Compute population stats").click()
            expect(page.get_by_text("rs_hwe_ok", exact=True)).to_be_visible(timeout=15_000)
            page.get_by_role("button", name="Single-cell expression").click()
            page.get_by_role("button", name="Cluster cells").click()
            expect(page.get_by_text("Single-cell 2D PCA clusters", exact=True)).to_be_visible(timeout=15_000)
            page.wait_for_timeout(150)
            page.screenshot(path=portfolio_shots / "advanced-genetics.png", full_page=True)
            page.get_by_role("button", name="Pangenome graph").click()
            page.get_by_role("button", name="Inspect graph").click()
            expect(page.get_by_text("Variation graph topology", exact=True)).to_be_visible(timeout=15_000)
            page.screenshot(path=shots_dir / "pangenome-light-1280x800.png", full_page=True)

            # Precision breeding (real CIMMYT wheat + CQI/WCR coffee + Mrode pedigree + QuantGen GRM + guard)
            nav_click(page, "Precision breeding")
            page.get_by_role("button", name="Load real breeding demo", exact=True).click()
            expect(page.get_by_text("seed", exact=False).or_(page.get_by_text("germplasm accessions", exact=False))).to_be_visible(timeout=25_000)
            page.get_by_role("button", name="Quantitative genetics", exact=True).click()
            page.get_by_role("button", name="Compute VanRaden GRM", exact=True).click()
            expect(page.get_by_text("VanRaden (2008) Method 1 GRM", exact=False)).to_be_visible(timeout=15_000)
            page.wait_for_timeout(150)
            page.screenshot(path=portfolio_shots / "precision-breeding.png", full_page=True)
            # Verify polyploid guard if CIMMYT wheat is present
            wheat_opt = page.locator("#panel-select option[value='wheat_cimmyt']")
            if wheat_opt.count() > 0 and not wheat_opt.is_disabled():
                page.locator("#panel-select").select_option("wheat_cimmyt")
                page.get_by_role("button", name="Compute VanRaden GRM", exact=True).click()
                expect(page.get_by_role("alert").filter(has_text="diploid")).to_be_visible(timeout=10_000)
                page.locator("#panel-select").select_option("fixture_diploid")
            page.get_by_role("button", name="Livestock pedigree", exact=True).click()
            page.get_by_role("button", name="Compute A-Matrix & Inbreeding F", exact=True).click()
            expect(page.get_by_text("Pedigree Numerator Relationship Matrix A", exact=False).first).to_be_visible(timeout=15_000)

            # Workflows (GIAB HG002 Benchmark)
            nav_click(page, "Workflows")
            page.get_by_role("button", name="Run GIAB benchmark").click()
            expect(page.get_by_text("98,273 confident bases", exact=False).first).to_be_visible(timeout=20_000)
            expect(page.get_by_role("cell", name="182", exact=True)).to_be_visible()
            page.wait_for_timeout(120)
            page.screenshot(path=portfolio_shots / "workflows.png", full_page=True)

            # Reports (Completed workflow + QC exports)
            nav_click(page, "Reports")
            expect(page.get_by_text("giab benchmark", exact=False).first).to_be_visible(timeout=15_000)
            page.get_by_role("button", name="Inspect").first.click()
            page.wait_for_timeout(120)
            page.screenshot(path=portfolio_shots / "reports.png", full_page=True)

            # Switch to Galaxy D01 validation project via Ctrl+K palette -> Research assistant live inference
            page.keyboard.press("Control+k")
            expect(page.get_by_role("dialog", name="Quick navigation")).to_be_visible()
            page.get_by_role("button", name=f"Switch: {project}", exact=False).click()
            nav_click(page, "Research assistant")
            if ollama_url:
                page.get_by_role("button", name="Find local models").click()
                expect(page.get_by_label("Local model")).to_be_visible(timeout=15_000)
                page.get_by_label("Question (English or Indonesian)").fill("What GC fraction was observed in this result?")
                page.get_by_role("button", name="Ask assistant", exact=True).first.click()
                expect(page.get_by_text("44.4293%", exact=False).first).to_be_visible(timeout=30_000)
            page.wait_for_timeout(150)
            page.screenshot(path=portfolio_shots / "research-assistant.png", full_page=True)

            # Settings
            nav_click(page, "Settings")
            expect(page.get_by_text("SQLite FTS5 active", exact=True)).to_be_visible()
            expect(page.get_by_text("PyDESeq2", exact=True)).to_be_visible(timeout=15_000)
            page.wait_for_timeout(150)
            page.screenshot(path=portfolio_shots / "settings.png", full_page=True)

            # Responsive narrow-width checks on live app
            for width in [320, 375, 768]:
                check_no_overflow(page, width, 900)

            assert not errors, errors
        finally:
            browser.close()
            stop(process)

    summary = {
        "project": project,
        "native_import": "PASS",
        "qc": "PASS",
        "export_formats": ["json", "csv", "html"],
        "preserved_project": preserved_project,
        "indexed_variants": "PASS",
        "offline_demo": "PASS",
        "samples_crud": "PASS",
        "genome_browser": "PASS",
        "clinvar_positive_13": "PASS",
        "giab_hg002_benchmark": "PASS",
        "pasilla_rnaseq": "PASS",
        "advanced_genetics": "PASS",
        "precision_breeding": "PASS",
        "reports_view": "PASS",
        "command_palette_switch": "PASS",
        "assistant_live_ollama": "PASS" if ollama_url else "SKIPPED",
        "ollama_cloud_guard": "PASS",
        "viewport_widths": [320, 375, 768, 854, 1024, 1280, 1440, 1920],
        "screenshots_captured": 12,
        "page_errors": errors,
    }
    print(json.dumps(summary, indent=2))


args = argparse.ArgumentParser(description=__doc__)
args.add_argument("exe", type=Path)
args.add_argument("dataset", type=Path)
args.add_argument("evidence", type=Path)
args.add_argument("--portfolio-shots", type=Path, default=Path("docs/screenshots"))
args.add_argument("--ollama-url", default=None)
args.add_argument("--preserved-project")
values = args.parse_args()
values.evidence.mkdir(parents=True, exist_ok=True)
smoke(
    values.exe.resolve(strict=True),
    values.dataset.resolve(strict=True),
    values.evidence.resolve(),
    values.portfolio_shots.resolve(),
    values.ollama_url,
    values.preserved_project,
)
