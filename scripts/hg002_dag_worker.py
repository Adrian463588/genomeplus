"""Run one bounded stage of the packaged HG002 benchmark under WSL."""
import os
from pathlib import Path
import resource
import signal
import subprocess
import sys
import time


def run(tool, args, output=None):
    if cancel.exists():
        raise InterruptedError()
    destination = open(output, "wb") if output else subprocess.DEVNULL
    try:
        with subprocess.Popen(
            [bin_dir / tool, *args], stdout=destination, stderr=sys.stderr,
            stdin=subprocess.DEVNULL, env=environment, start_new_session=True,
        ) as process:
            while process.poll() is None:
                if cancel.exists() or time.monotonic() >= deadline:
                    try:
                        os.killpg(process.pid, signal.SIGKILL)
                    except ProcessLookupError:
                        pass
                    raise InterruptedError()
                time.sleep(0.04)
            if process.returncode:
                raise subprocess.CalledProcessError(process.returncode, tool)
    finally:
        if output:
            destination.close()


stage, tools, output, cancel_path, alignment = sys.argv[1:]
bin_dir = Path(tools) / "usr/bin"
environment = {"PATH": "/usr/bin", "LC_ALL": "C", "LD_LIBRARY_PATH": str(Path(tools) / "usr/lib/x86_64-linux-gnu")}
cancel = Path(cancel_path)
deadline = time.monotonic() + 120
resource.setrlimit(resource.RLIMIT_FSIZE, (256 * 1024**2, 256 * 1024**2))
resource.setrlimit(resource.RLIMIT_AS, (2 * 1024**3, 2 * 1024**3))
output = Path(output)
reference = "chr20.fa"

if stage == "align":
    run("minimap2", ["-ax", "sr", "-t", "2", "-R", r"@RG\tID:HG002\tSM:HG002",
                    reference, "reads_1.fq.gz", "reads_2.fq.gz"], "aligned.sam")
    bam = output / "hg002-aligned.bam"
    run("samtools", ["sort", "-@", "2", "-o", bam, "aligned.sam"])
    run("samtools", ["index", bam])
    run("samtools", ["idxstats", bam], output / "alignment.tsv")
elif stage == "call":
    run("samtools", ["faidx", reference])
    run("bcftools", ["mpileup", "-Ou", "-r", "chr20:10100001-10200000", "-a", "FORMAT/DP",
                     "-f", reference, alignment], "pileup.bcf")
    run("bcftools", ["call", "--ploidy", "2", "-m", "-v", "-Ou", "pileup.bcf"], "called.bcf")
    run("bcftools", ["norm", "-f", reference, "-m", "-both", "-Ou", "called.bcf"], "normalized.bcf")
    vcf = output / "hg002-called.vcf.gz"
    run("bcftools", ["view", "-T", "region.confident.bed", "-i", "QUAL >= 30 && FMT/DP >= 10",
                     "-Oz", "-o", vcf, "normalized.bcf"])
    run("bcftools", ["index", "-t", vcf])
else:
    raise ValueError("Unknown HG002 stage")
