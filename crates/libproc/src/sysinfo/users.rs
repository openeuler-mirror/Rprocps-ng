#[cfg(target_os = "linux")]
use crate::errors::Result;
#[cfg(not(target_os = "linux"))]
use crate::errors::{Error, Result};

#[cfg(target_os = "linux")]
pub fn users() -> Result<u32> {
    unsafe {
        libc::setutxent();
        let mut count: u32 = 0;
        loop {
            let ent = libc::getutxent();
            if ent.is_null() {
                break;
            }
            if (*ent).ut_type == (libc::USER_PROCESS as libc::c_short) {
                count = count.saturating_add(1);
            }
        }
        libc::endutxent();
        Ok(count)
    }
}

#[cfg(not(target_os = "linux"))]
pub fn users() -> Result<u32> {
    Err(Error::NotImplemented)
}
