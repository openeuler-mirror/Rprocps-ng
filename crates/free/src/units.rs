use crate::cli::Cli;
use libproc::sysinfo::memory;

#[derive(Clone, Debug)]
pub enum Unit {
    Bytes,
    Kibi,
    Mebi,
    Gibi,
    Kilo,
    Mega,
    Giga,
    Tera,
    Peta,
    Tebi,
    Pebi,
}

pub fn selected_unit(cli: &Cli) -> Option<Unit> {
    if cli.bytes {
        return Some(Unit::Bytes);
    }
    if cli.kilo {
        return Some(Unit::Kilo);
    }
    if cli.mega {
        return Some(Unit::Mega);
    }
    if cli.giga {
        return Some(Unit::Giga);
    }
    if cli.tera {
        return Some(Unit::Tera);
    }
    if cli.peta {
        return Some(Unit::Peta);
    }

    if cli.si {
        if cli.kibi {
            return Some(Unit::Kilo);
        }
        if cli.mebi {
            return Some(Unit::Mega);
        }
        if cli.gibi {
            return Some(Unit::Giga);
        }
        if cli.tebi {
            return Some(Unit::Tera);
        }
        if cli.pebi {
            return Some(Unit::Peta);
        }
    }

    if cli.kibi {
        return Some(Unit::Kibi);
    }
    if cli.mebi {
        return Some(Unit::Mebi);
    }
    if cli.gibi {
        return Some(Unit::Gibi);
    }
    if cli.tebi {
        return Some(Unit::Tebi);
    }
    if cli.pebi {
        return Some(Unit::Pebi);
    }

    if cli.si {
        return Some(Unit::Kilo);
    }
    None
}

pub fn apply_unit(stats: &mut memory::MemoryStats, unit: Option<Unit>) {
    fn scale(v: u64, num: u64, den: u64) -> u64 {
        v.saturating_mul(num) / den
    }
    match unit {
        Some(Unit::Bytes) => {
            stats.total = scale(stats.total, 1024, 1);
            stats.used = scale(stats.used, 1024, 1);
            stats.free = scale(stats.free, 1024, 1);
            stats.shared = scale(stats.shared, 1024, 1);
            stats.buff_cache = scale(stats.buff_cache, 1024, 1);
            stats.available = scale(stats.available, 1024, 1);
            stats.swap_total = scale(stats.swap_total, 1024, 1);
            stats.swap_used = scale(stats.swap_used, 1024, 1);
            stats.swap_free = scale(stats.swap_free, 1024, 1);
        }
        Some(Unit::Kilo) => {
            stats.total = scale(stats.total, 1024, 1000);
            stats.used = scale(stats.used, 1024, 1000);
            stats.free = scale(stats.free, 1024, 1000);
            stats.shared = scale(stats.shared, 1024, 1000);
            stats.buff_cache = scale(stats.buff_cache, 1024, 1000);
            stats.available = scale(stats.available, 1024, 1000);
            stats.swap_total = scale(stats.swap_total, 1024, 1000);
            stats.swap_used = scale(stats.swap_used, 1024, 1000);
            stats.swap_free = scale(stats.swap_free, 1024, 1000);
        }
        Some(Unit::Mega) => {
            stats.total = scale(stats.total, 1024, 1_000_000);
            stats.used = scale(stats.used, 1024, 1_000_000);
            stats.free = scale(stats.free, 1024, 1_000_000);
            stats.shared = scale(stats.shared, 1024, 1_000_000);
            stats.buff_cache = scale(stats.buff_cache, 1024, 1_000_000);
            stats.available = scale(stats.available, 1024, 1_000_000);
            stats.swap_total = scale(stats.swap_total, 1024, 1_000_000);
            stats.swap_used = scale(stats.swap_used, 1024, 1_000_000);
            stats.swap_free = scale(stats.swap_free, 1024, 1_000_000);
        }
        Some(Unit::Giga) => {
            stats.total = scale(stats.total, 1024, 1_000_000_000);
            stats.used = scale(stats.used, 1024, 1_000_000_000);
            stats.free = scale(stats.free, 1024, 1_000_000_000);
            stats.shared = scale(stats.shared, 1024, 1_000_000_000);
            stats.buff_cache = scale(stats.buff_cache, 1024, 1_000_000_000);
            stats.available = scale(stats.available, 1024, 1_000_000_000);
            stats.swap_total = scale(stats.swap_total, 1024, 1_000_000_000);
            stats.swap_used = scale(stats.swap_used, 1024, 1_000_000_000);
            stats.swap_free = scale(stats.swap_free, 1024, 1_000_000_000);
        }
        Some(Unit::Tera) => {
            stats.total = scale(stats.total, 1024, 1_000_000_000_000);
            stats.used = scale(stats.used, 1024, 1_000_000_000_000);
            stats.free = scale(stats.free, 1024, 1_000_000_000_000);
            stats.shared = scale(stats.shared, 1024, 1_000_000_000_000);
            stats.buff_cache = scale(stats.buff_cache, 1024, 1_000_000_000_000);
            stats.available = scale(stats.available, 1024, 1_000_000_000_000);
            stats.swap_total = scale(stats.swap_total, 1024, 1_000_000_000_000);
            stats.swap_used = scale(stats.swap_used, 1024, 1_000_000_000_000);
            stats.swap_free = scale(stats.swap_free, 1024, 1_000_000_000_000);
        }
        Some(Unit::Peta) => {
            stats.total = scale(stats.total, 1024, 1_000_000_000_000_000);
            stats.used = scale(stats.used, 1024, 1_000_000_000_000_000);
            stats.free = scale(stats.free, 1024, 1_000_000_000_000_000);
            stats.shared = scale(stats.shared, 1024, 1_000_000_000_000_000);
            stats.buff_cache = scale(stats.buff_cache, 1024, 1_000_000_000_000_000);
            stats.available = scale(stats.available, 1024, 1_000_000_000_000_000);
            stats.swap_total = scale(stats.swap_total, 1024, 1_000_000_000_000_000);
            stats.swap_used = scale(stats.swap_used, 1024, 1_000_000_000_000_000);
            stats.swap_free = scale(stats.swap_free, 1024, 1_000_000_000_000_000);
        }
        Some(Unit::Kibi) => {}
        Some(Unit::Mebi) => {
            stats.total /= 1024;
            stats.used /= 1024;
            stats.free /= 1024;
            stats.shared /= 1024;
            stats.buff_cache /= 1024;
            stats.available /= 1024;
            stats.swap_total /= 1024;
            stats.swap_used /= 1024;
            stats.swap_free /= 1024;
        }
        Some(Unit::Gibi) => {
            stats.total /= 1024 * 1024;
            stats.used /= 1024 * 1024;
            stats.free /= 1024 * 1024;
            stats.shared /= 1024 * 1024;
            stats.buff_cache /= 1024 * 1024;
            stats.available /= 1024 * 1024;
            stats.swap_total /= 1024 * 1024;
            stats.swap_used /= 1024 * 1024;
            stats.swap_free /= 1024 * 1024;
        }
        Some(Unit::Tebi) => {
            let denom = 1024 * 1024 * 1024;
            stats.total /= denom;
            stats.used /= denom;
            stats.free /= denom;
            stats.shared /= denom;
            stats.buff_cache /= denom;
            stats.available /= denom;
            stats.swap_total /= denom;
            stats.swap_used /= denom;
            stats.swap_free /= denom;
        }
        Some(Unit::Pebi) => {
            let denom = 1024_u64 * 1024 * 1024 * 1024;
            let denom = denom * 1024;
            stats.total /= denom;
            stats.used /= denom;
            stats.free /= denom;
            stats.shared /= denom;
            stats.buff_cache /= denom;
            stats.available /= denom;
            stats.swap_total /= denom;
            stats.swap_used /= denom;
            stats.swap_free /= denom;
        }
        _ => {}
    }
}

pub fn scale_value_kib(v: u64, unit: Option<Unit>) -> u64 {
    match unit {
        Some(Unit::Bytes) => v.saturating_mul(1024),
        Some(Unit::Kilo) => v.saturating_mul(1024) / 1000,
        Some(Unit::Mega) => v.saturating_mul(1024) / 1_000_000,
        Some(Unit::Giga) => v.saturating_mul(1024) / 1_000_000_000,
        Some(Unit::Tera) => v.saturating_mul(1024) / 1_000_000_000_000,
        Some(Unit::Peta) => v.saturating_mul(1024) / 1_000_000_000_000_000,
        Some(Unit::Kibi) => v,
        Some(Unit::Mebi) => v / 1024,
        Some(Unit::Gibi) => v / (1024 * 1024),
        Some(Unit::Tebi) => v / (1024 * 1024 * 1024),
        Some(Unit::Pebi) => v / (1024_u64 * 1024 * 1024 * 1024 * 1024),
        _ => v,
    }
}
