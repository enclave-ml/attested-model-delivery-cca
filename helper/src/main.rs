//! Starts the realm for the app. Creating a realm needs root and OpenCCA's kvmtool, so an
//! app cannot do it: it asks this helper over loopback TCP (docs/helper-messages.md).

mod messages;
mod peer;
mod relay;
mod server;
mod vm;

use std::{net::TcpListener, path::PathBuf, process::exit, sync::Arc};

use vm::{Realm, VmHost};

const USAGE: &str = "usage: realm-helper --app PACKAGE [--dir DIR] [--port PORT] [--cid CID]
                    [--host-cpus LIST]

  --app        package name of the only app that may use the helper (root always may)
  --dir        folder with lkvm, Image and initramfs.cpio, by default the current one
  --port       loopback TCP port, 5100 by default
  --cid        the realm's vsock address, 100 by default
  --host-cpus  the phone's CPUs that run the realm, for example 4-7; any by default";

struct Options {
    app: String,
    dir: PathBuf,
    port: u16,
    cid: u32,
    host_cpus: Option<String>,
}

fn parse(mut args: impl Iterator<Item = String>) -> Result<Options, String> {
    let (mut app, mut dir, mut port, mut cid) = (None, PathBuf::from("."), 5100, 100);
    let mut host_cpus = None;
    while let Some(name) = args.next() {
        let value = args.next().ok_or(format!("{name} needs a value"))?;
        let invalid = |_| format!("{name}: {value} is not a valid number");
        match name.as_str() {
            "--app" => app = Some(value),
            "--dir" => dir = PathBuf::from(value),
            "--port" => port = value.parse().map_err(invalid)?,
            "--cid" => cid = value.parse().map_err(invalid)?,
            "--host-cpus" => host_cpus = Some(value),
            _ => return Err(format!("unknown option {name}")),
        }
    }
    // 0 to 2 are reserved for the hypervisor, loopback and the host.
    if cid < 3 {
        return Err("--cid must be 3 or more".to_string());
    }
    let app = app.ok_or("--app is required")?;
    Ok(Options {
        app,
        dir,
        port,
        cid,
        host_cpus,
    })
}

fn main() {
    let options = parse(std::env::args().skip(1)).unwrap_or_else(|error| {
        eprintln!("{error}\n{USAGE}");
        exit(2);
    });
    let listener = TcpListener::bind(("127.0.0.1", options.port)).unwrap_or_else(|error| {
        eprintln!("Cannot listen on port {}: {error}", options.port);
        exit(1);
    });
    println!("Serving {} on 127.0.0.1:{}", options.app, options.port);
    let host = VmHost::new(Realm {
        dir: options.dir,
        cid: options.cid,
        host_cpus: options.host_cpus,
    });
    server::run(listener, &options.app, Arc::new(host));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_all(args: &[&str]) -> Result<Options, String> {
        parse(args.iter().map(|a| a.to_string()))
    }

    #[test]
    fn reads_options() {
        let options = parse_all(&["--app", "org.example.app", "--port", "5200"]).unwrap();
        assert_eq!(
            (options.app.as_str(), options.port, options.cid),
            ("org.example.app", 5200, 100)
        );
    }

    #[test]
    fn refuses_bad_options() {
        let bad: [&[&str]; 5] = [
            &[],
            &["--app"],
            &["--app", "org.example.app", "--port", "http"],
            &["--app", "org.example.app", "--cid", "2"],
            &["--app", "org.example.app", "--other", "2"],
        ];
        assert!(bad.iter().all(|args| parse_all(args).is_err()));
    }
}
