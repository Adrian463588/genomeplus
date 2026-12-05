# Candidate dataset plan — not downloaded
| Area | Candidate source | Gate |
|---|---|---|
| QC/alignment | existing D01 public subset, https://www.ncbi.nlm.nih.gov/sra | accession, paired read checks, reference match |
| Variants | https://www.nist.gov/programs-projects/genome-bottle | HG002 matching assembly/truth/confidence BED and independent reads |
| Genotype/phenotype | existing approved PB public subsets | taxon, units, consent and redistribution |
| Single-cell | https://www.10xgenomics.com/datasets | small public PBMC matrix, license and metadata |
| Regulatory | https://www.encodeproject.org/ | chromosome/group split, matched negatives, assembly |
| Orthology/trees | upstream published test fixtures; https://www.orthodb.org/ | exact release, terms, taxonomy |

Resolve exact accession, URL, license, byte size, SHA-256, reference, expected checks and download date before UAT. Never fabricate checksum. Use tiny synthetic fixtures only for unit tests, prominently labeled. Do not redistribute restricted records.
