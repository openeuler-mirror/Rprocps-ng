pub fn ensure_compat() {}

pub fn container_env_enabled() -> bool {
    std::env::var_os("PROCPS_CONTAINER").is_some()
}