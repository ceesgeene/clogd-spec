//! The CLOGD conformance vectors, built from `vectors/*.yaml` by `build-vectors.py`, for implementations'
//! tests. Each entry is a file name and its JSON: an array of vectors, as `vectors.schema.json`
//! describes them. Add this crate as a dev-dependency and run every vector.

/// The vector files, in name order: `(file name, JSON text)`.
pub const VECTORS: &[(&str, &str)] = &[
    ("core.json", include_str!("../vectors/core.json")),
    ("fields.json", include_str!("../vectors/fields.json")),
    ("patterns.json", include_str!("../vectors/patterns.json")),
    ("spans.json", include_str!("../vectors/spans.json")),
];

/// The JSON Schema of a vector file.
pub const SCHEMA: &str = include_str!("../vectors.schema.json");

#[cfg(test)]
mod tests {
    /// Every built file is listed: build-vectors.py writes one JSON file per YAML file.
    #[test]
    fn every_built_file_is_listed() {
        let mut built: Vec<String> = std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/vectors"))
            .unwrap()
            .filter_map(|e| e.ok()?.file_name().into_string().ok())
            .filter(|n| n.ends_with(".json"))
            .collect();
        built.sort();
        let listed: Vec<&str> = super::VECTORS.iter().map(|(name, _)| *name).collect();
        assert_eq!(built, listed);
    }
}
