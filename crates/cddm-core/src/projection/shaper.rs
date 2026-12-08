#![forbid(unsafe_code)]

use super::{ProjectionMeta, ProjectionOptions};
use serde_json::{Map, Value, json};

/// Builds a contextual `next_step` hint when output items or fields were omitted.
pub fn build_next_step_hint(meta: &ProjectionMeta) -> Option<String> {
    if !meta.truncated && meta.omitted_reasons.is_empty() {
        return None;
    }
    Some(
        "Re-run with detail='full', increase top_k/max_bytes, or narrow via file_glob / cluster_id / rule_id / min_severity."
            .to_string(),
    )
}

/// Applies field selection (`fields`) and hard byte-budget trimming (`max_bytes`) while keeping
/// fail-closed `_meta` telemetry synchronized with the final serialized payload.
pub fn apply_fields_and_budget(
    mut payload: Value,
    primary_list_key: Option<&str>,
    secondary_list_keys: &[&str],
    mut meta: ProjectionMeta,
    opts: &ProjectionOptions,
) -> Value {
    if let Some(ref requested_fields) = opts.fields
        && !requested_fields.is_empty()
    {
        apply_field_projection(&mut payload, primary_list_key, requested_fields, &mut meta);
    }

    if let Some(key) = primary_list_key
        && let Some(arr) = payload.get(key).and_then(|v| v.as_array())
    {
        meta.returned_count = arr.len();
    }

    let budget = opts.effective_max_bytes();
    meta.max_bytes = budget;
    if meta.truncated && meta.next_step.is_none() {
        meta.next_step = build_next_step_hint(&meta);
    }

    write_meta(&mut payload, &meta);
    let mut serialized = serde_json::to_string_pretty(&payload).unwrap_or_default();

    if budget > 0 && serialized.len() > budget {
        meta.truncated = true;
        meta.add_reason("max_bytes_budget");
        meta.next_step = build_next_step_hint(&meta);
        write_meta(&mut payload, &meta);

        if let Some(key) = primary_list_key {
            trim_array_to_budget(&mut payload, key, budget, &mut meta, true);
        }
        serialized = serde_json::to_string_pretty(&payload).unwrap_or_default();

        if serialized.len() > budget {
            for sec_key in secondary_list_keys {
                if serialized.len() <= budget {
                    break;
                }
                trim_array_to_budget(&mut payload, sec_key, budget, &mut meta, false);
                serialized = serde_json::to_string_pretty(&payload).unwrap_or_default();
            }
        }
    }

    // Two-pass exact returned_bytes synchronization so `_meta.returned_bytes` matches final length.
    meta.returned_bytes = serialized.len();
    write_meta(&mut payload, &meta);
    let final_serialized = serde_json::to_string_pretty(&payload).unwrap_or_default();
    if final_serialized.len() != meta.returned_bytes {
        meta.returned_bytes = final_serialized.len();
        write_meta(&mut payload, &meta);
    }

    payload
}

fn write_meta(payload: &mut Value, meta: &ProjectionMeta) {
    if let Some(obj) = payload.as_object_mut() {
        obj.insert(
            "_meta".to_string(),
            serde_json::to_value(meta).unwrap_or_else(|_| json!({})),
        );
    }
}

fn apply_field_projection(
    payload: &mut Value,
    primary_list_key: Option<&str>,
    requested_fields: &[String],
    meta: &mut ProjectionMeta,
) {
    let Some(obj) = payload.as_object_mut() else {
        return;
    };

    let field_set: std::collections::HashSet<&str> =
        requested_fields.iter().map(|s| s.trim()).collect();

    let mut primary_has_matching_item_keys = false;
    if let Some(key) = primary_list_key
        && let Some(arr) = obj.get(key).and_then(|v| v.as_array())
    {
        primary_has_matching_item_keys = arr.iter().any(|item| {
            item.as_object()
                .is_some_and(|item_obj| item_obj.keys().any(|k| field_set.contains(k.as_str())))
        });
    }

    let original_top_keys: Vec<String> = obj.keys().cloned().collect();
    let mut stripped_any = false;

    for key in original_top_keys {
        if key == "_meta" || key == "summary_mode" {
            continue;
        }
        let keep_as_primary = primary_list_key == Some(key.as_str())
            && (field_set.contains(key.as_str()) || primary_has_matching_item_keys);
        if !field_set.contains(key.as_str()) && !keep_as_primary {
            obj.remove(&key);
            stripped_any = true;
        }
    }

    if let Some(key) = primary_list_key
        && primary_has_matching_item_keys
        && let Some(arr) = obj.get_mut(key).and_then(|v| v.as_array_mut())
    {
        for item in arr.iter_mut() {
            if let Some(item_obj) = item.as_object_mut() {
                let item_keys: Vec<String> = item_obj.keys().cloned().collect();
                for ik in item_keys {
                    if !field_set.contains(ik.as_str()) {
                        item_obj.remove(&ik);
                        stripped_any = true;
                    }
                }
            }
        }
    }

    if stripped_any {
        meta.add_reason("field_projection");
    }
}

fn trim_array_to_budget(
    payload: &mut Value,
    key: &str,
    budget: usize,
    meta: &mut ProjectionMeta,
    is_primary: bool,
) {
    loop {
        let len_now = payload
            .get(key)
            .and_then(|v| v.as_array())
            .map_or(0, Vec::len);
        if len_now == 0 {
            break;
        }

        let current_bytes = serde_json::to_string_pretty(payload)
            .map(|s| s.len())
            .unwrap_or(0);
        if current_bytes <= budget {
            break;
        }

        let drop_count = if len_now > 16 { len_now / 2 } else { 1 };
        if let Some(arr) = payload.get_mut(key).and_then(|v| v.as_array_mut()) {
            let new_len = arr.len().saturating_sub(drop_count);
            arr.truncate(new_len);
            if is_primary {
                meta.returned_count = new_len;
            }
        }
        if is_primary {
            write_meta(payload, meta);
        }
    }
}

/// Inserts a key-value pair into a JSON object map when building custom projected payloads.
pub fn insert_json_field(map: &mut Map<String, Value>, key: &str, val: Value) {
    map.insert(key.to_string(), val);
}
