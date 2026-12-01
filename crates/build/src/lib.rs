//! Build-time generation shared by every `gpui-icons-*` set crate.
//!
//! A set crate only points this crate at its vendored SVG directory and official
//! name manifest. The generated code is data: one enum, one catalog table, and
//! the common `IconData` implementation. Rendering lives in `gpui-icons-core`.

use std::{
    collections::{BTreeMap, BTreeSet},
    env,
    fmt::Write as _,
    fs,
    path::{Path, PathBuf},
};

#[derive(Clone, Copy, Debug)]
pub enum Layout {
    /// `icons_dir/<name>.svg`
    Flat,
    /// `icons_dir/<category>/<name>.svg`
    Category,
}

pub struct SetSpec<'a> {
    pub enum_name: &'a str,
    pub set_id: &'a str,
    pub icons_dir: &'a str,
    pub manifest: &'a str,
    pub layout: Layout,
    pub default_style: Option<&'a str>,
    pub expected_count: usize,
}

struct Entry {
    official: String,
    variant: String,
    category: Option<String>,
    style: Option<String>,
    relative: String,
}

/// Generate `OUT_DIR/icon_set.rs` for a flat or category-organized icon set.
pub fn generate_set(spec: SetSpec<'_>) {
    let root = manifest_dir();
    let icons_dir = root.join(spec.icons_dir);
    rerun(&icons_dir, &root.join(spec.manifest));

    let mut entries = scan(&root, &icons_dir, spec.layout, spec.default_style);
    let expected = read_manifest(&root.join(spec.manifest));
    finish(
        &mut entries,
        &expected,
        spec.enum_name,
        spec.set_id,
        spec.expected_count,
    );

    let categories: Vec<String> = if matches!(spec.layout, Layout::Category) {
        entries
            .iter()
            .filter_map(|entry| entry.category.clone())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect()
    } else {
        Vec::new()
    };

    let mut code = String::new();
    write_header(&mut code);
    write_enum(&mut code, spec.enum_name, &entries);
    write_catalog(&mut code, spec.set_id, &entries);
    write_single_impls(&mut code, spec.enum_name, &entries, &categories);
    write_output(&code);
}

/// Generate `OUT_DIR/icon_set.rs` for a set with a weight/style axis.
pub fn generate_weighted(
    enum_name: &str,
    set_id: &str,
    icons_dir: &str,
    manifest: &str,
    weights: &[&str],
    expected_icons: usize,
) {
    let root = manifest_dir();
    let icons_root = root.join(icons_dir);
    rerun(&icons_root, &root.join(manifest));

    let expected = read_manifest(&root.join(manifest));
    assert!(
        !weights.is_empty(),
        "a weighted set needs at least one style"
    );

    let mut by_weight = Vec::new();
    for weight in weights {
        let mut entries = scan(&root, &icons_root.join(weight), Layout::Flat, None);
        if *weight != "regular" {
            strip_weight_suffix(&mut entries, weight);
        }
        finish(
            &mut entries,
            &expected,
            enum_name,
            &format!("{set_id}/{weight}"),
            expected_icons,
        );
        by_weight.push(entries);
    }

    assert!(
        weights.contains(&"regular"),
        "weighted sets need a regular weight"
    );
    let first = &by_weight[0];
    let names: Vec<String> = first.iter().map(|entry| entry.official.clone()).collect();
    assert_eq!(
        names.len(),
        expected_icons,
        "{set_id}: expected {expected_icons} icons, found {}",
        names.len()
    );
    let variants: Vec<String> = first.iter().map(|entry| entry.variant.clone()).collect();

    let mut code = String::new();
    write_header(&mut code);
    write_enum_from_names(&mut code, enum_name, &variants);

    for (weight, entries) in weights.iter().zip(by_weight.iter()) {
        let const_name = weight.to_ascii_uppercase();
        writeln!(
            code,
            "const {const_name}: [&'static [u8]; {}] = [",
            entries.len()
        )
        .unwrap();
        for entry in entries {
            writeln!(
                code,
                "    include_bytes!(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/{}\")),",
                entry.relative
            )
            .unwrap();
        }
        writeln!(code, "];").unwrap();
        writeln!(code).unwrap();
    }

    writeln!(code, "impl {enum_name} {{").unwrap();
    writeln!(code, "    pub const COUNT: usize = {};", names.len()).unwrap();
    writeln!(code, "    pub const ALL: &'static [Self] = &[").unwrap();
    for variant in &variants {
        writeln!(code, "        Self::{variant},").unwrap();
    }
    writeln!(code, "    ];").unwrap();
    writeln!(code).unwrap();
    writeln!(code, "    pub const fn name(self) -> &'static str {{").unwrap();
    writeln!(code, "        NAMES[self as usize]").unwrap();
    writeln!(code, "    }}").unwrap();
    writeln!(code).unwrap();
    writeln!(code, "    pub const fn svg(self) -> &'static [u8] {{").unwrap();
    writeln!(code, "        REGULAR[self as usize]").unwrap();
    writeln!(code, "    }}").unwrap();
    writeln!(code).unwrap();
    writeln!(code, "    pub fn from_name(name: &str) -> Option<Self> {{").unwrap();
    writeln!(
        code,
        "        NAMES.binary_search(&name).ok().map(|index| Self::ALL[index])"
    )
    .unwrap();
    writeln!(code, "    }}").unwrap();
    writeln!(code, "}}").unwrap();
    writeln!(code).unwrap();

    writeln!(code, "const NAMES: [&str; {}] = [", names.len()).unwrap();
    for name in &names {
        writeln!(code, "    {name:?},").unwrap();
    }
    writeln!(code, "];").unwrap();
    writeln!(code).unwrap();

    writeln!(code, "impl ::gpui_icons_core::IconData for {enum_name} {{").unwrap();
    writeln!(
        code,
        "    fn official_name(&self) -> &'static str {{ (*self).name() }}"
    )
    .unwrap();
    writeln!(
        code,
        "    fn category(&self) -> Option<&'static str> {{ None }}"
    )
    .unwrap();
    writeln!(
        code,
        "    fn style(&self) -> Option<&'static str> {{ Some(Weight::Regular.label()) }}"
    )
    .unwrap();
    writeln!(
        code,
        "    fn svg(&self) -> &'static [u8] {{ (*self).svg() }}"
    )
    .unwrap();
    writeln!(code, "}}").unwrap();
    writeln!(code).unwrap();

    writeln!(code, "/// Weight of a Phosphor icon.").unwrap();
    writeln!(
        code,
        "#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Ord, PartialOrd)]"
    )
    .unwrap();
    writeln!(code, "#[repr(u8)]").unwrap();
    writeln!(code, "pub enum Weight {{").unwrap();
    for weight in weights {
        writeln!(code, "    {},", variant_name(weight)).unwrap();
    }
    writeln!(code, "}}").unwrap();
    writeln!(code).unwrap();

    writeln!(code, "impl Weight {{").unwrap();
    writeln!(code, "    pub const COUNT: usize = {};", weights.len()).unwrap();
    writeln!(code).unwrap();
    writeln!(code, "    pub const ALL: &'static [Self] = &[").unwrap();
    for weight in weights {
        writeln!(code, "        Self::{},", variant_name(weight)).unwrap();
    }
    writeln!(code, "    ];").unwrap();
    writeln!(code).unwrap();
    writeln!(code, "    pub const fn label(self) -> &'static str {{").unwrap();
    writeln!(code, "        match self {{").unwrap();
    for weight in weights {
        writeln!(
            code,
            "            Self::{} => {weight:?},",
            variant_name(weight)
        )
        .unwrap();
    }
    writeln!(code, "        }}").unwrap();
    writeln!(code, "    }}").unwrap();
    writeln!(code).unwrap();
    writeln!(code, "    pub fn from_name(name: &str) -> Option<Self> {{").unwrap();
    writeln!(code, "        match name {{").unwrap();
    for weight in weights {
        writeln!(
            code,
            "            {weight:?} => Some(Self::{}),",
            variant_name(weight)
        )
        .unwrap();
    }
    writeln!(code, "            _ => None,").unwrap();
    writeln!(code, "        }}").unwrap();
    writeln!(code, "    }}").unwrap();
    writeln!(code, "}}").unwrap();
    writeln!(code).unwrap();

    writeln!(
        code,
        "impl Default for Weight {{ fn default() -> Self {{ Self::Regular }} }}"
    )
    .unwrap();
    writeln!(code).unwrap();

    writeln!(code, "/// A Phosphor icon at a specific weight.").unwrap();
    writeln!(
        code,
        "#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Ord, PartialOrd)]"
    )
    .unwrap();
    writeln!(code, "pub struct Phosphor {{").unwrap();
    writeln!(code, "    pub icon: {enum_name},").unwrap();
    writeln!(code, "    pub weight: Weight,").unwrap();
    writeln!(code, "}}").unwrap();
    writeln!(code).unwrap();

    writeln!(code, "impl Phosphor {{").unwrap();
    writeln!(
        code,
        "    pub const fn new(icon: {enum_name}, weight: Weight) -> Self {{ Self {{ icon, weight }} }}"
    )
    .unwrap();
    writeln!(
        code,
        "    pub const fn name(self) -> &'static str {{ self.icon.name() }}"
    )
    .unwrap();
    writeln!(code, "    pub const fn svg(self) -> &'static [u8] {{").unwrap();
    writeln!(code, "        match self.weight {{").unwrap();
    for weight in weights {
        writeln!(
            code,
            "            Weight::{} => {}[self.icon as usize],",
            variant_name(weight),
            weight.to_ascii_uppercase()
        )
        .unwrap();
    }
    writeln!(code, "        }}").unwrap();
    writeln!(code, "    }}").unwrap();
    writeln!(code, "}}").unwrap();
    writeln!(code).unwrap();

    writeln!(code, "impl ::gpui_icons_core::IconData for Phosphor {{").unwrap();
    writeln!(
        code,
        "    fn official_name(&self) -> &'static str {{ self.name() }}"
    )
    .unwrap();
    writeln!(
        code,
        "    fn category(&self) -> Option<&'static str> {{ None }}"
    )
    .unwrap();
    writeln!(
        code,
        "    fn style(&self) -> Option<&'static str> {{ Some(self.weight.label()) }}"
    )
    .unwrap();
    writeln!(
        code,
        "    fn svg(&self) -> &'static [u8] {{ (*self).svg() }}"
    )
    .unwrap();
    writeln!(code, "}}").unwrap();
    writeln!(code).unwrap();

    writeln!(
        code,
        "pub const CATALOG: &[::gpui_icons_core::IconRecord] = &["
    )
    .unwrap();
    for (index, name) in names.iter().enumerate() {
        for weight in weights {
            writeln!(
                code,
                "    ::gpui_icons_core::IconRecord {{ set: {set_id:?}, name: {name:?}, category: None, style: Some({:?}), svg: {}[{}] }},",
                weight,
                weight.to_ascii_uppercase(),
                index
            )
            .unwrap();
        }
    }
    writeln!(code, "];").unwrap();

    write_output(&code);
}

fn manifest_dir() -> PathBuf {
    PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"))
}

fn rerun(icons_dir: &Path, manifest: &Path) {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed={}", icons_dir.display());
    println!("cargo:rerun-if-changed={}", manifest.display());
}

fn scan(root: &Path, dir: &Path, layout: Layout, default_style: Option<&str>) -> Vec<Entry> {
    let mut entries = Vec::new();
    match layout {
        Layout::Flat => {
            for path in svg_files(dir) {
                entries.push(entry(root, &path, None, default_style));
            }
        }
        Layout::Category => {
            for category_dir in directories(dir) {
                let category = category_dir
                    .file_name()
                    .and_then(|name| name.to_str())
                    .expect("UTF-8 category directory")
                    .to_owned();
                for path in svg_files(&category_dir) {
                    entries.push(entry(root, &path, Some(category.clone()), default_style));
                }
            }
        }
    }
    entries
}

fn entry(root: &Path, path: &Path, category: Option<String>, style: Option<&str>) -> Entry {
    let official = path
        .file_stem()
        .and_then(|stem| stem.to_str())
        .expect("UTF-8 icon file name")
        .to_owned();
    let relative = path
        .strip_prefix(root)
        .expect("icon lives inside the crate")
        .to_string_lossy()
        .replace('\\', "/");
    Entry {
        variant: String::new(),
        official,
        category,
        style: style.map(str::to_owned),
        relative,
    }
}

fn svg_files(dir: &Path) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = fs::read_dir(dir)
        .unwrap_or_else(|error| panic!("read {}: {error}", dir.display()))
        .map(|entry| entry.expect("read directory entry").path())
        .filter(|path| path.is_file() && path.extension().and_then(|e| e.to_str()) == Some("svg"))
        .collect();
    files.sort();
    files
}

fn directories(dir: &Path) -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = fs::read_dir(dir)
        .unwrap_or_else(|error| panic!("read {}: {error}", dir.display()))
        .map(|entry| entry.expect("read directory entry").path())
        .filter(|path| path.is_dir())
        .collect();
    dirs.sort();
    dirs
}

fn read_manifest(path: &Path) -> Vec<String> {
    let text =
        fs::read_to_string(path).unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
    let mut names = Vec::new();
    let mut seen = BTreeSet::new();
    for line in text.lines().map(str::trim).filter(|line| !line.is_empty()) {
        assert!(
            seen.insert(line.to_owned()),
            "duplicate manifest name: {line}"
        );
        names.push(line.to_owned());
    }
    assert!(!names.is_empty(), "{} is empty", path.display());
    names
}

fn finish(
    entries: &mut Vec<Entry>,
    expected: &[String],
    enum_name: &str,
    label: &str,
    expected_count: usize,
) {
    let mut by_name = BTreeMap::new();
    for entry in entries.iter() {
        assert!(
            by_name.insert(entry.official.clone(), ()).is_none(),
            "{label}: duplicate icon name {}",
            entry.official
        );
    }

    let actual: BTreeSet<&str> = entries
        .iter()
        .map(|entry| entry.official.as_str())
        .collect();
    let expected_set: BTreeSet<&str> = expected.iter().map(String::as_str).collect();
    let missing: Vec<&str> = expected_set.difference(&actual).copied().collect();
    let extra: Vec<&str> = actual.difference(&expected_set).copied().collect();
    assert!(
        missing.is_empty() && extra.is_empty(),
        "{label}: manifest mismatch; missing {missing:?}, extra {extra:?}"
    );

    entries.sort_by(|left, right| left.official.cmp(&right.official));
    let mut variants = BTreeSet::new();
    for entry in entries.iter_mut() {
        entry.variant = variant_name(&entry.official);
        assert!(
            variants.insert(entry.variant.clone()),
            "{label}: duplicate Rust variant {} from {}",
            entry.variant,
            entry.official
        );
    }
    assert!(!entries.is_empty(), "{label}: {enum_name} has no icons");
    assert_eq!(
        entries.len(),
        expected_count,
        "{label}: expected {expected_count} icons, found {}",
        entries.len()
    );
}

fn pascal_case(value: &str) -> String {
    let mut out = String::new();
    for part in value.split(|character: char| !character.is_ascii_alphanumeric()) {
        if part.is_empty() {
            continue;
        }
        let mut characters = part.chars();
        let first = characters.next().expect("non-empty part");
        if first.is_ascii_digit() {
            out.push('N');
            out.push(first);
            out.push_str(characters.as_str());
        } else {
            out.extend(first.to_uppercase());
            out.push_str(characters.as_str());
        }
    }
    out
}

fn strip_weight_suffix(entries: &mut [Entry], weight: &str) {
    let suffix = format!("-{weight}");
    for entry in entries {
        if let Some(base) = entry.official.strip_suffix(&suffix) {
            entry.official = base.to_owned();
        }
    }
}

fn variant_name(official: &str) -> String {
    let variant = pascal_case(official);
    assert!(
        variant.starts_with(|character: char| character.is_ascii_alphabetic())
            && variant
                .chars()
                .all(|character| character.is_ascii_alphanumeric()),
        "cannot derive a Rust variant from icon name {official:?}"
    );
    variant
}

fn write_header(code: &mut String) {
    writeln!(
        code,
        "// Generated by gpui-icons-build from the vendored SVG files. Do not edit."
    )
    .unwrap();
    writeln!(code).unwrap();
}

fn write_enum(code: &mut String, enum_name: &str, entries: &[Entry]) {
    let variants: Vec<String> = entries.iter().map(|entry| entry.variant.clone()).collect();
    write_enum_from_names(code, enum_name, &variants);
}

fn write_enum_from_names(code: &mut String, enum_name: &str, variants: &[String]) {
    writeln!(
        code,
        "#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Ord, PartialOrd)]"
    )
    .unwrap();
    writeln!(code, "#[repr(u16)]").unwrap();
    writeln!(code, "pub enum {enum_name} {{").unwrap();
    for variant in variants {
        writeln!(code, "    {variant},").unwrap();
    }
    writeln!(code, "}}").unwrap();
    writeln!(code).unwrap();
}

fn write_catalog(code: &mut String, set_id: &str, entries: &[Entry]) {
    writeln!(
        code,
        "pub const CATALOG: &[::gpui_icons_core::IconRecord] = &["
    )
    .unwrap();
    for entry in entries {
        let category = match &entry.category {
            Some(category) => format!("Some({category:?})"),
            None => "None".to_owned(),
        };
        let style = match &entry.style {
            Some(style) => format!("Some({style:?})"),
            None => "None".to_owned(),
        };
        writeln!(
            code,
            "    ::gpui_icons_core::IconRecord {{ set: {set_id:?}, name: {:?}, category: {category}, style: {style}, svg: include_bytes!(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/{}\")) }},",
            entry.official, entry.relative
        )
        .unwrap();
    }
    writeln!(code, "];").unwrap();
    writeln!(code).unwrap();
}

fn write_single_impls(
    code: &mut String,
    enum_name: &str,
    entries: &[Entry],
    categories: &[String],
) {
    writeln!(code, "impl {enum_name} {{").unwrap();
    writeln!(code, "    pub const COUNT: usize = {};", entries.len()).unwrap();
    writeln!(code).unwrap();
    writeln!(code, "    pub const ALL: &'static [Self] = &[").unwrap();
    for entry in entries {
        writeln!(code, "        Self::{},", entry.variant).unwrap();
    }
    writeln!(code, "    ];").unwrap();
    writeln!(code).unwrap();
    writeln!(
        code,
        "    pub const fn name(self) -> &'static str {{ CATALOG[self as usize].name }}"
    )
    .unwrap();
    writeln!(
        code,
        "    pub const fn category(self) -> Option<&'static str> {{ CATALOG[self as usize].category }}"
    )
    .unwrap();
    writeln!(
        code,
        "    pub const fn style(self) -> Option<&'static str> {{ CATALOG[self as usize].style }}"
    )
    .unwrap();
    writeln!(
        code,
        "    pub const fn svg(self) -> &'static [u8] {{ CATALOG[self as usize].svg }}"
    )
    .unwrap();
    writeln!(code).unwrap();
    writeln!(code, "    pub fn from_name(name: &str) -> Option<Self> {{").unwrap();
    writeln!(
        code,
        "        CATALOG.binary_search_by(|record| record.name.cmp(name)).ok().map(|index| Self::ALL[index])"
    )
    .unwrap();
    writeln!(code, "    }}").unwrap();
    writeln!(code, "}}").unwrap();
    writeln!(code).unwrap();

    if !categories.is_empty() {
        writeln!(code, "pub const CATEGORIES: &[&str] = &[").unwrap();
        for category in categories {
            writeln!(code, "    {category:?},").unwrap();
        }
        writeln!(code, "];").unwrap();
        writeln!(code).unwrap();
    }

    writeln!(code, "impl ::gpui_icons_core::IconData for {enum_name} {{").unwrap();
    writeln!(
        code,
        "    fn official_name(&self) -> &'static str {{ (*self).name() }}"
    )
    .unwrap();
    writeln!(
        code,
        "    fn category(&self) -> Option<&'static str> {{ (*self).category() }}"
    )
    .unwrap();
    writeln!(
        code,
        "    fn style(&self) -> Option<&'static str> {{ (*self).style() }}"
    )
    .unwrap();
    writeln!(
        code,
        "    fn svg(&self) -> &'static [u8] {{ (*self).svg() }}"
    )
    .unwrap();
    writeln!(code, "}}").unwrap();
}

fn write_output(code: &str) {
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR"));
    fs::write(out.join("icon_set.rs"), code).expect("write generated icon set");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn variants_are_pascal_case_and_handle_leading_digits() {
        assert_eq!(variant_name("arrow-left-line"), "ArrowLeftLine");
        assert_eq!(variant_name("a-b"), "AB");
        assert_eq!(variant_name("24-hours-line"), "N24HoursLine");
        assert_eq!(variant_name("4k-fill"), "N4kFill");
        assert_eq!(variant_name("arrow-down-0-1"), "ArrowDownN0N1");
        assert_eq!(variant_name("arrow-down-01"), "ArrowDownN01");
    }

    #[test]
    fn reads_and_rejects_duplicate_manifest_entries() {
        let dir = env::temp_dir().join(format!("gpui-icons-build-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("names.txt");
        std::fs::write(&path, "one\ntwo\n").unwrap();
        assert_eq!(read_manifest(&path), ["one", "two"]);
        std::fs::write(&path, "one\none\n").unwrap();
        assert!(std::panic::catch_unwind(|| read_manifest(&path)).is_err());
        let _ = std::fs::remove_dir_all(dir);
    }
}
