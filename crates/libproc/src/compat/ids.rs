#[cfg(target_os = "linux")]
pub fn gid_by_name(name: &str) -> Option<u32> {
    use std::ffi::CString;
    unsafe {
        let c = CString::new(name).ok()?;
        let ent = libc::getgrnam(c.as_ptr());
        if ent.is_null() {
            None
        } else {
            Some((*ent).gr_gid as u32)
        }
    }
}

#[cfg(not(target_os = "linux"))]
pub fn gid_by_name(_name: &str) -> Option<u32> {
    None
}

#[cfg(target_os = "linux")]
pub fn uid_by_name(name: &str) -> Option<u32> {
    use std::ffi::CString;
    unsafe {
        let c = CString::new(name).ok()?;
        let ent = libc::getpwnam(c.as_ptr());
        if ent.is_null() {
            None
        } else {
            Some((*ent).pw_uid as u32)
        }
    }
}

#[cfg(not(target_os = "linux"))]
pub fn uid_by_name(_name: &str) -> Option<u32> {
    None
}
