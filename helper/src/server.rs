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

/// Serves `allow_uid` and root until the helper is stopped.
pub fn run(listener: TcpListener, allow_uid: u32, host: Arc<VmHost>) {
    for connection in listener.incoming() {
        let host = host.clone();
        match connection {
            Ok(stream) => {
                thread::spawn(move || {
                    if let Err(error) = serve(stream, allow_uid, &host) {
                        eprintln!("Connection failed: {error}");
                    }
                });
            }
            Err(error) => eprintln!("Cannot accept a connection: {error}"),
        }
    }
}

/// Answers requests on one connection until the app closes it.
fn serve(mut stream: TcpStream, allow_uid: u32, host: &VmHost) -> io::Result<()> {
    stream.set_nodelay(true)?;
    let uid = peer::uid(&stream)?;
    if uid != allow_uid && uid != 0 {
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
