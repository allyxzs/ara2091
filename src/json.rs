//! Minimal JSON helpers (no external crates): parse work objects, escape strings.
use crate::nucleo::Work;

pub fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn field_str(obj: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn field_num(obj: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let mut end = 0;
    for (j, c) in rest.char_indices() {
        if c.is_ascii_digit() || c == '.' || c == '-' {
            end = j + c.len_utf8();
        } else {
            break;
        }
    }
    rest[..end].parse().ok()
}

fn field_bool(obj: &str, key: &str) -> Option<bool> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    if rest.starts_with("true") {
        Some(true)
    } else if rest.starts_with("false") {
        Some(false)
    } else {
        None
    }
}

/// Parse {"works":[{...}, ...]} (also accepts a bare array).
pub fn parse_works(input: &str) -> Result<Vec<Work>, String> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut start: Option<usize> = None;
    for (i, c) in input.char_indices() {
        match c {
            '{' => {
                if depth == 1 {
                    start = Some(i);
                }
                depth += 1;
            }
            '}' => {
                depth -= 1;
                if depth == 1 {
                    if let Some(s) = start.take() {
                        let obj = &input[s..=i];
                        if let Some(title) = field_str(obj, "title") {
                            let num = |k: &str| {
                                field_num(obj, k).ok_or_else(|| format!("missing {}", k))
                            };
                            out.push(Work {
                                id: field_str(obj, "id")
                                    .unwrap_or_else(|| format!("W{}", out.len() + 1)),
                                title,
                                system_type: field_str(obj, "systemType")
                                    .ok_or("missing systemType")?,
                                human_input_pct: num("humanInputPct")?,
                                autonomy_pct: num("autonomyPct")?,
                                curation: num("curation")?,
                                iterations: num("iterations")?,
                                dataset_consent: num("datasetConsent")?,
                                disclosure: num("disclosure")?,
                                novelty: num("novelty")?,
                                craft: num("craft")?,
                                claims_sole_authorship: field_bool(
                                    obj,
                                    "claimsSoleAuthorship",
                                )
                                .ok_or("missing claimsSoleAuthorship")?,
                            });
                        }
                    }
                }
            }
            _ => {}
        }
    }
    if out.is_empty() {
        return Err("no works found".into());
    }
    Ok(out)
}
