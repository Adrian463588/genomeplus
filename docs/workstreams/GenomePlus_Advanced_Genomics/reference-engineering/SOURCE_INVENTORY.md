# Source Inventory — AG0 Source-Verified
Generated directly from shallow-cloned upstream trees in `.research_cache/ag/` (gitignored).

| Ref | SHA | Repository Topology & Manifests | Stack / Target Strategy | Status |
|---|---|---|---|---|
| R01 mona | `1fca6a35ca87` | Manifests: `pyproject.toml`; Extensions: `.md:21`, `.py:21`, `.yml:4`, `noext:2` | Python (mona-biodata) | PASS |
| R02 deepvariant | `45f2627504c5` | Manifests: `BUILD`, `deeptrio/BUILD`, `deeptrio/protos/BUILD`, `deepvariant/BUILD`; Extensions: `.py:205`, `.cc:170`, `.h:98`, `.gz:66` | Python + C++ + TensorFlow/Bazel | PASS |
| R03 plant-genomics-mcp | `ec36a73a29b6` | Manifests: `pyproject.toml`; Extensions: `.json:1932`, `.py:206`, `.md:51`, `.tsv:18` | Python MCP (plant-genomics-mcp) | PASS |
| R04 interpretable-regulatory-genomics | `30e17e762a02` | Manifests: `requirements.txt`; Extensions: `.csv:158`, `.json:101`, `.py:93`, `.md:79` | Python + XGBoost/Torch/SHAP | PASS |
| R05 gpf | `53a48cdf5893` | Manifests: `core/pyproject.toml`, `environment.yml`, `federation/pyproject.toml`, `gcp_storage/pyproject.toml`; Extensions: `.py:1106`, `.ts:473`, `.html:148`, `.yaml:145` | Python Monorepo (gpf-core) | PASS |
| R06 bwa-mem3 | `522b21899595` | Manifests: `test/meth/pyproject.toml`; Extensions: `.cpp:252`, `.sh:159`, `.h:118`, `.md:83` | C++20 (bwa-mem3) | PASS |
| R07 ferro-hgvs | `a553d5ce5bfc` | Manifests: `Cargo.toml`, `fuzz/Cargo.toml`, `pyproject.toml`, `tests-soak/Cargo.toml`; Extensions: `.rs:859`, `.md:84`, `.py:66`, `.json:53` | Rust (ferro-hgvs) + PyO3 | PASS |
| R08 brisc | `557ffc0d2d65` | Manifests: `pyproject.toml`, `setup.py`; Extensions: `.py:28`, `.pyx:18`, `.rst:18`, `.md:11` | Python + Cython (brisc) | PASS |
| R09 OwnGenome | `726474076e97` | Manifests: `rust/Cargo.toml`, `rust/og/Cargo.toml`; Extensions: `noext:4781`, `.tsv:1277`, `.rs:711`, `.sh:554` | Rust 34-crate workspace (OwnGenome) | PASS |
| R10 forester | `5c75ceed179f` | Manifests: none at root; Extensions: `.java:772`, `.xml:136`, `.jpeg:114`, `.rb:89` | Java (forester) | PASS |
| R11 BioKIT | `d2bc55b128c8` | Manifests: `docs/requirements.txt`, `pyproject.toml`, `requirements.txt`, `setup.py`; Extensions: `.py:174`, `.txt:62`, `.tre:50`, `.fa:47` | Python (BioKIT) | PASS |
| R12 orthosnap | `887930877433` | Manifests: `docs/requirements.txt`, `requirements.txt`, `setup.py`; Extensions: `.fa:123`, `.tre:24`, `.py:21`, `.png:10` | Python + Biopython (orthosnap) | PASS |
| R13 orthofisher | `4028d6f78474` | Manifests: `docs/requirements.txt`, `requirements.txt`, `setup.py`; Extensions: `.hmm:57`, `.txt:27`, `.faa:24`, `.orthofisher:21` | Python + HMMER wrapper (orthofisher) | PASS |
| R14 MicrobeTrace | `72dc963e4e27` | Manifests: `package.json`; Extensions: `.ts:561`, `.csv:121`, `.md:78`, `.js:40` | Angular + TypeScript (MicrobeTrace) | PASS |
