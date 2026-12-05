# Upstream Reference Repositories & Licenses (B0 Audit)

Verified against live GitHub API metadata on 2026-12-05.

| Repository | Purpose in GenomePlus | Default Branch | Pinned Commit | License (GitHub SPDX) | Reuse Policy |
| --- | --- | --- | --- | --- | --- |
| [plantbreeding/BrAPI](https://github.com/plantbreeding/BrAPI) | BrAPI v2.1 Germplasm/Trials/Observations interchange schema | `brapi-V2.1` | `0a562640f44b` | `MIT` | Schema reference for clean Rust JSON serializer/deserializer |
| [MIAPPE/MIAPPE](https://github.com/MIAPPE/MIAPPE) | Minimal Information About a Plant Phenotyping Experiment metadata | `master` | `a08f91e768c1` | `CC-BY-SA-4.0` | Study/environment/trait metadata field alignment |
| [maize-genetics/tassel](https://github.com/maize-genetics/tassel) | Quantitative genetics architecture, kinship/PCA/GWAS reference semantics | `develop` | `cf5b10471d96` | `Apache-2.0` | Clean-room Rust semantics verification (no Java source copied) |
| [chrchang/plink-ng](https://github.com/chrchang/plink-ng) | Allele frequency, missingness, LD $r^2$, PCA reference definitions | `master` | `66bc5af039e0` | `GPL-3.0` (custom repo metadata `None`; GPLv3 in `COPYING`) | Behavioral & mathematical reference only — zero code copied due to GPL compatibility |
| [zaeleus/noodles](https://github.com/zaeleus/noodles) | Native Rust BGZF/VCF/Tabix sequence & index I/O | `master` | `20e88c4a436a` | `MIT` | Direct Cargo dependency (`noodles = "0.120"`) |
| [gdlc/BGLR-R](https://github.com/gdlc/BGLR-R) | CIMMYT `wheat.RData` real benchmark dataset + GBLUP reference | `master` | `cd9c8c1879b5` | `GPL-3.0` | Public benchmark dataset & mathematical reference only — clean-room Rust solver |
| [rramadeu/AGHmatrix](https://github.com/rramadeu/AGHmatrix) | Mrode (2005) pedigree & VanRaden (2008) GRM reference matrices | `master` | `a6f563dcbf64` | `GPL-3.0` (per DESCRIPTION) | Public `ped.mrode` benchmark fixture & equation reference only — zero R source copied |
| [AlphaGenes/AlphaSimR](https://cran.r-project.org/package=AlphaSimR) | Inheritance / breeding simulation concepts | `master` | `0a60280b8c9c` | Custom / MIT-style (`NOASSERTION`) | Conceptual design reference |
