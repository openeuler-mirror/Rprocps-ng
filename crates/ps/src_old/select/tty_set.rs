pub fn update_available_ttys(tty: &String, available_ttys: &mut Vec<String>) {
    if tty != "?" && available_ttys.binary_search(tty).is_err() {
        available_ttys.push(tty.clone());
        available_ttys.sort_unstable();
    }
}