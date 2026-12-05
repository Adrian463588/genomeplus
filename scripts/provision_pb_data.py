"""
Provision real verified public Zenodo datasets for GP-PB (PB-03..PB-08):
- Apple (Malus domestica) phenology CSV (Zenodo 4912025, CC-BY-4.0)
- Mango (Mangifera indica) curated QTL & trait genetics package (Zenodo 24826295, CC-BY-4.0)
- Sheep (Ovis aries) Soay pedigree & skeletal morphology (Zenodo 5004228, CC0-1.0)
- Rice (Oryza sativa) 32TRJ DBNRRC CF vs nonCF field phenotypes (Zenodo 21775417, CC-BY-4.0)

Writes clean CSVs under gitignored `data/breeding/`, provenance ledger
`docs/evidence/pb/datasets.json`, and compact checked-in test fixtures under
`fixtures/breeding/`.
"""
import csv
import hashlib
import io
import json
import urllib.parse
import urllib.request
import xml.etree.ElementTree as ET
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
CACHE = ROOT / ".research_cache" / "downloads"
OUT_DIR = ROOT / "data" / "breeding"
FIX_DIR = ROOT / "fixtures" / "breeding"
EVIDENCE_DIR = ROOT / "docs" / "evidence" / "pb"


def sha256_bytes(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def fetch_zenodo(rec_id: str, fname: str) -> tuple[bytes, str]:
    CACHE.mkdir(parents=True, exist_ok=True)
    cached = CACHE / f"{rec_id}_{fname}"
    url = f"https://zenodo.org/api/records/{rec_id}/files/{urllib.parse.quote(fname)}/content"
    if cached.is_file():
        return cached.read_bytes(), url
    req = urllib.request.Request(url, headers={"User-Agent": "GenomePlus-Research/1.0"})
    data = urllib.request.urlopen(req, timeout=45).read()
    cached.write_bytes(data)
    return data, url


def write_csv(path: Path, header: list[str], rows: list[list[str]]) -> dict:
    buf = io.StringIO()
    w = csv.writer(buf, lineterminator="\n")
    w.writerow(header)
    w.writerows(rows)
    raw = buf.getvalue().encode("utf-8")
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(raw)
    return {"path": str(path.relative_to(ROOT)).replace("\\", "/"), "bytes": len(raw), "sha256": sha256_bytes(raw), "rows": len(rows)}


def process_apple() -> dict:
    raw, url = fetch_zenodo("4912025", "1_Apple_Pure_Pure_phenology_tidy.csv")
    text = raw.decode("utf-8-sig")
    reader = csv.DictReader(io.StringIO(text))
    varieties = {}
    pheno_rows = []
    for row in reader:
        name = (row.get("Variety") or "").strip()
        if not name:
            continue
        code = "APL-" + "".join(ch if ch.isalnum() else "_" for ch in name.upper()).strip("_")
        mat_type = (row.get("Type") or "").strip()
        year = (row.get("Year") or "").strip()
        doy = (row.get("Full_bloom_yd") or "").strip()
        if code not in varieties:
            varieties[code] = [code, name, "Malus domestica", "2", "Baltic/Pure Apple Phenology", f"Maturity:{mat_type}", "Zenodo-4912025"]
        pheno_rows.append([
            code,
            f"APPLE_{year or 'UNK'}",
            f"Year_{year}_{mat_type}",
            "full_bloom_doy",
            doy if doy else "NA",
            "day_of_year",
            row.get("Full_bloom") or "missing_date",
            "observed",
        ])
    g_info = write_csv(
        OUT_DIR / "apple_phenology_germplasm.csv",
        ["accession_code", "name", "species", "ploidy", "origin", "breeding_program", "catalog_source"],
        list(varieties.values()),
    )
    p_info = write_csv(
        OUT_DIR / "apple_phenology_phenotypes.csv",
        ["accession_code", "trial_code", "environment", "trait", "value", "unit", "provenance_note", "observation_type"],
        pheno_rows[:1200],
    )
    return {
        "id": "D-PB-APPLE",
        "species": "Malus domestica",
        "source_url": "https://zenodo.org/records/4912025",
        "file_url": url,
        "license": "CC-BY-4.0",
        "raw_sha256": sha256_bytes(raw),
        "outputs": [g_info, p_info],
    }


def process_mango() -> dict:
    raw, url = fetch_zenodo("24826295", "mango-trait-genetics-data-package.zip")
    with zipfile.ZipFile(io.BytesIO(raw)) as zf:
        s2 = zf.read("Supplementary_Data/table_source_data/Supplementary_Table_S2_Curated_records.csv").decode("utf-8", "replace")
        s4 = zf.read("Supplementary_Data/table_source_data/Supplementary_Table_S4_Trait_correlations.csv").decode("utf-8", "replace")
    ev_rows = []
    for r in csv.DictReader(io.StringIO(s2)):
        doc = (r.get("doc_id") or "").strip()
        doi = (r.get("doi") or "").strip()
        title = (r.get("title") or "").strip()
        stype = (r.get("study_type") or "").strip()
        if doc and doi:
            ev_rows.append([
                "Mangifera indica",
                "CATAS-Mi-v1",
                doc,
                stype or "curated_study",
                title[:180],
                "Literature curation (Zenodo 24826295)",
                f"n={r.get('germplasm_n') or 'reported_in_study'}",
                f"https://doi.org/{doi}" if not doi.startswith("http") else doi,
                "Curated trait-genetics meta-record; study populations differ by cultivar panel.",
            ])
    corr_rows = []
    for r in csv.DictReader(io.StringIO(s4)):
        t_a = (r.get("trait_A") or "").strip()
        t_b = (r.get("trait_B") or "").strip()
        r_val = (r.get("correlation_r") or "").strip()
        if t_a and t_b and r_val:
            corr_rows.append([
                r.get("doc_id", ""),
                t_a,
                t_b,
                r_val,
                r.get("correlation_type", ""),
                r.get("sample_size", ""),
                r.get("significance", ""),
                r.get("data_locator", ""),
            ])
    e_info = write_csv(
        OUT_DIR / "mango_trait_evidence.csv",
        ["species", "assembly", "locus", "gene_or_qtl", "effect_summary", "method", "population", "citation_url", "limitations"],
        ev_rows[:100],
    )
    c_info = write_csv(
        OUT_DIR / "mango_trait_correlations.csv",
        ["doc_id", "trait_a", "trait_b", "correlation_r", "correlation_type", "sample_size", "significance", "data_locator"],
        corr_rows,
    )
    return {
        "id": "D-PB-MANGO",
        "species": "Mangifera indica",
        "source_url": "https://zenodo.org/records/24826295",
        "file_url": url,
        "license": "CC-BY-4.0",
        "raw_sha256": sha256_bytes(raw),
        "outputs": [e_info, c_info],
    }


def process_sheep() -> dict:
    raw, url = fetch_zenodo("5004228", "skeletaldatanewpedigreedryad.txt")
    lines = raw.decode("utf-8", "replace").splitlines()
    reader = csv.DictReader(lines, delimiter="\t")
    rows = list(reader)
    all_ids = {r["ID"].strip() for r in rows if r.get("ID")}
    # Select a connected multi-generation subset of ~60 Soay sheep keeping real MUMID parentage intact
    by_mum: dict[str, list[dict]] = {}
    for r in rows:
        m = (r.get("MUMID") or "").strip()
        if m and m != "NA" and m in all_ids:
            by_mum.setdefault(m, []).append(r)
    chosen_ids: list[str] = []
    chosen_set: set[str] = set()
    # Pick founders that have children + grandchildren
    for mum, kids in sorted(by_mum.items()):
        if any(k["ID"].strip() in by_mum for k in kids):
            if mum not in chosen_set:
                chosen_ids.append(mum)
                chosen_set.add(mum)
            for k in kids:
                kid = k["ID"].strip()
                if kid not in chosen_set:
                    chosen_ids.append(kid)
                    chosen_set.add(kid)
                for gk in by_mum.get(kid, []):
                    gkid = gk["ID"].strip()
                    if gkid not in chosen_set:
                        chosen_ids.append(gkid)
                        chosen_set.add(gkid)
        if len(chosen_ids) >= 60:
            break
    row_by_id = {r["ID"].strip(): r for r in rows}
    ped_rows = []
    germ_rows = []
    pheno_rows = []
    for sid in chosen_ids:
        r = row_by_id[sid]
        mum = (r.get("MUMID") or "").strip()
        dam = mum if mum in chosen_set else ""
        sex = "male" if r.get("SEX", "").strip() == "1" else ("female" if r.get("SEX", "").strip() == "2" else "unknown")
        code = f"SOAY-{sid}"
        dam_code = f"SOAY-{dam}" if dam else ""
        ped_rows.append([code, "", dam_code, "Ovis aries", sex, f"Soay birthyear={r.get('BIRTHYEAR','')} twin={r.get('TWIN','')}"])
        germ_rows.append([code, f"Soay {sid}", "Ovis aries", "2", "St Kilda (Soay)", f"Cohort-{r.get('BIRTHYEAR','')}", "Zenodo-5004228"])
        byr = (r.get("BIRTHYEAR") or "UNK").strip()
        for trait, unit in [("Jaw", "mm"), ("Leg", "mm")]:
            val = (r.get(trait) or "").strip()
            pheno_rows.append([
                code,
                f"SOAY_COHORT_{byr}",
                f"St_Kilda_Y{byr}",
                trait.lower(),
                val if val and val != "NA" else "NA",
                unit,
                f"sex={sex}, twin={r.get('TWIN','0')}",
                "observed",
            ])
    g_info = write_csv(OUT_DIR / "sheep_soay_germplasm.csv", ["accession_code", "name", "species", "ploidy", "origin", "breeding_program", "catalog_source"], germ_rows)
    ped_info = write_csv(OUT_DIR / "sheep_soay_pedigree.csv", ["child_code", "sire_code", "dam_code", "species", "sex", "notes"], ped_rows)
    p_info = write_csv(OUT_DIR / "sheep_soay_phenotypes.csv", ["accession_code", "trial_code", "environment", "trait", "value", "unit", "provenance_note", "observation_type"], pheno_rows)
    return {
        "id": "D-PB-SHEEP",
        "species": "Ovis aries",
        "source_url": "https://zenodo.org/records/5004228",
        "file_url": url,
        "license": "CC0-1.0",
        "raw_sha256": sha256_bytes(raw),
        "outputs": [g_info, ped_info, p_info],
    }


def read_xlsx_sheet(zf: zipfile.ZipFile, ss: list[str], sheet_idx: int) -> list[list[str]]:
    sh = ET.fromstring(zf.read(f"xl/worksheets/sheet{sheet_idx}.xml"))
    out = []
    for r in sh.iter():
        if r.tag.endswith("}row"):
            vals = []
            for c in r:
                t = c.attrib.get("t")
                v_el = next((x for x in c if x.tag.endswith("}v")), None)
                is_el = next((x for x in c if x.tag.endswith("}is")), None)
                if v_el is not None and v_el.text is not None:
                    vals.append(ss[int(v_el.text)] if t == "s" else v_el.text)
                elif is_el is not None:
                    vals.append("".join(x.text or "" for x in is_el.iter() if x.tag.endswith("}t")))
                else:
                    vals.append("")
            if any(v.strip() for v in vals):
                out.append(vals)
    return out


def process_rice() -> dict:
    raw, url = fetch_zenodo("21775417", "Phenotyping_32TRJ_DBNRRC.xlsx")
    with zipfile.ZipFile(io.BytesIO(raw)) as zf:
        sst = ET.fromstring(zf.read("xl/sharedStrings.xml"))
        ss = ["".join(t.text or "" for t in si.iter() if t.tag.endswith("}t")) for si in sst.iter() if si.tag.endswith("}si")]
        sheet2 = read_xlsx_sheet(zf, ss, 2)  # morphology_harvest
        sheet6 = read_xlsx_sheet(zf, ss, 6)  # panicle
    germ: dict[str, list[str]] = {}
    phenos: list[list[str]] = []

    def add_sheet(rows: list[list[str]], traits: list[tuple[str, str]]):
        hdr = rows[0]
        idx = {h: i for i, h in enumerate(hdr)}
        for r in rows[1:]:
            if len(r) < len(hdr):
                continue
            geno = r[idx["Genotype"]].strip()
            irgc = r[idx["IRGC"]].strip()
            gsor = r[idx["GSOR_No."]].strip()
            country = r[idx["Country"]].strip()
            treat = r[idx["Treatment"]].strip()
            rep = r[idx["Rep"]].strip() or "1"
            code = f"ORYZA-{gsor}" if gsor and gsor != "NA" else f"ORYZA-{geno.replace(' ', '_')}"
            if code not in germ:
                germ[code] = [code, f"{geno} ({irgc})", "Oryza sativa", "2", country or "USDA DBNRRC", "Tropical Japonica 32TRJ", "Zenodo-21775417"]
            for col, unit in traits:
                raw_val = r[idx[col]].strip()
                try:
                    val_str = f"{float(raw_val):.4f}" if raw_val and raw_val != "NA" else "NA"
                except ValueError:
                    val_str = "NA"
                phenos.append([
                    code,
                    f"DBNRRC_2023_{treat}",
                    f"DBNRRC_{treat}",
                    f"rice_{col.lower()}",
                    val_str,
                    unit,
                    rep,
                    f"IRGC={irgc}, plot={r[idx['Plot']].strip()}",
                    "observed",
                ])

    add_sheet(sheet2, [("PltH", "cm"), ("nPTr", "count")])
    add_sheet(sheet6, [("SWPc", "g"), ("nFS", "count")])
    g_info = write_csv(OUT_DIR / "rice_dbn_germplasm.csv", ["accession_code", "name", "species", "ploidy", "origin", "breeding_program", "catalog_source"], list(germ.values()))
    p_info = write_csv(OUT_DIR / "rice_dbn_phenotypes.csv", ["accession_code", "trial_code", "environment", "trait", "value", "unit", "replicate", "provenance_note", "observation_type"], phenos[:1500])
    return {
        "id": "D-PB-RICE-PHENO",
        "species": "Oryza sativa",
        "source_url": "https://zenodo.org/records/21775417",
        "file_url": url,
        "license": "CC-BY-4.0",
        "raw_sha256": sha256_bytes(raw),
        "outputs": [g_info, p_info],
    }


def write_fixtures() -> None:
    write_csv(
        FIX_DIR / "multi_species_germplasm.csv",
        ["accession_code", "name", "species", "ploidy", "origin", "breeding_program", "catalog_source"],
        [
            ["BRAHMAN-01", "Brahman Sire A", "Bos taurus", "2", "Tropical Beef", "Bos indicus/taurus ref", "Fixture"],
            ["BELG-02", "Belgian Blue Cow B", "Bos taurus", "2", "Belgium", "Mastat muscling ref", "Fixture"],
            ["MERINO-01", "Blue Merino Ram", "Ovis aries", "2", "Australia", "Wool sheep ref", "Fixture"],
            ["WCR-GESHA", "Gesha", "Coffea arabica", "4", "Panama / Ethiopia", "WCR Catalog", "Fixture"],
            ["WCR-ROBUSTA", "Conilon Robusta", "Coffea canephora", "2", "Brazil", "WCR Catalog", "Fixture"],
            ["ORYZA-IR64", "IR64", "Oryza sativa", "2", "Philippines (IRRI)", "Indica lowland", "Fixture"],
        ],
    )
    write_csv(
        FIX_DIR / "multi_species_phenotypes.csv",
        ["accession_code", "trial_code", "environment", "trait", "value", "unit", "replicate", "provenance_note", "observation_type"],
        [
            ["BRAHMAN-01", "HERD_2025", "Pasture_North", "weaning_weight", "242.5", "kg", "1", "Scale A", "observed"],
            ["BRAHMAN-01", "HERD_2025", "Pasture_North", "docility_score", "4.0", "score_1_5", "1", "Chute obs", "observed"],
            ["BELG-02", "HERD_2025", "Pasture_North", "weaning_weight", "268.0", "kg", "1", "Scale A", "observed"],
            # docility_score deliberately missing for BELG-02 to verify PB-04 explicit Missing handling
            ["WCR-GESHA", "CQI_2024", "Boquete_1700m", "total_cup_points", "89.75", "points", "1", "Washed CQI protocol", "observed"],
        ],
    )


def main() -> int:
    EVIDENCE_DIR.mkdir(parents=True, exist_ok=True)
    datasets = [process_apple(), process_mango(), process_sheep(), process_rice()]
    write_fixtures()
    manifest = {"scope": "GP-PB real public UAT subsets", "datasets": datasets}
    (EVIDENCE_DIR / "datasets.json").write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(manifest, indent=2))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
