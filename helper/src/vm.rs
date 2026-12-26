//! Runs the realm as one kvmtool process.

use std::{
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::Mutex,
    time::Instant,
};

use vsock::VsockStream;

/// The payload's vsock port.
const PAYLOAD_PORT: u32 = 5555;

/// The realm's files and address. The files, memory size and CPU count are measured, so
/// changing them gives the realm another RIM (docs/policy.md).
pub struct Realm {
    /// Folder with `lkvm`, `Image` and `initramfs.cpio`.
    pub dir: PathBuf,
    /// The realm's vsock address.
    pub cid: u32,
    /// The phone's CPUs that run the realm. Not measured.
    pub host_cpus: Option<String>,
}

impl Realm {
    fn command(&self, memory_mib: u32, cpus: u32) -> Command {
        let mut command = Command::new(self.dir.join("lkvm"));
        command
            .args(["run", "--name", "private-model"])
            .args(["--realm", "--restricted_mem", "--disable-sve"])
            .args(["-c", &cpus.to_string()])
            .args(["-m", &memory_mib.to_string()])
            .arg("-k")
            .arg(self.dir.join("Image"))
            .arg("-i")
            .arg(self.dir.join("initramfs.cpio"))
            .args(["--console", "serial", "-p", "console=ttyS0"])
            // The realm has no network: it is reached only through vsock.
            .args(["-n", "mode=none"])
            .args(["--vsock", &self.cid.to_string()])
            // kvmtool keeps its control sockets in $HOME/.lkvm.
            .env("HOME", &self.dir)
            .stdin(Stdio::null());
        if let Some(host_cpus) = &self.host_cpus {
            command.args(["--vcpu-affinity", host_cpus]);
        }
        command
    }
}

/// The one realm that the helper manages.
pub struct VmHost {
    realm: Realm,
    /// The latest kvmtool process, which may have ended.
    process: Mutex<Option<Child>>,
}

impl VmHost {
    pub fn new(realm: Realm) -> Self {
        Self {
            realm,
            process: Mutex::new(None),
        }
    }

    /// Why this phone cannot run the realm, or `None` if it can.
    pub fn unavailable(&self) -> Option<String> {
        if !Path::new("/dev/kvm").exists() {
            return Some("This phone has no /dev/kvm".to_string());
        }
        ["lkvm", "Image", "initramfs.cpio"]
            .iter()
            .find(|file| !self.realm.dir.join(file).is_file())
            .map(|file| format!("No {file} in {}", self.realm.dir.display()))
    }

    pub fn is_running(&self) -> bool {
        is_alive(&mut self.process.lock().unwrap())
    }

    /// Starts the realm. Returns before its payload answers.
    pub fn start(&self, memory_mib: u32, cpus: u32) -> Result<(), String> {
        let mut process = self.process.lock().unwrap();
        if is_alive(&mut process) {
            return Err("The realm is already running".to_string());
        }
        if let Some(reason) = self.unavailable() {
            return Err(reason);
        }
        let child = self
            .realm
            .command(memory_mib, cpus)
            .spawn()
            .map_err(|error| format!("Cannot start kvmtool: {error}"))?;
        println!("Realm started: {memory_mib} MiB, {cpus} CPUs");
        *process = Some(child);
        Ok(())
    }

    /// Stops the realm. Its memory, with the model, is released.
    pub fn stop(&self) -> Result<(), String> {
        let mut process = self.process.lock().unwrap();
        // Once the process has ended, its id may belong to another one.
        if is_alive(&mut process) {
            let child = process.as_mut().expect("a running process");
            let started = Instant::now();
            unsafe { libc::kill(child.id() as libc::pid_t, libc::SIGTERM) };
            child
                .wait()
                .map_err(|error| format!("Cannot stop kvmtool: {error}"))?;
            println!("Realm stopped in {:.1} s", started.elapsed().as_secs_f32());
        }
        *process = None;
        Ok(())
    }

    /// Connects to the payload. Fails while the realm is still booting.
    pub fn connect(&self) -> Result<VsockStream, String> {
        if !self.is_running() {
            return Err("The realm is not running".to_string());
        }
        VsockStream::connect_with_cid_port(self.realm.cid, PAYLOAD_PORT)
            .map_err(|error| format!("The payload does not answer: {error}"))
    }
}

fn is_alive(process: &mut Option<Child>) -> bool {
    process
        .as_mut()
        .is_some_and(|child| matches!(child.try_wait(), Ok(None)))
}
