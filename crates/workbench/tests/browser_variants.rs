use genomeplus_workbench::{
    browser, formats,
    variants::{self, VariantFilter},
};
use std::path::PathBuf;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}

#[test]
fn coordinate_conversions_preserve_1based_and_0based_semantics() {
    assert_eq!(formats::vcf_1based_to_bed_0based(10, 1).unwrap(), (9, 10));
    assert_eq!(
        formats::bed_0based_to_1based_inclusive(9, 10).unwrap(),
        (10, 10)
    );
    assert!(formats::vcf_1based_to_bed_0based(0, 1).is_err());
    assert!(formats::bed_0based_to_1based_inclusive(10, 10).is_err());
}

#[test]
fn fasta_and_bam_tracks_match_samtools_golden_values() {
    let root = repo_root();
    let hg_dir = root.join("output/hg002-region-verified");
    let fa = hg_dir.join("chr20.fa");
    let fai = hg_dir.join("chr20.fa.fai");
    let bam = hg_dir.join("aligned.bam");
    let bai = hg_dir.join("aligned.bam.bai");
    let bed = hg_dir.join("region.confident.bed");
    let vcf = hg_dir.join("calls.vcf.gz");
    let tbi = hg_dir.join("calls.vcf.gz.tbi");

    let seq = formats::fetch_fasta_region(&fa, &fai, "chr20", 10_100_001, 10_100_030).unwrap();
    assert_eq!(seq, "TGAACTCCACCAAAGTTAGAAAATTTTGCT");

    let tracks = browser::query_tracks(
        "chr20:10100001-10105000",
        Some(&fa),
        Some(&fai),
        Some(&bam),
        Some(&bai),
        Some(&bed),
        Some(&vcf),
        Some(&tbi),
    )
    .unwrap();

    assert_eq!(tracks.bed_start_0based, 10_100_000);
    assert_eq!(tracks.bed_end_0based, 10_105_000);

    let bam_track = tracks.bam_track.expect("BAM track");
    assert_eq!(bam_track.qualifying_reads, 2138);
    assert!(
        (bam_track.mean_depth - 61.854).abs() < 1e-6,
        "mean_depth={}",
        bam_track.mean_depth
    );
    assert_eq!(bam_track.max_depth, 93);
    assert!((bam_track.bases_covered_ge_10x_fraction - 1.0).abs() < 1e-6);

    let bed_track = tracks.bed_track.expect("BED track");
    assert!(bed_track.covered_bases_in_window > 0);
    assert!(!tracks.vcf_track.expect("VCF track").is_empty());
}

#[test]
fn variants_reference_check_and_csv_roundtrip() {
    let root = repo_root();
    let hg_dir = root.join("output/hg002-region-verified");
    let page = variants::query_filtered(
        &hg_dir.join("calls.vcf.gz"),
        &hg_dir.join("calls.vcf.gz.tbi"),
        "chr20:10100001-10200000",
        0,
        VariantFilter {
            fasta_path: Some(&hg_dir.join("chr20.fa")),
            fai_path: Some(&hg_dir.join("chr20.fa.fai")),
            ..Default::default()
        },
    )
    .unwrap();
    assert!(!page.rows.is_empty());
    assert!(page.rows.iter().all(|r| r.ref_match == Some(true)));

    let csv = variants::export_variants_csv(&page);
    let roundtrip = variants::parse_exported_variants_csv(&csv).unwrap();
    assert_eq!(roundtrip.len(), page.rows.len());
    for (orig, rt) in page.rows.iter().zip(roundtrip.iter()) {
        assert_eq!(orig.chromosome, rt.chromosome);
        assert_eq!(orig.position, rt.position);
        assert_eq!(orig.reference, rt.reference);
        assert_eq!(orig.alternate, rt.alternate);
        assert_eq!(orig.filter, rt.filter);
        assert_eq!(orig.genotype, rt.genotype);
        assert_eq!(orig.ref_match, rt.ref_match);
    }
}

#[test]
fn overlapping_bed_intervals_compute_exact_union_without_double_counting() {
    let dir = tempfile::tempdir().unwrap();
    let bed = dir.path().join("overlap.bed");
    std::fs::write(&bed, "chr20\t100\t200\tregA\nchr20\t150\t250\tregB\n").unwrap();
    let res = browser::query_tracks(
        "chr20:1-300",
        None,
        None,
        None,
        None,
        Some(&bed),
        None,
        None,
    )
    .unwrap();
    let bed_track = res.bed_track.expect("BED track");
    assert_eq!(bed_track.intervals.len(), 2);
    assert_eq!(bed_track.covered_bases_in_window, 150);
}
