"""Provision and verify real public breeding datasets for GenomePlus GP-RFC-013-BREEDING."""
import csv
import gzip
import hashlib
import html
import json
import lzma
import os
from pathlib import Path
import re
import ssl
import struct
import urllib.request
import zipfile


def sha256_file(path: Path) -> str:
    h = hashlib.sha256()
    with open(path, "rb") as f:
        while chunk := f.read(1 << 16):
            h.update(chunk)
    return h.hexdigest()


def read_rdata(path: Path):
    """Minimal pure-Python R RDX2/RDX3 serializer reader supporting vectors, lists, and attributes."""
    data = path.read_bytes()
    if data[:2] == b"\x1f\x8b":
        data = gzip.decompress(data)
    elif data[:6] == b"\xfd7zXZ\x00":
        data = lzma.decompress(data)
    assert data[:5] in (b"RDX2\n", b"RDX3\n"), data[:12]
    pos = 5
    fmt = data[pos:pos + 2]
    pos += 2
    if fmt == b"X\n":
        ver, _wver, _rver = struct.unpack(">III", data[pos:pos + 12])
        pos += 12
        if ver >= 3:
            enc_len = struct.unpack(">I", data[pos:pos + 4])[0]
            pos += 4 + enc_len

    ref_table = []

    def u32():
        nonlocal pos
        v = struct.unpack(">I", data[pos:pos + 4])[0]
        pos += 4
        return v

    def i32():
        nonlocal pos
        v = struct.unpack(">i", data[pos:pos + 4])[0]
        pos += 4
        return v

    def read_obj():
        nonlocal pos
        flags = u32()
        sexp_type = flags & 0xFF
        has_attr = bool(flags & (1 << 9))
        has_tag = bool(flags & (1 << 10))

        if sexp_type == 255:  # REFSXP
            idx = flags >> 8
            if idx == 0:
                idx = u32()
            return ref_table[idx - 1]
        if sexp_type in (254, 253, 252, 251):  # NILVALUE / globals / missing arg
            return None
        if sexp_type == 1:  # SYMSXP
            name = read_obj()
            ref_table.append(name)
            return name
        if sexp_type == 9:  # CHARSXP
            n = i32()
            if n < 0:
                return None
            s = data[pos:pos + n].decode("utf-8", errors="replace")
            pos += n
            return s
        if sexp_type == 2:  # LISTSXP
            attr = read_obj() if has_attr else None
            tag = read_obj() if has_tag else None
            car = read_obj()
            cdr = read_obj()
            return {"_pair": True, "tag": tag, "car": car, "cdr": cdr, "attr": attr}
        if sexp_type == 10:  # LGLSXP
            n = i32()
            vals = [None if v == -2147483648 else bool(v) for v in struct.unpack(f">{n}i", data[pos:pos + 4 * n])]
            pos += 4 * n
            attr = read_obj() if has_attr else None
            return {"val": vals, "attr": attr}
        if sexp_type == 13:  # INTSXP
            n = i32()
            vals = [None if v == -2147483648 else v for v in struct.unpack(f">{n}i", data[pos:pos + 4 * n])]
            pos += 4 * n
            attr = read_obj() if has_attr else None
            return {"val": vals, "attr": attr}
        if sexp_type == 14:  # REALSXP
            n = i32()
            vals = list(struct.unpack(f">{n}d", data[pos:pos + 8 * n]))
            pos += 8 * n
            attr = read_obj() if has_attr else None
            return {"val": vals, "attr": attr}
        if sexp_type == 16:  # STRSXP
            n = i32()
            vals = [read_obj() for _ in range(n)]
            attr = read_obj() if has_attr else None
            return {"val": vals, "attr": attr}
        if sexp_type == 19:  # VECSXP
            n = i32()
            vals = [read_obj() for _ in range(n)]
            attr = read_obj() if has_attr else None
            return {"val": vals, "attr": attr}
        raise ValueError(f"Unsupported SEXP {sexp_type} flags={flags:#x} at {pos}")

    return pair_to_dict(read_obj())


def pair_to_dict(node):
    d = {}
    while isinstance(node, dict) and node.get("_pair"):
        d[node["tag"]] = node["car"]
        node = node["cdr"]
    return d


def factor_strings(col):
    attrs = pair_to_dict(col.get("attr"))
    levels = attrs.get("levels", {}).get("val", [])
    if levels:
        return ["NA" if v is None else str(levels[v - 1]) for v in col["val"]]
    return ["NA" if v is None else str(v) for v in col["val"]]


def parse_wcr_catalog(html_text: str, species: str, ploidy: int):
    """Extract coffee variety entries from rendered WCR varieties listing HTML."""
    entries = {}
    pattern = re.compile(
        r'href="https://varieties\.worldcoffeeresearch\.org/varieties/([a-z0-9-]+)"[^>]*>\s*<h3[^>]*>(.*?)</h3>(.*?)</div>',
        re.IGNORECASE | re.DOTALL,
    )
    for slug, h3_inner, tail in pattern.findall(html_text):
        name = re.sub(r"\s+", " ", html.unescape(re.sub(r"<[^>]+>", " ", h3_inner))).strip()
        summary = re.sub(r"\s+", " ", html.unescape(re.sub(r"<[^>]+>", " ", tail))).strip()
        if name and slug not in entries:
            entries[slug] = {
                "slug": slug,
                "name": name[:100],
                "species": species,
                "ploidy": ploidy,
                "summary": summary[:220],
                "url": f"https://varieties.worldcoffeeresearch.org/varieties/{slug}",
                "source": "World Coffee Research Varieties Catalog",
            }
    return [entries[k] for k in sorted(entries)]


def main():
    root = Path(__file__).resolve().parent.parent
    raw = root / "data" / "breeding" / "raw"
    out = root / "data" / "breeding"
    out.mkdir(parents=True, exist_ok=True)
    ctx = ssl.create_default_context(cafile=os.environ.get("SSL_CERT_FILE"))

    manifest = []

    # 1. Decode ped.mrode.rdata -> real Mrode (2005) beef cattle pedigree
    mrode_dict = read_rdata(raw / "ped.mrode.rdata")
    df = mrode_dict["ped.mrode"]
    names = pair_to_dict(df["attr"])["names"]["val"]
    cols = [factor_strings(c) for c in df["val"]]
    ped_out = out / "cattle_pedigree_mrode.csv"
    with open(ped_out, "w", newline="", encoding="utf-8") as f:
        w = csv.writer(f)
        w.writerow(["child_code", "sire_code", "dam_code", "species", "sex", "notes"])
        for row in zip(*cols):
            child, sire, dam = ("" if v == "0" else v for v in row)
            w.writerow([child, sire, dam, "Bos taurus", "unknown", "Mrode (2005) Linear Models pedigree benchmark"])
    manifest.append({
        "id": "D-B05-MRODE",
        "path": "data/breeding/cattle_pedigree_mrode.csv",
        "sha256": sha256_file(ped_out),
        "bytes": ped_out.stat().st_size,
        "species": "Bos taurus",
        "ploidy": 2,
        "source_url": "https://raw.githubusercontent.com/rramadeu/AGHmatrix/a6f563dcbf64/data/ped.mrode.rdata",
        "license": "Public textbook benchmark (Mrode 2005) via AGHmatrix (GPL-3.0 package)",
        "rows": len(cols[0]),
    })

    # 2. Decode wheat.RData -> CIMMYT Wheat 599 lines x 4 environments & 400-marker subset + 120-line benchmark CSVs
    wheat = read_rdata(raw / "wheat.RData")
    X = wheat["wheat.X"]
    Y = wheat["wheat.Y"]
    x_attrs = pair_to_dict(X["attr"])
    y_attrs = pair_to_dict(Y["attr"])
    n_lines, n_markers = x_attrs["dim"]["val"]
    _yn, n_envs = y_attrs["dim"]["val"]
    line_ids = y_attrs["dimnames"]["val"][0]["val"]
    env_names = y_attrs["dimnames"]["val"][1]["val"]
    marker_names = x_attrs["dimnames"]["val"][1]["val"]

    # Bounded portfolio subset: 120 real CIMMYT lines x first 400 real polymorphic DArT markers
    sub_lines = 120
    sub_markers = 400
    wheat_geno = out / "cattle_or_wheat_tmp.csv"
    wheat_geno = out / "cimmyt_wheat_genotypes_120x400.csv"
    with open(wheat_geno, "w", newline="", encoding="utf-8") as f:
        w = csv.writer(f)
        w.writerow(["accession_code"] + marker_names[:sub_markers])
        x_vals = X["val"]
        for i in range(sub_lines):
            row_vals = [int(round(x_vals[i + j * n_lines])) for j in range(sub_markers)]
            w.writerow([line_ids[i]] + row_vals)

    wheat_pheno = out / "cimmyt_wheat_phenotypes.csv"
    y_vals = Y["val"]
    with open(wheat_pheno, "w", newline="", encoding="utf-8") as f:
        w = csv.writer(f)
        w.writerow(["accession_code", "trial_code", "environment", "trait", "value", "unit", "observation_type"])
        for i in range(sub_lines):
            for e_idx in range(n_envs):
                val = y_vals[i + e_idx * n_lines]
                env = env_names[e_idx]
                w.writerow([line_ids[i], f"CIMMYT_WHEAT_ENV_{env}", f"Env_{env}", "grain_yield_std", f"{val:.6f}", "standardized_z", "observed"])

    wheat_germ = out / "cimmyt_wheat_germplasm.csv"
    with open(wheat_germ, "w", newline="", encoding="utf-8") as f:
        w = csv.writer(f)
        w.writerow(["accession_code", "name", "species", "ploidy", "origin", "breeding_program", "catalog_source"])
        for i in range(sub_lines):
            w.writerow([line_ids[i], f"CIMMYT Wheat {line_ids[i]}", "Triticum aestivum", 6, "CIMMYT International Nursery", "CIMMYT Bread Wheat", "Crossa et al. 2010 / BGLR wheat.RData"])

    for pid, p, desc, rows in [
        ("D-B02-GENO", wheat_geno, "CIMMYT Wheat 120 lines x 400 DArT markers (diploidized 0/1 scoring)", sub_lines),
        ("D-B02-PHENO", wheat_pheno, "CIMMYT Wheat grain yield across 4 environments (480 observations)", sub_lines * n_envs),
        ("D-B02-GERM", wheat_germ, "CIMMYT Wheat accession metadata (hexaploid 6x species preserved)", sub_lines),
    ]:
        manifest.append({
            "id": pid,
            "path": str(p.relative_to(root)).replace("\\", "/"),
            "sha256": sha256_file(p),
            "bytes": p.stat().st_size,
            "species": "Triticum aestivum",
            "ploidy": 6,
            "source_url": "https://raw.githubusercontent.com/gdlc/BGLR-R/cd9c8c1879b5/data/wheat.RData",
            "license": "CIMMYT public benchmark via BGLR-R (GPL-3.0 package)",
            "description": desc,
            "rows": rows,
        })

    # 3. Parse World Coffee Research Arabica + Robusta Catalog + CQI coffee trial CSVs
    wcr_arabica = parse_wcr_catalog((raw / "wcr_arabica.html").read_text(encoding="utf-8", errors="replace"), "Coffea arabica", 4)
    wcr_robusta = parse_wcr_catalog((raw / "wcr_robusta.html").read_text(encoding="utf-8", errors="replace"), "Coffea canephora", 2)
    wcr_out = out / "wcr_coffee_catalog.json"
    wcr_payload = {
        "source": "World Coffee Research Varieties Catalog",
        "arabica_url": "https://varieties.worldcoffeeresearch.org/arabica/varieties",
        "robusta_url": "https://varieties.worldcoffeeresearch.org/robusta/varieties",
        "provenance_note": "Descriptive cultivar metadata only; not genomic training data or agronomic guarantee.",
        "entries": wcr_arabica + wcr_robusta,
    }
    wcr_out.write_text(json.dumps(wcr_payload, indent=2) + "\n", encoding="utf-8")
    manifest.append({
        "id": "D-B04-WCR",
        "path": "data/breeding/wcr_coffee_catalog.json",
        "sha256": sha256_file(wcr_out),
        "bytes": wcr_out.stat().st_size,
        "species": "Coffea arabica / Coffea canephora",
        "source_url": "https://varieties.worldcoffeeresearch.org/",
        "license": "WCR public cultivar catalog metadata",
        "rows": len(wcr_payload["entries"]),
    })

    coffee_out = out / "coffee_cqi_trials.csv"
    coffee_rows = 0
    with open(coffee_out, "w", newline="", encoding="utf-8") as out_f:
        w = csv.writer(out_f)
        w.writerow(["accession_code", "species", "ploidy", "variety", "country", "region", "altitude", "aroma", "flavor", "acidity", "body", "balance", "sweetness", "total_cup_points", "observation_type"])
        for fn, sp_label, ploidy, cols_map in [
            ("arabica_data_cleaned.csv", "Coffea arabica", 4, ("Aroma", "Flavor", "Acidity", "Body", "Balance", "Sweetness")),
            ("robusta_data_cleaned.csv", "Coffea canephora", 2, ("Fragrance...Aroma", "Flavor", "Salt...Acid", "Mouthfeel", "Balance", "Bitter...Sweet")),
        ]:
            with open(raw / fn, encoding="utf-8", errors="replace") as in_f:
                reader = csv.DictReader(in_f)
                for idx, r in enumerate(reader, 1):
                    var = (r.get("Variety") or "").strip() or "Unspecified"
                    country = (r.get("Country.of.Origin") or "").strip()
                    if not country:
                        continue
                    code = f"CQI-{sp_label.split()[1][:3].upper()}-{idx:04d}"
                    w.writerow([
                        code,
                        sp_label,
                        ploidy,
                        var,
                        country,
                        (r.get("Region") or "").strip(),
                        (r.get("altitude_mean_meters") or r.get("Altitude") or "").strip(),
                        r.get(cols_map[0], ""),
                        r.get(cols_map[1], ""),
                        r.get(cols_map[2], ""),
                        r.get(cols_map[3], ""),
                        r.get(cols_map[4], ""),
                        r.get(cols_map[5], ""),
                        r.get("Total.Cup.Points", ""),
                        "observed",
                    ])
                    coffee_rows += 1
    manifest.append({
        "id": "D-B03-CQI",
        "path": "data/breeding/coffee_cqi_trials.csv",
        "sha256": sha256_file(coffee_out),
        "bytes": coffee_out.stat().st_size,
        "species": "Coffea arabica / Coffea canephora",
        "source_url": "https://github.com/jldbc/coffee-quality-database",
        "license": "Public Coffee Quality Institute review records (compiled MIT repo)",
        "rows": coffee_rows,
    })

    # 4. Extract diploid Equine SNP subset from Dryad b6d0r (Study_herd.ped / .map, CC0-1.0)
    animal_geno_out = out / "dryad_equus_diploid_genotypes.csv"
    with zipfile.ZipFile(raw / "cattle_genotypic.zip") as zf:
        map_lines = [l.strip().split() for l in zf.read("Study_herd.map").decode("utf-8", errors="replace").splitlines() if l.strip()]
        ped_lines = [l.strip().split() for l in zf.read("Study_herd.ped").decode("utf-8", errors="replace").splitlines() if l.strip()]
    n_snps = min(250, len(map_lines))
    n_anim = min(60, len(ped_lines))
    snp_names = [row[1] for row in map_lines[:n_snps]]
    with open(animal_geno_out, "w", newline="", encoding="utf-8") as f:
        w = csv.writer(f)
        w.writerow(["accession_code"] + snp_names)
        for row in ped_lines[:n_anim]:
            sample_id = row[1]
            # First pass alleles across sampled rows? Convert A/C/G/T diploid pair to 0/1/2 minor-allele dosage per marker consistently
            w.writerow([sample_id] + [f"{row[6 + 2 * j]}{row[6 + 2 * j + 1]}" for j in range(n_snps)])
    # Re-encode alleles cleanly into 0/1/2/NA dosage using column-wise observed second allele as ALT
    encoded_rows = []
    with open(animal_geno_out, encoding="utf-8") as f:
        rows_raw = list(csv.reader(f))
    header = rows_raw[0]
    alt_alleles = []
    for j in range(n_snps):
        alleles = []
        for r in rows_raw[1:]:
            pair = r[1 + j]
            for ch in pair:
                if ch in ("A", "C", "G", "T"):
                    alleles.append(ch)
        uniq = sorted(set(alleles))
        alt = uniq[1] if len(uniq) >= 2 else (uniq[0] if uniq else "A")
        alt_alleles.append(alt)
    with open(animal_geno_out, "w", newline="", encoding="utf-8") as f:
        w = csv.writer(f)
        w.writerow(header)
        for r in rows_raw[1:]:
            out_vals = [r[0]]
            for j in range(n_snps):
                pair = r[1 + j]
                if len(pair) != 2 or "0" in pair or "N" in pair:
                    out_vals.append("NA")
                else:
                    out_vals.append(str(sum(1 for ch in pair if ch == alt_alleles[j])))
            w.writerow(out_vals)
    manifest.append({
        "id": "D-B05-EQUUS",
        "path": "data/breeding/dryad_equus_diploid_genotypes.csv",
        "sha256": sha256_file(animal_geno_out),
        "bytes": animal_geno_out.stat().st_size,
        "species": "Equus caballus",
        "ploidy": 2,
        "source_url": "https://doi.org/10.5061/dryad.b6d0r",
        "license": "CC0-1.0",
        "description": f"First {n_anim} Study_herd diploid animals x first {n_snps} SNP markers coded 0/1/2/NA",
        "rows": n_anim,
    })

    # 5. Stream bounded 200-marker slice from CC0 Zenodo Rice 5842795 HapMap (no full 417 MB download)
    rice_geno_out = out / "rice_sanchez_genotypes_220x200.csv"
    rice_url = "https://zenodo.org/api/records/5842795/files/854832_SNP_220_sample_matrix_hmp.txt/content"
    req = urllib.request.Request(rice_url, headers={"User-Agent": "GenomePlus-B0"})
    hmp_lines = []
    with urllib.request.urlopen(req, context=ctx, timeout=45) as resp:
        for _ in range(205):
            raw_line = resp.readline()
            if not raw_line:
                break
            hmp_lines.append(raw_line.decode("utf-8", errors="replace").rstrip("\r\n"))
    hdr_cols = hmp_lines[0].split("\t")
    rice_samples = hdr_cols[11:]
    # Transpose HapMap (markers x samples) -> samples x markers coded 0/1/2/NA
    marker_ids = []
    dosage_cols = []
    for line in hmp_lines[1:201]:
        parts = line.split("\t")
        if len(parts) < 11 + len(rice_samples):
            continue
        alleles_decl = parts[1].split("/")
        alt = alleles_decl[1][0] if len(alleles_decl) >= 2 else alleles_decl[0][0]
        marker_ids.append(parts[0])
        col = []
        for g in parts[11:]:
            if len(g) == 2 and "N" not in g and "-" not in g:
                col.append(str(sum(1 for ch in g if ch == alt)))
            elif len(g) == 1 and g in ("A", "C", "G", "T"):
                col.append("2" if g == alt else "0")
            else:
                col.append("NA")
        dosage_cols.append(col)

    with open(rice_geno_out, "w", newline="", encoding="utf-8") as f:
        w = csv.writer(f)
        w.writerow(["accession_code"] + marker_ids)
        for s_idx, sid in enumerate(rice_samples):
            w.writerow([sid] + [dosage_cols[m_idx][s_idx] for m_idx in range(len(marker_ids))])

    manifest.append({
        "id": "D-B01-RICE",
        "path": "data/breeding/rice_sanchez_genotypes_220x200.csv",
        "sha256": sha256_file(rice_geno_out),
        "bytes": rice_geno_out.stat().st_size,
        "species": "Oryza sativa",
        "ploidy": 2,
        "source_url": "https://doi.org/10.5061/dryad.4qrfj6qbs",
        "license": "CC0-1.0",
        "description": f"{len(rice_samples)} Oryza sativa accessions x first {len(marker_ids)} HapMap SNPs streamed cleanly",
        "rows": len(rice_samples),
    })

    manifest_path = root / "docs" / "evidence" / "breeding" / "datasets.json"
    manifest_path.parent.mkdir(parents=True, exist_ok=True)
    manifest_path.write_text(json.dumps({"datasets": manifest}, indent=2) + "\n", encoding="utf-8")
    print(f"Provisioned {len(manifest)} breeding datasets -> {manifest_path}")
    for m in manifest:
        print(f"  {m['id']}: {m['rows']} rows, {m['bytes']} B, sha256={m['sha256'][:16]}...")


if __name__ == "__main__":
    main()
