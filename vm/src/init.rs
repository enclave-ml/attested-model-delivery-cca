//! What the payload does first as `/init`: mounting the file systems it needs.

use std::{ffi::CString, fs, io};

/// Where the model is kept. It is realm memory, so it is gone when the realm stops.
pub const MODEL_DIR: &str = "/model";

/// File system type, mount point and options.
const MOUNTS: [(&str, &str, &str); 4] = [
    ("devtmpfs", "/dev", "mode=0755"),
    ("sysfs", "/sys", ""),
    ("configfs", "/sys/kernel/config", ""),
    ("tmpfs", MODEL_DIR, "mode=0700"),
];

pub fn mount_all() -> io::Result<()> {
    for (kind, target, options) in MOUNTS {
        fs::create_dir_all(target)?;
        mount(kind, target, options)?;
    }
    Ok(())
}

fn mount(kind: &str, target: &str, options: &str) -> io::Result<()> {
    let kind = CString::new(kind)?;
    let target = CString::new(target)?;
    let options = CString::new(options)?;
    let flags = libc::MS_NOSUID | libc::MS_NOEXEC;
    let result = unsafe {
        libc::mount(
            kind.as_ptr(),
            target.as_ptr(),
            kind.as_ptr(),
            flags,
            options.as_ptr().cast(),
        )
    };
    if result != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}
