//! CCA attestation, through the kernel's configfs interface (`CONFIG_ARM_CCA_GUEST`).

use std::{fs, io::ErrorKind, path::Path};

const REPORT: &str = "/sys/kernel/config/tsm/report/payload";
const CHALLENGE_BYTES: usize = 64;

/// Returns the RMM's token over `challenge`, padded with zeros to the 64 bytes it takes.
pub fn attest(challenge: &[u8; 32]) -> Result<Vec<u8>, String> {
    let report = Path::new(REPORT);
    match fs::create_dir(report) {
        Ok(()) => {}
        Err(e) if e.kind() == ErrorKind::AlreadyExists => {}
        Err(e) => return Err(format!("this VM offers no CCA attestation: {e}")),
    }
    let token = request(report, challenge);
    let _ = fs::remove_dir(report);
    token
}

fn request(report: &Path, challenge: &[u8; 32]) -> Result<Vec<u8>, String> {
    let mut padded = [0u8; CHALLENGE_BYTES];
    padded[..challenge.len()].copy_from_slice(challenge);
    fs::write(report.join("inblob"), padded)
        .map_err(|e| format!("cannot set the challenge: {e}"))?;
    let token = fs::read(report.join("outblob")).map_err(|e| format!("attestation failed: {e}"))?;
    if token.is_empty() {
        return Err("attestation returned no token".to_string());
    }
    Ok(token)
}
