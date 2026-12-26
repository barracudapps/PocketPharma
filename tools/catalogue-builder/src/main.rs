//! catalogue-builder: downloads official open medicine datasets and writes the compact
//! per-country catalogue files shipped with PocketPharma. See README.md.

mod be;
mod common;
mod es;
mod fr;
mod it;
mod off;

use common::{build_tsv, deflate, Built, FORMAT};
use std::fs;
use std::io::{BufReader, Read};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

const UA: &str =
    "PocketPharma-catalogue-builder/1.0 (+https://github.com/barracudapps/PocketPharma)";

struct Args {
    only: Vec<String>,
    out: PathBuf,
    cache: PathBuf,
}

fn parse_args() -> Result<Args, String> {
    let mut a = Args {
        only: vec![
            "fr".into(),
            "es".into(),
            "it".into(),
            "be".into(),
            "supp".into(),
        ],
        out: "crates/pp-ui/assets/catalogue".into(),
        cache: "tools/catalogue-builder/cache".into(),
    };
    let mut with_be = false;
    let mut it = std::env::args().skip(1);
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--only" => {
                a.only = it
                    .next()
                    .ok_or("--only needs a value")?
                    .split(',')
                    .map(|s| s.trim().to_lowercase())
                    .collect()
            }
            "--out" => a.out = it.next().ok_or("--out needs a value")?.into(),
            "--cache" => a.cache = it.next().ok_or("--cache needs a value")?.into(),
            // Kept for older scripts: Belgium is now part of the default sources.
            "--with-be" => with_be = true,
            "-h" | "--help" => {
                println!("usage: catalogue-builder [--only fr,es,it,be] [--out DIR] [--cache DIR]");
                std::process::exit(0);
            }
            other => return Err(format!("unknown argument {other}")),
        }
    }
    if with_be && !a.only.iter().any(|c| c == "be") {
        a.only.push("be".into());
    }
    Ok(a)
}

/// Download `url` into the cache (reusing files younger than one day) and return its path.
fn fetch(url: &str, cache: &Path, name: &str) -> Result<PathBuf, String> {
    fs::create_dir_all(cache).map_err(|e| e.to_string())?;
    let path = cache.join(name);
    let fresh = fs::metadata(&path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| SystemTime::now().duration_since(t).ok())
        .is_some_and(|age| age < Duration::from_secs(86_400));
    if fresh {
        println!("  cached  {name}");
        return Ok(path);
    }
    println!("  fetch   {url}");
    let agent = ureq::AgentBuilder::new()
        .user_agent(UA)
        .timeout_connect(Duration::from_secs(30))
        .timeout_read(Duration::from_secs(120))
        .build();
    let resp = agent.get(url).call().map_err(|e| format!("{url}: {e}"))?;
    let tmp = cache.join(format!("{name}.part"));
    let mut f = fs::File::create(&tmp).map_err(|e| e.to_string())?;
    std::io::copy(&mut resp.into_reader(), &mut f).map_err(|e| format!("{url}: {e}"))?;
    drop(f);
    fs::rename(&tmp, &path).map_err(|e| e.to_string())?;
    Ok(path)
}

fn as_date(date: &str) -> chrono::NaiveDate {
    chrono::NaiveDate::parse_from_str(date, "%Y-%m-%d").unwrap_or_default()
}

struct Output {
    country: &'static str,
    built: Built,
    source: String,
    licence: &'static str,
    licence_url: &'static str,
}

fn build_fr(cache: &Path, date: &str) -> Result<Output, String> {
    let mut data = Vec::new();
    for f in fr::FILES {
        let p = fetch(&format!("{}{f}", fr::BASE), cache, &format!("fr_{f}"))?;
        data.push(fs::read(p).map_err(|e| e.to_string())?);
    }
    let (mut rows, read) = fr::parse(&data[0], &data[1], &data[2], &data[3]);
    if rows.is_empty() {
        return Err("no rows parsed (format changed?)".into());
    }
    // Ruptures et tensions : facultatif, le catalogue reste utilisable sans.
    match fetch(
        &format!("{}{}", fr::BASE, fr::DISPO_FILE),
        cache,
        &format!("fr_{}", fr::DISPO_FILE),
    )
    .and_then(|p| fs::read(p).map_err(|e| e.to_string()))
    {
        Ok(bytes) => {
            let n = fr::apply_supply(&mut rows, &bytes, as_date(date));
            println!("  supply  {n} BDPM availability lines");
        }
        Err(e) => eprintln!("  WARNING no BDPM availability data: {e}"),
    }
    Ok(Output {
        country: "FR",
        built: build_tsv(rows, read, fr::SOURCE, fr::LICENCE, date, "FR"),
        source: fr::SOURCE.into(),
        licence: fr::LICENCE,
        licence_url: fr::LICENCE_URL,
    })
}

/// Toutes les pages de CIMA `psuministro` (200 entrées par page).
fn fetch_psuministro(cache: &Path) -> Result<Vec<serde_json::Value>, String> {
    let mut pages = Vec::new();
    let mut seen = 0usize;
    for n in 1..=50 {
        let p = fetch(
            &format!("{}?pagina={n}", es::PSUM_URL),
            cache,
            &format!("es_psuministro_{n}.json"),
        )?;
        let v: serde_json::Value = serde_json::from_slice(&fs::read(p).map_err(|e| e.to_string())?)
            .map_err(|e| format!("psuministro page {n}: {e}"))?;
        let total = v["totalFilas"].as_u64().unwrap_or(0) as usize;
        let got = v["resultados"].as_array().map_or(0, |a| a.len());
        seen += got;
        pages.push(v);
        if got == 0 || seen >= total {
            return Ok(pages);
        }
    }
    Err("psuministro: too many pages".into())
}

fn build_es(cache: &Path, date: &str) -> Result<Output, String> {
    let p = fetch(es::ZIP_URL, cache, "es_prescripcion.zip")?;
    let mut zip = zip::ZipArchive::new(BufReader::new(
        fs::File::open(p).map_err(|e| e.to_string())?,
    ))
    .map_err(|e| e.to_string())?;
    let mut dict = |file: &str, k: &str, v: &str| -> Result<_, String> {
        let z = zip.by_name(file).map_err(|e| format!("{file}: {e}"))?;
        es::parse_dict(BufReader::new(z), k, v)
    };
    let pas = dict(
        "DICCIONARIO_PRINCIPIOS_ACTIVOS.xml",
        "nroprincipioactivo",
        "principioactivo",
    )?;
    let forms = dict(
        "DICCIONARIO_FORMA_FARMACEUTICA_SIMPLIFICADAS.xml",
        "codigoformafarmaceuticasimplificada",
        "formafarmaceuticasimplificada",
    )?;
    let z = zip
        .by_name("Prescripcion.xml")
        .map_err(|e| format!("Prescripcion.xml: {e}"))?;
    let (mut rows, read, listing) = es::parse(BufReader::with_capacity(1 << 20, z), &pas, &forms)?;
    if rows.is_empty() {
        return Err("no rows parsed (format changed?)".into());
    }
    // Problèmes d'approvisionnement : facultatif, le catalogue reste utilisable sans.
    match fetch_psuministro(cache) {
        Ok(pages) => {
            let n = es::apply_supply(&mut rows, &pages, as_date(date));
            println!("  supply  {n} active AEMPS supply problems");
        }
        Err(e) => eprintln!("  WARNING no AEMPS supply data: {e}"),
    }
    let listing = if listing.is_empty() {
        date.to_string()
    } else {
        listing
    };
    let source = format!("{} (datos a fecha {listing})", es::SOURCE_PREFIX);
    Ok(Output {
        country: "ES",
        built: build_tsv(rows, read, &source, es::LICENCE, date, "ES"),
        source,
        licence: es::LICENCE,
        licence_url: es::LICENCE_URL,
    })
}

fn build_it(cache: &Path, date: &str) -> Result<Output, String> {
    let p = fetch(it::URL, cache, "it_confezioni.csv")?;
    let mut bytes = Vec::new();
    fs::File::open(p)
        .and_then(|mut f| f.read_to_end(&mut bytes))
        .map_err(|e| e.to_string())?;
    let (rows, read) = it::parse(&bytes)?;
    if rows.is_empty() {
        return Err("no rows parsed (format changed?)".into());
    }
    Ok(Output {
        country: "IT",
        built: build_tsv(rows, read, it::SOURCE, it::LICENCE, date, "IT"),
        source: it::SOURCE.into(),
        licence: it::LICENCE,
        licence_url: it::LICENCE_URL,
    })
}

fn build_be(cache: &Path, date: &str) -> Result<Output, String> {
    let agent = ureq::AgentBuilder::new()
        .user_agent(UA)
        .timeout_connect(Duration::from_secs(30))
        .timeout_read(Duration::from_secs(120))
        .build();
    let url = be::version_url();
    let version: u32 = agent
        .get(&url)
        .call()
        .map_err(|e| format!("{url}: {e}"))?
        .into_string()
        .map_err(|e| e.to_string())?
        .trim()
        .parse()
        .map_err(|_| format!("{url}: unexpected answer (not a version number)"))?;
    let p = fetch(
        &be::zip_url(version),
        cache,
        &format!("be_sam-{version}.zip"),
    )?;
    let mut zip = zip::ZipArchive::new(BufReader::new(
        fs::File::open(p).map_err(|e| e.to_string())?,
    ))
    .map_err(|e| e.to_string())?;
    let name = (0..zip.len())
        .filter_map(|i| {
            zip.name_for_index(i)
                .and_then(|n| n.ok())
                .map(|n| n.into_owned())
        })
        .find(|n| n.starts_with("AMP-") && n.ends_with(".xml"))
        .ok_or("no AMP-*.xml in the SAM export")?;
    let z = zip.by_name(&name).map_err(|e| format!("{name}: {e}"))?;
    let (rows, read, sam_id) = be::parse(BufReader::with_capacity(1 << 20, z), date)?;
    if rows.is_empty() {
        return Err("no rows parsed (format changed?)".into());
    }
    let exported = be::sam_date(&sam_id).unwrap_or_else(|| date.to_string());
    let source = format!(
        "{} (export {version} du {exported}, XSD {})",
        be::SOURCE_PREFIX,
        be::XSD
    );
    Ok(Output {
        country: "BE",
        built: build_tsv(rows, read, &source, be::LICENCE, date, "BE"),
        source,
        licence: be::LICENCE,
        licence_url: be::LICENCE_URL,
    })
}

fn build_supp(cache: &Path, date: &str) -> Result<Output, String> {
    let p = fetch(off::URL, cache, "off_products.csv.gz")?;
    let gz = flate2::bufread::MultiGzDecoder::new(BufReader::with_capacity(
        1 << 20,
        fs::File::open(p).map_err(|e| e.to_string())?,
    ));
    let (rows, read) = off::parse(BufReader::with_capacity(1 << 20, gz))?;
    if rows.is_empty() {
        return Err("no rows parsed (format changed?)".into());
    }
    Ok(Output {
        country: off::COUNTRY,
        built: build_tsv(rows, read, off::SOURCE, off::LICENCE, date, off::COUNTRY),
        source: off::SOURCE.into(),
        licence: off::LICENCE,
        licence_url: off::LICENCE_URL,
    })
}

fn main() {
    let args = match parse_args() {
        Ok(a) => a,
        Err(e) => {
            eprintln!("error: {e}");
            std::process::exit(2);
        }
    };
    let date = chrono::Local::now().format("%Y-%m-%d").to_string();
    fs::create_dir_all(&args.out).expect("cannot create output dir");
    // Previous index entries are kept for countries that are not rebuilt (or fail), so a
    // partial run never drops a catalogue that is still shipped.
    let index_path = args.out.join("index.json");
    let mut index: Vec<serde_json::Value> = fs::read_to_string(&index_path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    let mut built = 0;
    let mut failed = false;
    for cc in &args.only {
        println!("[{}]", cc.to_uppercase());
        let res = match cc.as_str() {
            "fr" => build_fr(&args.cache, &date),
            "es" => build_es(&args.cache, &date),
            "it" => build_it(&args.cache, &date),
            "supp" => build_supp(&args.cache, &date),
            "be" => build_be(&args.cache, &date),
            other => Err(format!("unknown country {other}")),
        };
        match res {
            Ok(o) => {
                let z = deflate(&o.built.tsv);
                let file = format!("{}.tsv.z", cc);
                fs::write(args.out.join(&file), &z).expect("cannot write catalogue");
                let s = &o.built.stats;
                println!(
                    "  packs read {} | kept {} | rx {} | with strength_mg {} | with leaflet {} | with supply {} | {} -> {} bytes",
                    s.read,
                    s.kept,
                    s.rx,
                    s.with_strength_mg,
                    s.with_leaflet,
                    s.with_supply,
                    o.built.tsv.len(),
                    z.len()
                );
                let entry = serde_json::json!({
                    "country": o.country, "file": file, "products": s.kept, "source": o.source,
                    "licence": o.licence, "licence_url": o.licence_url, "generated": date,
                    "format": FORMAT,
                });
                match index.iter_mut().find(|e| e["country"] == o.country) {
                    Some(e) => *e = entry,
                    None => index.push(entry),
                }
                built += 1;
            }
            Err(e) => {
                failed = true;
                eprintln!("  SKIPPED {cc}: {e}");
            }
        }
    }
    if built > 0 {
        let json = serde_json::to_string_pretty(&index).unwrap();
        fs::write(&index_path, json + "\n").expect("cannot write index.json");
        println!(
            "wrote {} ({} rebuilt, {} listed)",
            index_path.display(),
            built,
            index.len()
        );
    }
    if failed {
        std::process::exit(1);
    }
}
