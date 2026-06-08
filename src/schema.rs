use anyhow::{bail, Result};
use serde_json::Value;

pub enum MergeStrategy {
    Object,
    Array,
}

pub fn infer_strategy(
    parsed: &[(std::path::PathBuf, Value)],
    force_array: bool,
    force_object: bool,
) -> Result<MergeStrategy> {
    if force_array && force_object {
        bail!("Pick a lane: --array and --object are mutually exclusive.");
    }
    if force_array {
        return Ok(MergeStrategy::Array);
    }
    if force_object {
        return Ok(MergeStrategy::Object);
    }

    let all_objects = parsed.iter().all(|(_, v)| v.is_object());
    let all_arrays = parsed.iter().all(|(_, v)| v.is_array());

    if all_objects {
        Ok(MergeStrategy::Object)
    } else if all_arrays {
        Ok(MergeStrategy::Array)
    } else {
        bail!(
            "Mixed root types detected. Use --array to concatenate as array, or --object to deep-merge as objects."
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn infer_objects() {
        let parsed: Vec<(std::path::PathBuf, Value)> = vec![
            ("a".into(), json!({})),
            ("b".into(), json!({"x": 1})),
        ];
        assert!(matches!(infer_strategy(&parsed, false, false).unwrap(), MergeStrategy::Object));
    }

    #[test]
    fn infer_arrays() {
        let parsed: Vec<(std::path::PathBuf, Value)> = vec![
            ("a".into(), json!([])),
            ("b".into(), json!([1])),
        ];
        assert!(matches!(infer_strategy(&parsed, false, false).unwrap(), MergeStrategy::Array));
    }

    #[test]
    fn infer_mixed_fails() {
        let parsed: Vec<(std::path::PathBuf, Value)> = vec![
            ("a".into(), json!({})),
            ("b".into(), json!([])),
        ];
        assert!(infer_strategy(&parsed, false, false).is_err());
    }

    #[test]
    fn force_flags_override() {
        let parsed: Vec<(std::path::PathBuf, Value)> = vec![];
        assert!(matches!(infer_strategy(&parsed, true, false).unwrap(), MergeStrategy::Array));
        assert!(matches!(infer_strategy(&parsed, false, true).unwrap(), MergeStrategy::Object));
    }
}
