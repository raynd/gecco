//! Stable slash-path and segment normalization.

pub(super) fn normalize_path(name: &str) -> String {
    name.split('/')
        .map(normalize_segment)
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(".")
}

pub(super) fn normalize_segment(segment: &str) -> String {
    let mut out = String::new();
    let mut prev_dash = false;

    for ch in segment.trim().chars() {
        if ch.is_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            prev_dash = false;
        } else if !prev_dash && !out.is_empty() {
            out.push('-');
            prev_dash = true;
        }
    }

    while out.ends_with('-') {
        out.pop();
    }

    out
}
