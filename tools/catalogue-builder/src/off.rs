//! Supplements and parapharmacy: Open Food Facts CSV export (ODbL 1.0).
//!
//! The export (`en.openfoodfacts.org.products.csv.gz`, tab-separated, ~1.5 GB gzipped) is
//! streamed line by line. A product is kept when it has a valid GTIN, a supplement-like
//! category tag and at least one EU/EEA/CH/GB country tag. The result is shipped as the
//! pseudo-country `EU` (`supp.tsv.z`), loaded for every user after the national catalogue.

use crate::common::{clean, Row};
use pp_core::gs1::gtin_checksum_ok;
use std::io::BufRead;

pub const SOURCE: &str = "Open Food Facts – © Open Food Facts contributors (supplements)";
pub const LICENCE: &str = "ODbL 1.0";
pub const LICENCE_URL: &str = "https://opendatacommons.org/licenses/odbl/1-0/";
pub const URL: &str = "https://static.openfoodfacts.org/data/en.openfoodfacts.org.products.csv.gz";
/// Pseudo-country code of the shipped file.
pub const COUNTRY: &str = "EU";

/// Category tags that make a product a supplement / parapharmacy candidate.
const INCLUDE: &[&str] = &[
    "en:dietary-supplements",
    "en:food-supplements",
    "en:probiotics",
    "en:prebiotics",
    "en:vitamins",
    "en:minerals",
    "en:herbal-supplements",
    "en:plant-based-supplements",
    "en:vitamin-supplements",
    "en:mineral-supplements",
    "en:omega-3-supplements",
    "en:fish-oil-supplements",
    "en:magnesium-supplements",
    "en:iron-supplements",
    "en:food-supplement",
    "en:nutritional-supplements",
    "en:supplements",
    "en:vitamin-and-mineral-supplements",
    "en:spirulina-supplements",
];

/// Sports nutrition and similar are not cabinet items.
const EXCLUDE: &[&str] = &[
    "en:bodybuilding-supplements",
    "en:protein-powders",
    "en:sports-nutrition",
    "en:whey-proteins",
    "en:meal-replacement",
    "en:meal-replacements",
    "en:protein-supplement",
    "en:protein-shakes",
    "en:protein-bars",
    "en:bcaa",
    "en:creatine",
    "en:whey-powder",
    "en:pre-workout",
    "en:pet-foods",
    "en:animal-feeds",
    "en:dog-food",
    "en:cat-food",
];

/// EU 27, EEA (IS, LI, NO), CH and GB as Open Food Facts country tags.
const COUNTRIES: &[&str] = &[
    "en:austria",
    "en:belgium",
    "en:bulgaria",
    "en:croatia",
    "en:cyprus",
    "en:czech-republic",
    "en:denmark",
    "en:estonia",
    "en:finland",
    "en:france",
    "en:germany",
    "en:greece",
    "en:hungary",
    "en:ireland",
    "en:italy",
    "en:latvia",
    "en:lithuania",
    "en:luxembourg",
    "en:malta",
    "en:netherlands",
    "en:poland",
    "en:portugal",
    "en:romania",
    "en:slovakia",
    "en:slovenia",
    "en:spain",
    "en:sweden",
    "en:iceland",
    "en:liechtenstein",
    "en:norway",
    "en:switzerland",
    "en:united-kingdom",
];

/// Valid GTIN-8/12/13/14 with a correct GS1 check digit; GTIN-13 starting with `2`
/// (in-store variable-weight codes) are rejected.
pub fn valid_gtin(code: &str) -> bool {
    matches!(code.len(), 8 | 12 | 13 | 14)
        && code.bytes().all(|b| b.is_ascii_digit())
        && !(code.len() == 13 && code.starts_with('2'))
        && !code.bytes().all(|b| b == b'0')
        && gtin_checksum_ok(code)
}

fn tags(s: &str) -> impl Iterator<Item = &str> {
    s.split(',').map(str::trim).filter(|t| !t.is_empty())
}

pub fn is_supplement(categories_tags: &str) -> bool {
    let mut yes = false;
    for t in tags(categories_tags) {
        if EXCLUDE.contains(&t) {
            return false;
        }
        yes |= INCLUDE.contains(&t);
    }
    yes
}

/// Brands that mostly sell pharmacy supplements: with no category at all, their products are
/// kept unless the name looks like food.
const PHARMA_BRANDS: &[&str] = &[
    "pileje",
    "pilèje",
    "arkopharma",
    "nutergia",
    "granions",
    "juvamine",
    "forté pharma",
    "forte pharma",
    "solgar",
    "supradyn",
    "vitavea",
    "ergyphilus",
    "biocodex",
    "ladrôme",
];
const FOOD_WORDS: &[&str] = &[
    "barre",
    "galette",
    "pain",
    "velout",
    "hachis",
    "gressin",
    "chocolat",
    "saveur",
    "portions",
    "préparation",
    "preparation",
    "pétales",
    "petales",
    "céréales",
    "cereales",
    "biscuit",
];
/// Words that identify a supplement presentation in a product name.
const FORM_WORDS: &[&str] = &[
    "gélule",
    "gelule",
    "capsule",
    "comprimé",
    "comprime",
    "softgel",
    "gummies",
    "ampoule",
    "probio",
    "vitamin",
    "oméga",
    "omega",
    "magnés",
    "magnes",
    "complément",
    "supplement",
    "nahrungsergänzung",
    "integratore",
    "complemento alimenticio",
];

/// Fallback for products without any category tag (common for pharmacy products whose
/// contributors only filled name and brand).
pub fn supplement_by_name(categories_tags: &str, name: &str, brands: &str) -> bool {
    if tags(categories_tags).next().is_some() {
        return false;
    }
    let n = name.to_lowercase();
    if FOOD_WORDS.iter().any(|w| n.contains(w)) {
        return false;
    }
    let b = brands.to_lowercase();
    PHARMA_BRANDS
        .iter()
        .any(|x| b.contains(x) || n.starts_with(x))
        || FORM_WORDS.iter().any(|w| n.contains(w))
}

pub fn sold_in_europe(countries_tags: &str) -> bool {
    tags(countries_tags).any(|t| COUNTRIES.contains(&t))
}

/// Display name: `<product_name> - <brand> - <quantity>` (brand / quantity omitted when the
/// product name already contains them).
pub fn display_name(name: &str, brands: &str, quantity: &str) -> String {
    let name = clean(name);
    let brand = clean(brands.split(',').next().unwrap_or(""));
    let quantity = clean(quantity);
    let low = name.to_lowercase();
    let mut out = name.clone();
    if !brand.is_empty() && !low.contains(&brand.to_lowercase()) {
        out = if out.is_empty() {
            brand
        } else {
            format!("{out} - {brand}")
        };
    }
    if !quantity.is_empty() && !low.contains(&quantity.to_lowercase()) && !out.is_empty() {
        out = format!("{out} - {quantity}");
    }
    out
}

/// Stream the (already gunzipped) CSV. Returns (rows, data rows read).
pub fn parse<R: BufRead>(mut r: R) -> Result<(Vec<Row>, usize), String> {
    let mut buf = Vec::new();
    r.read_until(b'\n', &mut buf).map_err(|e| e.to_string())?;
    let head = String::from_utf8_lossy(&buf).into_owned();
    let header: Vec<&str> = head.trim_end_matches(['\n', '\r']).split('\t').collect();
    let col = |n: &str| {
        header
            .iter()
            .position(|h| *h == n)
            .ok_or(format!("missing column {n}"))
    };
    let (c_code, c_name, c_generic) = (col("code")?, col("product_name")?, col("generic_name")?);
    let (c_qty, c_brands) = (col("quantity")?, col("brands")?);
    let (c_cat, c_ctry) = (col("categories_tags")?, col("countries_tags")?);
    let need = [c_code, c_name, c_generic, c_qty, c_brands, c_cat, c_ctry]
        .into_iter()
        .max()
        .unwrap();
    let (mut rows, mut read) = (Vec::new(), 0);
    loop {
        buf.clear();
        if r.read_until(b'\n', &mut buf).map_err(|e| e.to_string())? == 0 {
            break;
        }
        read += 1;
        let line = String::from_utf8_lossy(&buf);
        let f: Vec<&str> = line.trim_end_matches(['\n', '\r']).split('\t').collect();
        if f.len() <= need || !sold_in_europe(f[c_ctry]) || !valid_gtin(f[c_code]) {
            continue;
        }
        let base = if f[c_name].trim().is_empty() {
            f[c_generic]
        } else {
            f[c_name]
        };
        if !is_supplement(f[c_cat]) && !supplement_by_name(f[c_cat], base, f[c_brands]) {
            continue;
        }
        let name = display_name(base, f[c_brands], f[c_qty]);
        if name.is_empty() {
            continue;
        }
        rows.push(Row {
            gtin14: format!("{:0>14}", f[c_code]),
            name,
            ingredients: vec![],
            strength: String::new(),
            form_text: clean(base),
            rx: false,
            leaflet: String::new(),
            supply: String::new(),
        });
    }
    Ok((rows, read))
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURE: &str = "code\tproduct_name\tgeneric_name\tquantity\tbrands\tcategories_tags\tcountries_tags\n\
3401560000000\tLactibiane Référence\t\t30 gélules\tPiLeJe\ten:dietary-supplements,en:probiotics\ten:france,en:belgium\n\
3401560000001\tBad check digit\t\t\tX\ten:dietary-supplements\ten:france\n\
5000000000000\tUS only vitamin\t\t\tY\ten:vitamins\ten:united-states\n\
2000000000008\tIn-store code\t\t\tZ\ten:dietary-supplements\ten:france\n\
4006381333931\tWhey\t\t1 kg\tB\ten:dietary-supplements,en:protein-powders\ten:germany\n\
7622210449283\tBiscuit\t\t\tLU\ten:biscuits\ten:france\n\
3401560000002\tPilèje Lactibiane Enfant 30 Sachets\t\t\tPiLeJe\t\ten:france\n\
3401560000003\tInsudiet Galettes\t\t\tPileje\t\ten:france\n\
3401560000004\tAcme gélules\t\t\tAcme\ten:meals\ten:france\n\
8410000000006\t\tMagnesio comprimidos\t60\t\ten:food-supplements\ten:spain\n";

    #[test]
    fn gtin_validation() {
        assert!(valid_gtin("3401560000000") == gtin_checksum_ok("3401560000000"));
        assert!(valid_gtin("4006381333931"));
        assert!(valid_gtin("96385074"));
        assert!(!valid_gtin("4006381333930"));
        assert!(!valid_gtin("12345"));
        assert!(!valid_gtin("40063813339a1"));
        assert!(!valid_gtin("2000000000008"));
    }

    #[test]
    fn filters_categories_and_countries() {
        assert!(is_supplement("en:foods,en:dietary-supplements"));
        assert!(!is_supplement("en:dietary-supplements,en:protein-powders"));
        assert!(!is_supplement("en:biscuits"));
        assert!(sold_in_europe("en:united-states,en:italy"));
        assert!(!sold_in_europe("en:united-states,en:canada"));
        assert!(!sold_in_europe(""));
    }

    #[test]
    fn names() {
        assert_eq!(
            display_name("Lactibiane Référence", "PiLeJe,Autre", "30 gélules"),
            "Lactibiane Référence - PiLeJe - 30 gélules"
        );
        assert_eq!(
            display_name("PiLeJe Magnésium 60 comprimés", "pileje", "60 comprimés"),
            "PiLeJe Magnésium 60 comprimés"
        );
        assert_eq!(display_name("", "Brand", ""), "Brand");
    }

    #[test]
    fn parses_fixture() {
        // Make the first fixture GTIN valid by computing its check digit.
        let body = "340156000000";
        let gt = format!("{body}{}", crate::common::gs1_check_digit(body));
        let fix = |b: &str| format!("{b}{}", crate::common::gs1_check_digit(b));
        let csv = FIXTURE
            .replace("3401560000000", &gt)
            .replace("3401560000002", &fix("340156000002"))
            .replace("3401560000003", &fix("340156000003"))
            .replace("3401560000004", &fix("340156000004"))
            .replace("8410000000006", &fix("841000000000"));
        let (rows, read) = parse(csv.as_bytes()).unwrap();
        assert_eq!(read, 10);
        let names: Vec<_> = rows.iter().map(|r| r.name.as_str()).collect();
        assert_eq!(
            names,
            vec![
                "Lactibiane Référence - PiLeJe - 30 gélules",
                "Pilèje Lactibiane Enfant 30 Sachets - PiLeJe",
                "Magnesio comprimidos - 60"
            ]
        );
        assert_eq!(rows[0].gtin14, format!("0{gt}"));
        assert!(rows[0].ingredients.is_empty() && !rows[0].rx);
    }
}
