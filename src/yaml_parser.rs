use serde_yaml::Value;
use std::fmt::Write;

fn format_key(key: &Value) -> String {
    match key {
        Value::String(s) => s.clone(),
        other => format!("{other:?}"),
    }
}

fn print_entry(key: &Value, val: &Value, indent: usize, out: &mut String) {
    let spacing = " ".repeat(indent);
    write!(out, "{}{}: ", spacing, format_key(key)).unwrap();

    match val {
        Value::String(s) => writeln!(out, "{:?}", s).unwrap(),
        Value::Number(n) => writeln!(out, "{}", n).unwrap(),
        Value::Bool(b) => writeln!(out, "{}", b).unwrap(),
        Value::Null => writeln!(out, "null").unwrap(),
        _ => {
            writeln!(out).unwrap();
            print_yaml(val, indent + 2, out);
        }
    }
}

pub fn print_yaml(data: &Value, indent: usize, output: &mut String) {
    let spacing = " ".repeat(indent);

    match data {
        Value::Mapping(mapping) => {
            let mut entries: Vec<_> = mapping.iter().collect();
            entries.sort_by(|(a, _), (b, _)| format_key(a).cmp(&format_key(b)));

            for (key, value) in entries {
                print_entry(key, value, indent, output);
            }
        }

        Value::Sequence(sequence) => {
            for value in sequence {
                writeln!(output, "{}-", spacing).unwrap();
                print_yaml(value, indent + 2, output);
            }
        }

        Value::String(s) => writeln!(output, "{}{:?}", spacing, s).unwrap(),
        Value::Number(n) => writeln!(output, "{}{}", spacing, n).unwrap(),
        Value::Bool(b) => writeln!(output, "{}{}", spacing, b).unwrap(),
        Value::Null => writeln!(output, "{}null", spacing).unwrap(),
        _ => {}
    }
}

pub fn upsert_yaml(base: &mut Value, overlay: &Value) {
    match (base, overlay) {
        (Value::Mapping(base_map), Value::Mapping(overlay_map)) => {
            for (k, v) in overlay_map {
                match base_map.get_mut(k) {
                    Some(existing) => upsert_yaml(existing, v),
                    None => {
                        base_map.insert(k.clone(), v.clone());
                    }
                }
            }
        }
        // For non-mappings (scalars, sequences, or mismatched types),
        // `overlay` replaces `base`.
        (base_val, overlay_val) => {
            *base_val = overlay_val.clone();
        }
    }
}
