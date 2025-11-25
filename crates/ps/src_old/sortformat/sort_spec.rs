pub fn parse_sort_specs(keys: &[String]) -> Vec<(String, bool)> {
    let mut specs: Vec<(String, bool)> = Vec::new();
    for k in keys {
        for part in k.split(',') {
            if part.is_empty() {
                continue;
            }
            let (asc, name) = if let Some(rest) = part.strip_prefix('+') {
                (true, rest.to_string())
            } else if let Some(rest) = part.strip_prefix('-') {
                (false, rest.to_string())
            } else {
                (true, part.to_string())
            };
            specs.push((name.to_lowercase(), asc));
        }
    }
    specs
}