# Dataset catalog and recruiter demonstration
Public source links, not bundled downloads. Verify access, license, exact assembly, consent/usage restrictions, version and SHA-256 before use or redistribution. No patient data. Download once with user approval; offline thereafter.
| ID | Dataset | Use | Source |
|---|---|---|---|
| D01 | Galaxy short-read QC tutorial (female_oral2) | Actual FASTQ QC, charts | https://training.galaxyproject.org/training-material/topics/sequence-analysis/tutorials/quality-control/tutorial.html |
| D02 | HG002 GIAB small variants | Matching reference + reads + truth VCF/BED; select small region | https://www.nist.gov/programs-projects/genome-bottle |
| D03 | HG002 compact chr20 tutorial | Candidate region-scale inputs; check exact build | https://learngenomics.dev/docs/from-reads-to-variants/setting-up/ |
| D04 | ClinVar GRCh38 VCF | Local variant evidence snapshot | https://ftp.ncbi.nlm.nih.gov/pub/clinvar/vcf_GRCh38/ |
| D05 | Pasilla Drosophila RNA-seq | Count matrix + metadata, differential expression | https://bioconductor.org/packages/release/data/experiment/html/pasilla.html |
| D06 | Galaxy Pasilla training data | Optional raw RNA-seq exercise | https://zenodo.org/records/6457007 |
| D07 | IGV test data | Browser integration candidate fixtures | https://github.com/igvteam/igv.js/tree/master/test |
| D08 | Synthetic FASTQ (included) | Exact unit-test fixture only | fixtures/demo.fastq |
## Demo preparation
Pick D01 and D02/D03 subset (e.g. tutorial's chr20 region; record exact intervals), plus D04 matching build and D05 counts. Do not download WGS for an interview by default. Target <1 GB total demo assets if feasible, measure actual size. Build manifest with file URLs, source version, license, checksum, assembly, sample, role, bytes; archive only if redistribution permitted. Ensure reference/index compatible, compare actual results to independent tool. Precompute a real result for quick browsing, label cached vs live; rerun small QC live. No internet during demo.
## 5-minute interview flow
0:00 launch installed exe, open demo; 0:30 import D01 and run QC; 1:30 inspect matching reference/VCF and actual evidence; 2:30 ask assistant “What does this QC result imply?” and inspect source IDs; 3:30 show reproducible report and GIAB benchmark (only if run); 4:30 show security/offline tests and architecture. Optional RNA-seq case after core demo. Distinguish synthetic fixtures from public data and actual measured metrics.
