//! The payload's request loop: accepts one host connection at a time over vsock and
//! answers its requests in order.

use std::{
    io::{Read, Write},
    path::Path,
};

use p256::{ecdsa::VerifyingKey, pkcs8::DecodePublicKey};
use serde_bytes::ByteBuf;
use vsock::{VsockListener, VMADDR_CID_ANY};

use crate::{
    cca,
    delivery::{bound_challenge, Delivery},
    engine::{Engine, Sampling, DEFAULT_MAX_TOKENS},
    init,
    messages::{self, Reply, Request},
    storage::{self, VerifiedModel},
};

/// The only port that `adb forward` can reach in a VM.
const PORT: u32 = 5555;
const MAX_NONCE_BYTES: usize = 64;
const MAX_PROMPT_BYTES: usize = 64 * 1024;
/// The owner's public key (PEM). The initramfs is measured, so the key is too.
const OWNER_KEY: &str = "/owner.pub";

struct Payload {
    engine: Engine,
    delivery: Delivery,
    /// The key that signs manifests and releases, or why it could not be read.
    owner: Result<VerifyingKey, String>,
}

impl Payload {
    fn new() -> Self {
        let owner = load_owner_key();
        if let Err(message) = &owner {
            error!("{message}");
        }
        Self {
            engine: Engine::new(),
            delivery: Delivery::Idle,
            owner,
        }
    }

    /// Answers requests on one connection until the host closes it.
    fn serve(&mut self, stream: &mut (impl Read + Write)) {
        loop {
            let request = match messages::read(stream) {
                Ok(Some(request)) => request,
                Ok(None) => return,
                Err(error) => {
                    // The stream may be out of step, so close it.
                    error!("Invalid request: {error}");
                    let message = "invalid request".to_string();
                    send(stream, Reply::Error { message });
                    return;
                }
            };
            let reply = match self.handle(request, stream) {
                Ok(reply) => reply,
                Err(message) => {
                    error!("{message}");
                    Reply::Error { message }
                }
            };
            send(stream, reply);
        }
    }

    fn handle(&mut self, request: Request, stream: &mut impl Write) -> Result<Reply, String> {
        match request {
            Request::Ready => Ok(Reply::Done {}),
            Request::Attest { nonce } => self.attest(&nonce),
            Request::Provision { manifest, release } => {
                let owner = self.owner.as_ref().map_err(Clone::clone)?;
                let (next_index, model) = self.delivery.provision(
                    &manifest,
                    &release,
                    owner,
                    Path::new(init::MODEL_DIR),
                )?;
                if let Some(model) = model {
                    self.load(model)?;
                }
                Ok(Reply::NextChunk { next_index })
            }
            Request::Chunk {
                index,
                final_chunk,
                ciphertext,
            } => {
                let (next_index, model) = self.delivery.chunk(index, final_chunk, &ciphertext)?;
                if let Some(model) = model {
                    self.load(model)?;
                }
                Ok(Reply::NextChunk { next_index })
            }
            Request::Prompt {
                prompt,
                max_tokens,
                temperature,
                top_k,
                top_p,
            } => {
                if prompt.is_empty() || prompt.len() > MAX_PROMPT_BYTES {
                    return Err("the prompt is empty or too large".to_string());
                }
                let max_tokens = max_tokens.unwrap_or(DEFAULT_MAX_TOKENS);
                let sampling = Sampling {
                    temperature,
                    top_k,
                    top_p,
                };
                self.engine
                    .generate(&prompt, max_tokens, &sampling, |text| {
                        let text = ByteBuf::from(text);
                        messages::write(stream, &Reply::Data { text })
                            .map_err(|e| format!("cannot send text: {e}"))
                    })?;
                Ok(Reply::Done {})
            }
            Request::Restore => Err("not implemented yet".to_string()),
        }
    }

    /// Loads the delivered model, then deletes its file to free that memory.
    fn load(&mut self, model: VerifiedModel) -> Result<(), String> {
        let result = self.engine.load(model);
        storage::remove(Path::new(init::MODEL_DIR))?;
        result
    }

    /// Makes a fresh key pair and attests C = SHA-256(N || e_pub).
    fn attest(&mut self, nonce: &[u8]) -> Result<Reply, String> {
        if nonce.is_empty() || nonce.len() > MAX_NONCE_BYTES {
            return Err("the nonce size is out of range".to_string());
        }
        let public_key = self.delivery.begin();
        let token = cca::attest(&bound_challenge(nonce, &public_key)).inspect_err(|_| {
            self.delivery = Delivery::Idle;
        })?;
        info!("Attested with a CCA token of {} bytes", token.len());
        Ok(Reply::Evidence {
            token: ByteBuf::from(token),
            public_key: ByteBuf::from(public_key),
        })
    }
}

fn load_owner_key() -> Result<VerifyingKey, String> {
    let pem = std::fs::read_to_string(OWNER_KEY)
        .map_err(|e| format!("cannot read the owner key {OWNER_KEY}: {e}"))?;
    VerifyingKey::from_public_key_pem(&pem)
        .map_err(|_| format!("{OWNER_KEY} is not a P-256 public key"))
}

/// Sends a reply. A failure means the host has gone, so it is only logged.
fn send(stream: &mut impl Write, reply: Reply) {
    if let Err(error) = messages::write(stream, &reply) {
        error!("Cannot send a reply: {error}");
    }
}

/// Serves the host until the realm stops.
pub fn run() -> Result<(), String> {
    init::mount_all().map_err(|e| format!("cannot mount the file systems: {e}"))?;
    let listener = VsockListener::bind_with_cid_port(VMADDR_CID_ANY, PORT)
        .map_err(|e| format!("cannot listen on port {PORT}: {e}"))?;
    let mut payload = Payload::new();
    info!("Listening on vsock port {PORT}");
    loop {
        match listener.accept() {
            Ok((mut stream, _)) => payload.serve(&mut stream),
            Err(error) => error!("Cannot accept a connection: {error}"),
        }
    }
}
