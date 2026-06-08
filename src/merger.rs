use anyhow::{bail, Context, Result};
use indexmap::IndexMap;
use serde_json::Value;

use crate::schema::MergeStrategy;

pub fn merge(
    parsed: Vec<(std::path::PathBuf, Value)>,
    strategy: MergeStrategy,
    strict: bool,
) -> Result<Value> {
    match strategy {
        MergeStrategy::Object => merge_objects(parsed, strict),
        MergeStrategy::Array => merge_arrays(parsed),
    }
}

fn merge_objects(parsed: Vec<(std::path::PathBuf, Value)>, strict: bool) -> Result<Value> {
    let mut result: IndexMap<String, Value> = IndexMap::new();
    for (path, value) in parsed {
        if let Value::Object(map) = value {
            for (key, val) in map {
                match result.get_mut(&key) {
                    Some(existing) => {
                        *existing = merge_values(existing.clone(), val, strict)
                            .with_context(|| format!("Conflict on key '{}' in {:?}", key, path))?;
                    }
                    None => {
                        result.insert(key, val);
                    }
                }
            }
        } else {
            bail!("Non-object value found during object merge: {:?}", path);
        }
    }
    Ok(Value::Object(result.into_iter().collect()))
}

fn merge_arrays(parsed: Vec<(std::path::PathBuf, Value)>) -> Result<Value> {
    let mut result = Vec::new();
    for (_, value) in parsed {
        if let Value::Array(arr) = value {
            result.extend(arr);
        } else {
            result.push(value);
        }
    }
    Ok(Value::Array(result))
}

fn merge_values(a: Value, b: Value, strict: bool) -> Result<Value> {
    match (a, b) {
        (Value::Object(mut a_map), Value::Object(b_map)) => {
            for (k, v) in b_map {
                if let Some(existing) = a_map.get_mut(&k) {
                    let old = existing.clone();
                    *existing = merge_values(old, v, strict)?;
                } else {
                    a_map.insert(k, v);
                }
            }
            Ok(Value::Object(a_map))
        }
        (Value::Array(mut a_arr), Value::Array(b_arr)) => {
            a_arr.extend(b_arr);
            Ok(Value::Array(a_arr))
        }
        // Same type, non-container: prefer b (later wins).
        (a, b) if std::mem::discriminant(&a) == std::mem::discriminant(&b) => Ok(b),
        // Conflict.
        (a, b) => {
            if strict {
                bail!(
                    "Type conflict: {:?} vs {:?}. Use --strict to fail, or resolve manually.",
                    a,
                    b
                );
            }
            // Heuristic: prefer the more "informative" type.
            let resolved = resolve_conflict(&a, &b);
            Ok(resolved)
        }
    }
}

fn resolve_conflict(a: &Value, b: &Value) -> Value {
    // Prefer object > array > string > number > bool > null.
    fn rank(v: &Value) -> u8 {
        match v {
            Value::Object(_) => 6,
            Value::Array(_) => 5,
            Value::String(_) => 4,
            Value::Number(_) => 3,
            Value::Bool(_) => 2,
            Value::Null => 1,
        }
    }
    if rank(a) >= rank(b) {
        a.clone()
    } else {
        b.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn merge_objects_deep() {
        let a = json!({"x": 1, "nested": {"a": 1}});
        let b = json!({"x": 2, "nested": {"b": 2}});
        let merged = merge_values(a, b, false).unwrap();
        assert_eq!(merged, json!({"x": 2, "nested": {"a": 1, "b": 2}}));
    }

    #[test]
    fn merge_arrays_concat() {
        let a = json!([1, 2]);
        let b = json!([3, 4]);
        let merged = merge_values(a, b, false).unwrap();
        assert_eq!(merged, json!([1, 2, 3, 4]));
    }

    #[test]
    fn conflict_prefers_string_over_number() {
        let a = json!(42);
        let b = json!("hello");
        let merged = merge_values(a, b, false).unwrap();
        assert_eq!(merged, json!("hello"));
    }

    #[test]
    fn strict_conflict_fails() {
        let a = json!(42);
        let b = json!("hello");
        assert!(merge_values(a, b, true).is_err());
    }
}
