use flate2::{Compression, write::GzEncoder};
use genomeplus_workbench::{
    Error, Workspace,
    seq_engine::{
        AlignmentPreset, TrimMode, analyze_fasta, compute_kmer_frequency, detect_bwa_mem3,
        inspect_reference_index, run_bwa_mem3_align, summarize_sam, trim_fastq_to_file,
    },
};
use std::{
    collections::HashSet,
    fs,
    io::Write,
    path::Path,
    sync::{Arc, atomic::AtomicBool},
};
use tempfile::tempdir;

#[test]
fn ag2_fasta_metrics_n50_l50_and_documented_gc_denominators() {
    let dir = tempdir().expect("tempdir");
    let fa = dir.path().join("contigs.fa");
    // Lengths: 60, 30, 10 (Total = 100, with 10 'N's in c1 => canonical = 90)
    // Thresholds: 50% of 100 = 50 -> c1 (60) => L50 = 1, N50 = 60
    // 90% of 100 = 90 -> c1+c2 (90) => L90 = 2, N90 = 30
    // G+C = 30 + 20 + 0 = 50; canonical = 90 => strict GC = 50/90 = 0.5555..., total GC = 50/100 = 0.50
    let body = concat!(
        ">c1\n",
        "GGGGGGGGGG",
        "GGGGGGGGGG",
        "GGGGGGGGGG",
        "AAAAAAAAAA",
        "AAAAAAAAAA",
        "NNNNNNNNNN\n",
        ">c2\n",
        "CCCCCCCCCC",
        "CCCCCCCCCC",
        "TTTTTTTTTT\n",
        ">c3\n",
        "AAAAATTTTT\n"
    );
    fs::write(&fa, body).expect("write fa");

    let m = analyze_fasta(&fa, 20, None).expect("analyze");
    assert_eq!(m.scaffold_count, 3);
    assert_eq!(m.assembly_size, 100);
    assert_eq!(m.longest_scaffold, 60);
    assert_eq!(m.shortest_scaffold, 10);
    assert_eq!(m.n50, 60);
    assert_eq!(m.l50, 1);
    assert_eq!(m.n90, 30);
    assert_eq!(m.l90, 2);
    assert_eq!(m.large_scaffold_count, 2);
    assert_eq!(m.large_scaffold_sum_bp, 90);
    assert_eq!(m.count_n, 10);
    assert_eq!(m.canonical_bases, 90);
    assert!((m.gc_fraction_canonical.unwrap() - (50.0 / 90.0)).abs() < 1e-9);
    assert!((m.gc_fraction_total_bases.unwrap() - 0.50).abs() < 1e-9);
    assert!(m.gc_formula_note.contains("A+C+G+T"));

    // All-N scaffold gives None canonical GC rather than dividing by zero or inventing 0.0
    let all_n = dir.path().join("all_n.fa");
    fs::write(&all_n, ">c1\nNNNNNN\n").expect("write all N");
    let mn = analyze_fasta(&all_n, 500, None).expect("analyze N");
    assert!(mn.gc_fraction_canonical.is_none());
    assert_eq!(mn.gc_fraction_total_bases, Some(0.0));
}

#[test]
fn ag2_biokit_r64_published_reference_crosscheck_when_present() {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let r64_rel = manifest.join(
        "../../.research_cache/ag/R11_BioKIT/tests/sample_files/GCF_000146045.2_R64_genomic.fna",
    );
    if !r64_rel.is_file() {
        return;
    }
    let r64 = fs::canonicalize(&r64_rel).expect("canonicalize R64");
    let m = analyze_fasta(&r64, 500, None).expect("R64 fasta");
    assert_eq!(m.assembly_size, 12_157_105);
    assert_eq!(m.scaffold_count, 17);
    assert_eq!(m.l50, 6);
    assert_eq!(m.l90, 13);
    assert_eq!(m.n50, 924_431);
    assert_eq!(m.n90, 439_888);
    assert_eq!(m.longest_scaffold, 1_531_933);
    assert!((m.gc_fraction_total_bases.unwrap() - 0.3815).abs() < 1e-4);

    let sub_rel = manifest
        .join("../../.research_cache/ag/R11_BioKIT/tests/sample_files/DRR284700_1_subset.fastq");
    let exp_rel = manifest.join("../../.research_cache/ag/R11_BioKIT/tests/integration/expected/DRR284700_1_subset_trimmed.fq");
    if sub_rel.is_file() && exp_rel.is_file() {
        let sub_fq = fs::canonicalize(&sub_rel).expect("canonicalize sub fq");
        let dir = tempdir().expect("tempdir");
        let out_fq = dir.path().join("trimmed_oracle.fq");
        let tr = trim_fastq_to_file(
            &sub_fq,
            &out_fq,
            20,
            20,
            TrimMode::FirstLowQualityBase,
            None,
        )
        .expect("trim subset");
        assert_eq!(tr.reads_processed, 20);
        let got = fs::read_to_string(&out_fq)
            .expect("read got")
            .replace("\r\n", "\n");
        let exp = fs::read_to_string(&exp_rel)
            .expect("read exp")
            .replace("\r\n", "\n");
        assert_eq!(got.trim_end(), exp.trim_end());
    }
}

#[test]
fn ag2_kmer_canonical_symmetry_and_gzip_fastq_trim_invariants() {
    let dir = tempdir().expect("tempdir");
    let fa = dir.path().join("kmer.fa.gz");
    {
        let mut gz = GzEncoder::new(
            fs::File::create(&fa).expect("create"),
            Compression::default(),
        );
        gz.write_all(b">s1\nACGTNNNTCGA\n").expect("write gz");
        gz.finish().expect("finish gz");
    }
    let canon = compute_kmer_frequency(&fa, 4, true, 50, None).expect("canonical kmer");
    // ACGT revcomp == ACGT; TCGA revcomp == TCGA
    assert_eq!(canon.total_valid_kmers, 2);
    let keys: HashSet<_> = canon.entries.iter().map(|e| e.kmer.clone()).collect();
    assert!(keys.contains("ACGT"));
    assert!(keys.contains("TCGA"));

    // FASTQ trimmer: r1 keeps full 10bp (Phred I=40), r2 cuts before '!' (pos 6 => kept 6bp), r3 drops (< min_len 5)
    let fq = dir.path().join("reads.fastq");
    fs::write(
        &fq,
        concat!(
            "@r1\nACGTACGTAC\n+\nIIIIIIIIII\n",
            "@r2\nGGGGGGTTTT\n+\nIIIIII!!!!\n",
            "@r3\nAAAAATTTTT\n+\nII!!!!!!!!\n"
        ),
    )
    .expect("write fq");
    let out_fq = dir.path().join("trimmed.fastq");
    let tr =
        trim_fastq_to_file(&fq, &out_fq, 20, 5, TrimMode::FirstLowQualityBase, None).expect("trim");
    assert_eq!(tr.reads_processed, 3);
    assert_eq!(tr.reads_kept, 2);
    assert_eq!(tr.reads_removed, 1);
    assert_eq!(tr.bases_kept, 16);
    assert!((tr.mean_kept_length - 8.0).abs() < 1e-9);
    let out_text = fs::read_to_string(&out_fq).expect("read trimmed");
    assert!(!out_text.contains('!'));
    assert!(out_text.contains("@r2\nGGGGGG\n"));
}

#[test]
fn ag2_malformed_and_cancelled_cleanup_guarantees() {
    let dir = tempdir().expect("tempdir");
    let bad_fa = dir.path().join("bad.fa");
    fs::write(&bad_fa, "ACGTWITHOUTHEADER\n").expect("write");
    assert!(analyze_fasta(&bad_fa, 500, None).is_err());

    let bad_fq = dir.path().join("bad.fq");
    fs::write(&bad_fq, "@r1\nACGT\n+\nII\n").expect("write");
    let trim_out = dir.path().join("never_written.fq");
    assert!(
        trim_fastq_to_file(
            &bad_fq,
            &trim_out,
            20,
            4,
            TrimMode::FirstLowQualityBase,
            None
        )
        .is_err()
    );
    assert!(!trim_out.exists());

    let fq = dir.path().join("ok.fq");
    fs::write(&fq, "@r1\nACGT\n+\nIIII\n").expect("write");
    let cancel = Arc::new(AtomicBool::new(true));
    let cancel_out = dir.path().join("cancelled.fq");
    let err = trim_fastq_to_file(&fq, &cancel_out, 20, 2, TrimMode::TailWindow, Some(&cancel))
        .unwrap_err();
    assert!(matches!(err, Error::Cancelled));
    assert!(!cancel_out.exists());
    let leftovers: Vec<_> = fs::read_dir(dir.path())
        .unwrap()
        .filter_map(Result::ok)
        .filter(|e| e.file_name().to_string_lossy().contains(".gp-trim-"))
        .collect();
    assert!(leftovers.is_empty());
}

#[test]
fn ag2_bwa_mem3_probe_index_gate_and_sam_summary() {
    let dir = tempdir().expect("tempdir");
    let ref_fa = dir.path().join("ref.fa");
    fs::write(&ref_fa, ">chr1\nACGTACGT\n").expect("write ref");
    let idx = inspect_reference_index(&ref_fa).expect("inspect index");
    assert!(!idx.index_ready);
    assert_eq!(idx.companions.len(), 5);

    // Populate dummy companion files so index completeness becomes true
    for suf in [".bwt.2bit.64", ".pac", ".ann", ".amb", ".0123"] {
        fs::write(format!("{}{suf}", ref_fa.display()), b"idx").expect("write idx");
    }
    let idx_ready = inspect_reference_index(&ref_fa).expect("inspect ready");
    assert!(idx_ready.index_ready);

    // Honest missing binary behavior (never fabricates alignment output when absent)
    let cap = detect_bwa_mem3(dir.path());
    if !cap.available {
        let sam_out = dir.path().join("out.sam");
        let reads = dir.path().join("r.fq");
        fs::write(&reads, "@r1\nACGT\n+\nIIII\n").expect("write");
        let err = run_bwa_mem3_align(
            dir.path(),
            &ref_fa,
            &reads,
            &sam_out,
            AlignmentPreset::Default,
            2,
        )
        .unwrap_err();
        assert!(err.to_string().contains("bwa-mem3"));
    }

    // Pure-Rust SAM metrics oracle
    let sam = dir.path().join("aligned.sam");
    fs::write(
        &sam,
        concat!(
            "@HD\tVN:1.6\tSO:coordinate\n",
            "@SQ\tSN:chr1\tLN:1000\n",
            "@PG\tID:bwa-mem3\tPN:bwa-mem3\n",
            "r1\t99\tchr1\t10\t60\t4M\t=\t50\t44\tACGT\tIIII\n",
            "r2\t4\t*\t0\t0\t*\t*\t0\t0\tNNNN\t!!!!\n",
            "r3\t256\tchr1\t20\t10\t4M\t*\t0\t0\tACGT\tIIII\n"
        ),
    )
    .expect("write sam");
    let sum = summarize_sam(&sam).expect("summarize sam");
    assert_eq!(sum.total_records, 3);
    assert_eq!(sum.primary_mapped, 1);
    assert_eq!(sum.unmapped, 1);
    assert_eq!(sum.secondary, 1);
    assert_eq!(sum.proper_pair, 1);
    assert_eq!(sum.mapq_ge_20, 1);
    assert_eq!(sum.mapq_0, 1);
    assert_eq!(sum.header_sq_count, 1);
    assert!(sum.has_pg_header);
}

#[tokio::test]
async fn ag2_workspace_fasta_kmer_and_trimmed_fastq_registration() {
    let dir = tempdir().expect("tempdir");
    let ws = Workspace::open(dir.path()).await.expect("open");
    let p1 = ws.create_project("AG2 Proj").await.expect("p1");
    let p2 = ws.create_project("AG2 Other").await.expect("p2");

    let fa = dir.path().join("asm.fa");
    fs::write(&fa, ">ctg1\nACGTACGTGCGC\n>ctg2\nATAT\n").expect("write fa");
    let pf = ws
        .register_project_file(p1.id, None, None, "fasta", &fa, None)
        .await
        .expect("register fa");

    let m = ws
        .seq_analyze_fasta(p1.id, "project_file", pf.id, 10)
        .await
        .expect("seq analyze");
    assert_eq!(m.assembly_size, 16);
    assert_eq!(m.n50, 12);

    // Cross-project guard
    assert!(
        ws.seq_analyze_fasta(p2.id, "project_file", pf.id, 10)
            .await
            .is_err()
    );

    let fq = dir.path().join("raw.fastq");
    fs::write(&fq, "@read1\nACGTACGTNN\n+\nIIIIIIII!!\n").expect("write fq");
    let ds = ws.import_fastq(p1.id, &fq).await.expect("import fq");
    let trimmed = ws
        .seq_trim_fastq(
            p1.id,
            "dataset",
            ds.id,
            20,
            6,
            TrimMode::FirstLowQualityBase,
        )
        .await
        .expect("trim fq");
    assert_eq!(trimmed.report.reads_kept, 1);
    assert!(trimmed.imported_dataset_id.is_some());
    assert_eq!(ws.artifacts(p1.id).await.expect("artifacts").len(), 2);
}
