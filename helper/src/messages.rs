//! Messages between the app and the helper: a u32 big-endian length, then one CBOR map with
//! a `type` field (docs/helper-messages.md).

use std::io::{self, Read, Write};

use serde::{Deserialize, Serialize};

const MAX_REQUEST_BYTES: usize = 1024;

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Request {
    /// Whether this phone can run the realm, and whether it is running.
    Status,
    /// Both settings are measured, so they are part of the RIM.
    Start {
        memory_mib: u32,
        cpus: u32,
    },
    Stop,
    /// After `ok`, this connection carries bytes to and from the payload.
    Connect,
}

#[derive(Debug, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Reply {
    #[serde(rename = "ok")]
    Done {},
    #[serde(rename = "ok")]
    Status {
        running: bool,
        /// Why no realm can run on this phone, or null if one can.
        unavailable: Option<String>,
    },
    Error {
        message: String,
    },
}

/// Reads the next request. `Ok(None)` once the app closes the connection.
pub fn read(reader: &mut impl Read) -> io::Result<Option<Request>> {
    let mut length = [0u8; 4];
    match reader.read_exact(&mut length) {
        Err(error) if error.kind() == io::ErrorKind::UnexpectedEof => return Ok(None),
        result => result?,
    }
    let length = u32::from_be_bytes(length) as usize;
    if length > MAX_REQUEST_BYTES {
        return Err(invalid("request too large"));
    }
    let mut body = vec![0u8; length];
    reader.read_exact(&mut body)?;
    ciborium::from_reader(body.as_slice())
        .map(Some)
        .map_err(invalid)
}

pub fn write(writer: &mut impl Write, reply: &Reply) -> io::Result<()> {
    let mut message = vec![0u8; 4];
    ciborium::into_writer(reply, &mut message).map_err(invalid)?;
    let length = (message.len() - 4) as u32;
    message[..4].copy_from_slice(&length.to_be_bytes());
    writer.write_all(&message)
}

fn invalid(error: impl ToString) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, error.to_string())
}
