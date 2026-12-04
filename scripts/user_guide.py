"""Generate the offline GenomePlus user guide."""
from pathlib import Path
import sys
from reportlab.lib import colors
from reportlab.lib.pagesizes import A4
from reportlab.lib.styles import ParagraphStyle
from reportlab.platypus import PageBreak, Paragraph, SimpleDocTemplate, Spacer

ink = colors.HexColor("#263444")
purple = colors.HexColor("#514187")
muted = colors.HexColor("#526071")
style = {
    "title": ParagraphStyle("title", fontName="Helvetica-Bold", fontSize=28, leading=34, textColor=ink, spaceAfter=12),
    "heading": ParagraphStyle("heading", fontName="Helvetica-Bold", fontSize=13, leading=18, textColor=purple, spaceBefore=16, spaceAfter=4),
    "body": ParagraphStyle("body", fontName="Helvetica", fontSize=10.5, leading=16, textColor=ink, spaceAfter=7),
    "meta": ParagraphStyle("meta", fontName="Helvetica", fontSize=10, leading=14, textColor=muted, spaceAfter=12),
}
pages = [
    [
        ("meta", "GENOMEPLUS 0.1.0  /  WINDOWS PREVIEW"),
        ("title", "Users' guide"),
        ("body", "Run quality control on sequencing reads, inspect indexed variant calls, and keep a record of local research results."),
        ("heading", "Install and open"),
        ("body", "Run the x64 Windows installer with Microsoft Edge WebView2 already installed. This preview installer is unsigned. Open GenomePlus from the Start menu."),
        ("heading", "Start with the Galaxy training data"),
        ("body", "Create a project, select <b>Import FASTQ</b>, and choose <i>female_oral2.fastq-4143.gz</i> from the Galaxy FASTQE training dataset (Zenodo 3977236). Select <b>Run QC</b> and open the finished result."),
        ("body", "The reference run counted 812 reads and 240,352 bases. Mean quality was 27.68 Phred and GC was 44.43% among A, C, G and T bases. Ambiguous bases are counted separately."),
        ("heading", "Save and reopen your work"),
        ("body", "Choose JSON for complete machine-readable metrics, CSV for metric rows, or HTML for an offline view. Open <b>Read lengths and provenance</b> to see the input SHA-256, method and software version."),
        ("body", "Workspaces keep imported FASTQ bytes and completed QC results locally. If the process stops during a run, reopen the project, check the analysis history and rerun the interrupted analysis."),
    ],
    [
        ("meta", "GENOMEPLUS 0.1.0  /  RESEARCH USE ONLY"),
        ("title", "Explore and troubleshoot"),
        ("heading", "Inspect indexed variant calls"),
        ("body", "Open <b>Variants</b> in a project. Choose the BGZF VCF and its matching Tabix index. The index filename must equal the VCF filename with <font face='Courier'>.tbi</font> appended."),
        ("body", "For the referenced IGV S4 file, query <font face='Courier'>chr6:151944357-151944400</font>. Coordinates are one-based and inclusive. The source callset returned four records at three positions. The reference label comes from the file header. A separate reference check is required to validate allele compatibility."),
        ("heading", "Find evidence about a QC result"),
        ("body", "Start Ollama in local-only mode and make it available on loopback port 11434. GenomePlus lists installed local models after you select <b>Find local models</b>. It sends the selected run's summary metrics and methodology notes to the local model. Raw reads and input paths stay outside the request."),
        ("heading", "Recover from common errors"),
        ("body", "<b>FASTQ import failed.</b> Use an unwrapped four-line FASTQ with Phred+33 quality. Sequence and quality lines must have the same length."),
        ("body", "<b>Variant query failed.</b> Check that the files are the original matched pair and that the contig appears in the index."),
        ("body", "<b>Local models unavailable.</b> Verify that Ollama is running and has cloud features disabled. QC, variant viewing and reporting work independently."),
        ("heading", "Preview scope"),
        ("body", "Use this preview for local research. The engineering report records separate command-line experiments and the outstanding acceptance checks for the full project."),
    ],
]

destination = Path(sys.argv[1])
document = SimpleDocTemplate(str(destination), pagesize=A4, title="GenomePlus 0.1.0 User Guide",
                             author="GenomePlus", leftMargin=55, rightMargin=55, topMargin=58, bottomMargin=60)
story = []
for number, page in enumerate(pages):
    if number:
        story.append(PageBreak())
    story.extend(Paragraph(text, style[kind]) for kind, text in page)
    story.append(Spacer(1, 4))


def footer(canvas, document):
    canvas.setStrokeColor(colors.HexColor("#DCD6F7"))
    canvas.line(55, 45, A4[0] - 55, 45)
    canvas.setFillColor(muted)
    canvas.setFont("Helvetica", 9)
    canvas.drawString(55, 31, "GenomePlus  /  Research use only")
    canvas.drawRightString(A4[0] - 55, 31, str(document.page))


document.build(story, onFirstPage=footer, onLaterPages=footer)
