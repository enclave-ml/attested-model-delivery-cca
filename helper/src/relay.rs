//! Copies bytes between the app's connection and the payload's, in both directions.

use std::{
    io::{self, Read, Write},
    net::{Shutdown, TcpStream},
    thread,
};

use vsock::VsockStream;

/// Relays until either side closes its connection.
pub fn relay(app: TcpStream, payload: VsockStream) -> io::Result<()> {
    let (app_copy, payload_copy) = (app.try_clone()?, payload.try_clone()?);
    let to_payload = thread::spawn(move || {
        copy(&app_copy, &payload_copy);
        close(&app_copy, &payload_copy);
    });
    copy(&payload, &app);
    close(&app, &payload);
    let _ = to_payload.join();
    Ok(())
}

/// Copies until `from` ends or `to` fails.
fn copy(mut from: impl Read, mut to: impl Write) {
    let mut buffer = vec![0; 256 * 1024];
    while let Ok(length @ 1..) = from.read(&mut buffer) {
        if to.write_all(&buffer[..length]).is_err() {
            break;
        }
    }
}

/// Closes both connections, which also ends the copy in the other direction.
fn close(app: &TcpStream, payload: &VsockStream) {
    let _ = app.shutdown(Shutdown::Both);
    let _ = payload.shutdown(Shutdown::Both);
}
