#!/usr/bin/env bash
# Regional small-variant concordance example. Requires explicitly provisioned Unix tools.
set -euo pipefail

if [ "$#" -ne 5 ]; then
  printf '%s\n' 'Usage: hg002_region.sh <chr20.fa.gz> <60x.bam.bai> <GIAB.vcf.gz.tbi> <confidence.bed> <new-result-directory>' >&2
  exit 2
fi
reference=$(realpath "$1")
bam_index=$(realpath "$2")
truth_index=$(realpath "$3")
confidence=$(realpath "$4")
result=$5
region=chr20:10100001-10200000
bam='https://giab.s3.amazonaws.com/data/AshkenazimTrio/HG002_NA24385_son/NIST_HiSeq_HG002_Homogeneity-10953946/NHGRI_Illumina300X_AJtrio_novoalign_bams/HG002.GRCh38.60x.1.bam'
truth='https://ftp-trace.ncbi.nlm.nih.gov/ReferenceSamples/giab/release/AshkenazimTrio/HG002_NA24385_son/v5.0q/HG002_GRCh38_v5.0q_smvar.vcf.gz'

for command in samtools minimap2 bcftools gzip python3; do command -v "$command" > /dev/null; done
mkdir "$result"
cd "$result"
{
  samtools --version | sed -n '1p'
  bcftools --version | sed -n '1p'
  minimap2 --version
} > tools.txt
gzip -dc "$reference" > chr20.fa
samtools faidx chr20.fa

# BED uses half-open intervals. Clip confidence to the chosen VCF interval before intersecting.
awk -F '\t' 'BEGIN {OFS="\t"} $1=="chr20" && $2<10200000 && $3>10100000 {
  print $1, ($2<10100000 ? 10100000 : $2), ($3>10200000 ? 10200000 : $3)
}' "$confidence" > region.confident.bed
test -s region.confident.bed

# Use indexed range reads during explicit provisioning. Mapping and calling use only local files.
samtools view -b -o selected.bam -X "$bam" "$bam_index" "$region"
samtools collate -u -O selected.bam |
  samtools fastq -1 reads_1.fq.gz -2 reads_2.fq.gz -s /dev/null -0 /dev/null -
minimap2 -ax sr -t 2 -R '@RG\tID:HG002\tSM:HG002' chr20.fa reads_1.fq.gz reads_2.fq.gz |
  samtools sort -@ 2 -o aligned.bam -
samtools index aligned.bam
samtools flagstat aligned.bam > alignment.txt
bcftools mpileup -Ou -r "$region" -a FORMAT/DP -f chr20.fa aligned.bam |
  bcftools call --ploidy 2 -m -v -Ou |
  bcftools norm -f chr20.fa -m -both -Ou |
  bcftools view -T region.confident.bed -i 'QUAL >= 30 && FMT/DP >= 10' -Oz -o calls.vcf.gz
bcftools index -t calls.vcf.gz
bcftools view -r "$region" -Ou "$truth##idx##$truth_index" |
  bcftools norm -f chr20.fa -m -both -Ou |
  bcftools view -T region.confident.bed -f PASS,. -Oz -o truth.vcf.gz
bcftools index -t truth.vcf.gz

python3 - "$region" "$reference" "$bam_index" "$truth_index" "$confidence" <<'PY'
from collections import Counter
import gzip, hashlib, json, pathlib, sys

def alleles(path):
    result = set()
    with gzip.open(path, 'rt') as vcf:
        for line in vcf:
            if line.startswith('#'):
                continue
            chrom, pos, _, ref, alt = line.split('\t', 5)[:5]
            if all(base in 'ACGT' for base in ref + alt) and (len(ref) == 1 or len(alt) == 1):
                result.add((chrom, int(pos), ref, alt))
    return result

def measurements(query, truth):
    tp = len(query & truth)
    fp = len(query - truth)
    fn = len(truth - query)
    return {'tp': tp, 'fp': fp, 'fn': fn, 'precision': tp/(tp+fp) if tp+fp else None,
            'recall': tp/(tp+fn) if tp+fn else None, 'f1': (2*tp)/(2*tp+fp+fn) if 2*tp+fp+fn else None}

query, known = alleles('calls.vcf.gz'), alleles('truth.vcf.gz')
assert query and known, 'Concordance requires real calls and truth variants.'
def digest(path):
    sha = hashlib.sha256()
    with open(path, 'rb') as f:
        while chunk := f.read(1 << 20):
            sha.update(chunk)
    return sha.hexdigest()

def select(values, snv):
    return {value for value in values if (len(value[2]) == len(value[3]) == 1) == snv}

summary = {
  'region': sys.argv[1], 'assembly': 'GRCh38 chr20', 'truth_release': 'NIST HG002 v5.0q draft',
  'method': 'Exact normalized allele concordance inside the clipped confidence BED. Complex, symbolic and MNV-only alleles excluded.',
  'limitations': ['Preselected reads and single chromosome remapping', 'Exact allele matches omit haplotype equivalence and genotype agreement'],
  'tools': pathlib.Path('tools.txt').read_text().splitlines(), 'filter': 'QUAL >= 30 and FORMAT/DP >= 10',
  'confident_bases': sum(int(end) - int(start) for _, start, end in (line.split() for line in open('region.confident.bed'))),
  'snv': measurements(select(query, True), select(known, True)),
  'indel': measurements(select(query, False), select(known, False)),
  'sha256': {pathlib.Path(p).name: digest(p) for p in sys.argv[2:] + ['selected.bam','calls.vcf.gz','truth.vcf.gz','region.confident.bed']},
}
pathlib.Path('summary.json').write_text(json.dumps(summary, indent=2) + '\n')
print(json.dumps(summary, indent=2))
PY
