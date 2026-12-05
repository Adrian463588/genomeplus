# Architecture delta
Extend existing modular monolith: React/Vite → typed Tauri IPC → application services → bounded worker scheduler → Rust genomics/domain modules or validated local adapters → immutable artifact store → reports and grounded assistant. SeaORM SQLite metadata (WAL, foreign keys, migrations, backup), optional local PostgreSQL tested separately. No mandatory HTTP server.

```mermaid
flowchart TD
 UI[React workbench] --> IPC[Typed Tauri commands]
 IPC --> APP[Application services]
 APP --> DB[SeaORM metadata]
 APP --> JOB[Bounded DAG scheduler]
 JOB --> CORE[Rust scientific core]
 JOB --> AD[Allowlisted local adapters]
 CORE --> ART[Immutable results]
 AD --> ART
 ART --> REP[Reports]
 ART --> AI[Local grounded assistant]
 AI --> CACHE[Verified evidence cache]
 CACHE -. explicit opt-in .-> MCP[Read-only public MCP]
```

Extend existing domain/application/genomics/storage/workers/assistant crates. Split only where justified. Use Noodles/rust-bio, serde, Rayon/Tokio, faer/sprs as evaluated candidates; pin compatible versions. Model inputs/outputs and assembly explicit. Adapter contract: probe, capabilities, validate, execute, cancel, parse, provenance. Windows Job Objects or equivalent process-tree bounds; argv allowlist, no shell; optional Linux/WSL tools gated. Atomic publish after validation; checkpoint keyed by input/reference/tool/parameter hashes. Reuse IPC commands and UI state conventions, no duplicate job system. See DATA_MODEL and API_CONTRACT.
