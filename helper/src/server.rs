//! Answers the app's requests, one thread per connection.

use std::{
    io,
    net::{TcpListener, TcpStream},
    sync::Arc,
    thread,
};

use crate::{
    messages::{self, Reply, Request},
    peer,
    relay::relay,
    vm::VmHost,
};

/// Serves the app with package name `app`, and root, until the helper is stopped.
pub fn run(listener: TcpListener, app: &str, host: Arc<VmHost>) {
    for connection in listener.incoming() {
        let (app, host) = (app.to_string(), host.clone());
        match connection {
            Ok(stream) => {
                thread::spawn(move || {
                    if let Err(error) = serve(stream, &app, &host) {
                        eprintln!("Connection failed: {error}");
                    }
                });
            }
            Err(error) => eprintln!("Cannot accept a connection: {error}"),
        }
    }
}

/// Answers requests on one connection until the app closes it.
fn serve(mut stream: TcpStream, app: &str, host: &VmHost) -> io::Result<()> {
    stream.set_nodelay(true)?;
    let uid = peer::uid(&stream)?;
    if uid != 0 && peer::app_uid(app) != Some(uid) {
        eprintln!("Refused uid {uid}");
        let message = format!("The helper does not serve uid {uid}");
        return messages::write(&mut stream, &Reply::Error { message });
    }
    while let Some(request) = messages::read(&mut stream)? {
        let result = match request {
            Request::Status => Ok(Reply::Status {
                running: host.is_running(),
                unavailable: host.unavailable(),
            }),
            Request::Start { memory_mib, cpus } => {
                host.start(memory_mib, cpus).map(|()| Reply::Done {})
            }
            Request::Stop => host.stop().map(|()| Reply::Done {}),
            Request::Connect => match host.connect() {
                Ok(payload) => {
                    messages::write(&mut stream, &Reply::Done {})?;
                    return relay(stream, payload);
                }
                Err(message) => Err(message),
            },
        };
        let reply = result.unwrap_or_else(|message| Reply::Error { message });
        messages::write(&mut stream, &reply)?;
    }
    Ok(())
}
