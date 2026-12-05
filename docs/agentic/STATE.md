# GenomePlus Agentic Continuation State

- **Active Phase:** **Sprints 0–10 complete locally** (UI/UX wireframe overhaul, BED union fix, 33-entry KB + 40-case bilingual eval, REA binary hardening, single SHA-pinned CI workflow, portfolio `README.md` with ERD/flow/11 screenshots, staged unsigned installer). Remote GitHub creation/push/release is **BLOCKED** by sandbox TLS (`x509` proxy CA untrusted by `gh`) and expired credentials.
- **Branch / Base Commit:** `main` (`f7c0cca` on top of `1eb0821`, updated with Sprint 10 verification ledger).
- **Release Status:** `LOCAL CANDIDATE (HARDENED, UNSIGNED)` in `output/release-0.1.0/`.

## Key Sprint 10 Updates Beyond Sprints 0–9
- **UI/UX Overhaul (`apps/desktop/src/`):** Persistent collapsible sidebar, searchable `Current project` switcher popover, quiet breadcrumb, `Ctrl+K` command palette, unified Genome Browser (`Reference | region | Go | < − + >`, `Add track` picker, shared coordinate ruler, aligned FASTA/BAM/BED/VCF lollipops, collapsible `Details` inspector), dedicated `Reports` view (`reports.tsx`), PCA label spacing fix (`expression.tsx`), and username redaction (`settings.tsx`).
- **Backend Correctness & Grounding:** Fixed overlapping BED interval union double-counting in `crates/workbench/src/browser.rs`; merged curated 33-entry KB (`KB-001`–`KB-033`) at `crates/workbench/data/knowledge_base.json`; added cross-project isolation + FTS5 test (`workspace.rs`).
- **REA Hardening & DevSecOps:** Compiled release binary with `-C control-flow-guard -C link-arg=/DEBUG:NONE` and `debug = false`. Final `GenomePlus.exe` (`98ca1dfb...`): `guard_cf=enabled`, `native.pdb_path=not_observed`, `exposed=0` (`docs/evidence/security/rea-audit.md`). Replaced `.github/workflows/windows.yml` with single SHA-pinned `.github/workflows/ci.yml`, added `.node-version`, `rust-toolchain.toml`, `.github/dependabot.yml`, `THIRD_PARTY_NOTICES.md`.
- **Verification Snapshot:**
  - `cargo fmt --all -- --check`: PASS
  - `cargo clippy --workspace --all-targets --offline --locked -- -D warnings`: PASS (0 warnings)
  - `cargo test --workspace --offline --locked`: `22` passed, `0` failed (`1` ignored Ollama test); ignored test `isolated_ollama_answers_galaxy_qc` PASS (`6.54s`)
  - `cargo-audit --no-fetch`: `0` vulnerabilities (`1` unmaintained warning on transitive `chrono 0.4.45`)
  - `npm run typecheck`, `npm run build`, `npm run test:e2e`: `8/8` Playwright tests PASS
  - `scripts/eval_assistant.py` (40 held-out EN/ID cases, `OLLAMA_NO_CLOUD=1`): `gemma4:e2b` `39/40` (`100%` valid citations, p50 `736.5 ms`), `qwen2.5-coder:3b` `38/40` (`100%` valid citations, p50 `727.5 ms`)
  - `scripts/native_smoke.py`: PASS across all 11 menus (`docs/screenshots/*.png`), `Ctrl+K`, DPI `150%`, `320–1920 px`, `page_errors: []`

## External Blockers & Next Action (Run on Host Shell Outside Sandbox)
1. **GitHub CLI Publication:** `gh` fails in this sandbox with `tls: failed to verify certificate: x509: certificate signed by unknown authority` and `github-mcp-server` reports `Authentication Failed: Bad credentials`. From a normal Windows PowerShell terminal outside the sandbox:
   - Run `gh auth refresh -h github.com`
   - Run `gh repo create genomeplus --public --source=. --remote=origin --push --description "Offline-first Windows x64 genomics research workstation with local indexed tracks and citation-grounded Ollama assistant"`
   - Set topics & upload release: `gh repo edit --add-topic bioinformatics,genomics,tauri,rust,sqlite,ollama` and `gh release create v0.1.0 output\release-0.1.0\GenomePlus_0.1.0_x64-setup.exe output\release-0.1.0\SHA256SUMS.txt --title "GenomePlus v0.1.0" --notes-file RELEASE_NOTES.md --verify-tag`
2. **Optional Downstream Gates:** Provision a clean Windows 11 x64 VM for clean-install + offline packet capture, configure Authenticode signing, and optionally run R `DESeq2` cross-check.
