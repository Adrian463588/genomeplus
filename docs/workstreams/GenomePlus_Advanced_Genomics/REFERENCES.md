# Reference engineering inventory — 2026-12-05
All 14 public GitHub landing pages opened. Scope below is documentation-level evidence; feature mapping is proposed. No source checkout, pinned SHA, license audit or upstream execution completed.

| Ref | Upstream | Sprint | Strategy | Observed public scope | Proposed GenomePlus feature | Acceptance candidate |
|---|---|---|---|---|---|---|
| R01 | [K81ta/mona](https://github.com/K81ta/mona) | AG1 | native | dataset package management | manifest, lock, integrity, offline cache | tampered file rejected; repeat resolve identical hashes |
| R02 | [google/deepvariant](https://github.com/google/deepvariant) | AG3 | adapter | neural variant calling | model registry, BAM-to-VCF/gVCF | GIAB matched truth and confidence intervals; unsupported organism blocked |
| R03 | [musharna/plant-genomics-mcp](https://github.com/musharna/plant-genomics-mcp) | AG8 | optional MCP | plant database tools | typed read-only tools, evidence cache | offline cache works; egress denied by default |
| R04 | [PxA-Labs/interpretable-regulatory-genomics](https://github.com/PxA-Labs/interpretable-regulatory-genomics) | AG8 | methodology | interpretable regulatory DNA ML | controlled evaluation, baseline, explanations | held-out chromosome/group split; leakage audit |
| R05 | [iossifovlab/gpf](https://github.com/iossifovlab/gpf) | AG4 | domain adaptation | family genotype phenotype | query and pedigree links | missing genotype not reference; project isolation |
| R06 | [fg-labs/bwa-mem3](https://github.com/fg-labs/bwa-mem3) | AG2 | adapter | short-read alignment | index lifecycle, worker limits | matched reference; compare flags and alignment metrics |
| R07 | [fulcrumgenomics/ferro-hgvs](https://github.com/fulcrumgenomics/ferro-hgvs) | AG3 | Rust dependency candidate | HGVS parsing and normalization | typed warnings and transcript reference | known examples and mismatched reference rejection |
| R08 | [briscverse/brisc](https://github.com/briscverse/brisc) | AG5 | reference adapter | single-cell toolkit | QC, sparse matrix, PCA, clusters | compare reference counts and numerical invariants |
| R09 | [GeiserX/OwnGenome](https://github.com/GeiserX/OwnGenome) | AG9 | architecture | local WGS pipeline | DAG, checkpoint, reports | interrupt resume with same hashes; no mandatory Docker |
| R10 | [cmzmasek/forester](https://github.com/cmzmasek/forester) | AG7 | domain adaptation | evolutionary tools and tree viewer | Newick/phyloXML, clades, annotation | topology roundtrip; branch lengths retained |
| R11 | [JLSteenwyk/BioKIT](https://github.com/JLSteenwyk/BioKIT) | AG2 | native incremental | sequence utilities | FASTA stats, filters, validation | exact counts and documented GC denominator |
| R12 | [JLSteenwyk/orthosnap](https://github.com/JLSteenwyk/orthosnap) | AG6 | reference adapter | single-copy ortholog extraction | tree pruning, ortholog groups | published fixtures and ambiguous paralog handling |
| R13 | [JLSteenwyk/orthofisher](https://github.com/JLSteenwyk/orthofisher) | AG6 | reference adapter | automated gene retrieval | gene evidence and search result import | thresholds and sequence provenance retained |
| R14 | [CDCgov/MicrobeTrace](https://github.com/CDCgov/MicrobeTrace) | AG7 | visualization reference | scientific network visualization | graph filters, labels, export | node/edge identity roundtrip; no causal inference |

Additional engineering references: [Spec Kit](https://github.github.io/spec-kit/), [rust-analyzer](https://rust-analyzer.github.io/book/), [HTS specifications](https://samtools.github.io/hts-specs/), [GIAB](https://www.nist.gov/programs-projects/genome-bottle), [WCAG 2.2](https://www.w3.org/TR/WCAG22/), [Tauri security](https://v2.tauri.app/security/), [MCP](https://modelcontextprotocol.io/). Verify versions and licenses at AG0; no leaderboard or latest-version claim.
