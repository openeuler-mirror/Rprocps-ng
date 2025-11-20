pub(super) const BSD_FLAGS_BASE: &[char] = &['a', 'r', 'T', 'x', 'c', 'e', 'n', 'S'];
pub(super) const BSD_FLAGS_KNOWN: &[char] = &[
    'a', 'r', 'T', 'x', 'c', 'e', 'n', 'S', 'p', 'q', 't', 'U', 'H', 'm', 'l',
];
pub(super) const BSD_FLAGS_FOR_K: &[char] = &[
    'a', 'r', 'T', 'x', 'c', 'e', 'H', 'm', 'l', 'p', 'q', 't', 'U',
];
pub(super) const BSD_FLAGS_STOP_U: &[char] = &['a', 'r', 'T', 'x', 'p', 'q', 't', 'U'];

pub(super) fn all_chars_in(s: &str, set: &[char]) -> bool {
    s.chars().all(|ch| set.contains(&ch))
}
pub(super) fn is_alpha_token(tok: &str) -> bool {
    tok.chars().all(|ch| ch.is_ascii_alphabetic())
}
pub(super) fn split_ints(tok: &str) -> Vec<i32> {
    let mut out = Vec::new();
    for part in tok.split(',') {
        if part.is_empty() {
            continue;
        }
        if let Ok(n) = part.parse::<i32>() {
            out.push(n);
        }
    }
    out
}
pub(super) fn split_strs(tok: &str) -> Vec<String> {
    let mut out = Vec::new();
    for part in tok.split(',') {
        if part.is_empty() {
            continue;
        }
        out.push(part.to_string());
    }
    out
}

pub(super) fn scan_list_after<F>(raw: &[String], pos: usize, mut f: F) -> (usize, bool, usize)
where
    F: FnMut(&str),
{
    let mut i = pos + 1;
    let mut count = 0usize;
    let mut any_comma = false;
    while i < raw.len() && !raw[i].starts_with('-') {
        let tok = &raw[i];
        if tok.contains(',') {
            any_comma = true;
        }
        f(tok);
        count += 1;
        i += 1;
    }
    (count, any_comma, i)
}

pub(super) fn scan_extras_after<F, P>(
    extras: &[String],
    pos: usize,
    stop: P,
    mut f: F,
) -> (usize, bool, usize)
where
    F: FnMut(&str),
    P: Fn(&str) -> bool,
{
    let mut i = pos + 1;
    let mut count = 0usize;
    let mut any_comma = false;
    while i < extras.len() {
        let t = &extras[i];
        if stop(t) {
            break;
        }
        if t.contains(',') {
            any_comma = true;
        }
        f(t);
        count += 1;
        i += 1;
    }
    (count, any_comma, i)
}
