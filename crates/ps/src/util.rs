pub fn tty_display(name: &Option<String>) -> String {
    match name {
        Some(s) => {
            if let Some(rest) = s.strip_prefix("/dev/") {
                rest.to_string()
            } else {
                s.clone()
            }
        }
        None => "?".to_string(),
    }
}

pub fn update_available_ttys(tty: &String, available_ttys: &mut Vec<String>) {
    if tty != "?" && available_ttys.binary_search(tty).is_err() {
        available_ttys.push(tty.clone());
        available_ttys.sort_unstable();
    }
}
