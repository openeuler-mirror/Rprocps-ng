pub fn ensure_compat() {}

pub fn container_env_enabled() -> bool {
    std::env::var_os("PROCPS_CONTAINER").is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn env_enabled_and_disabled() {
        std::env::remove_var("PROCPS_CONTAINER");
        assert!(!container_env_enabled());

        std::env::set_var("PROCPS_CONTAINER", "1");
        assert!(container_env_enabled());

        std::env::remove_var("PROCPS_CONTAINER");
        assert!(!container_env_enabled());
    }
}