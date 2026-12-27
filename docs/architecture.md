# How it works

Each part has its own folder:

![The parts and the messages between them](images/architecture.svg)

The numbers in the diagram are those of the steps below:

1. The owner packages a model with `protocol/python`: an encrypted model and a signed
   manifest. The server serves both.
2. The app downloads them, asks the helper to start the realm, and asks the
   server for a nonce.
3. The payload makes a fresh key, attests it together with the nonce, and
   the app forwards the evidence.
4. If the evidence passes the server's policy, the server seals the model's
   key to the realm's key. The app forwards the release and the encrypted model.
5. The payload checks everything with the owner's key, decrypts the model
   into its memory, and answers prompts. After a restart the realm attests
   again, and the app delivers the encrypted copy it keeps.

The formats are in [protocol.md](protocol.md); what they protect against is
in [security.md](security.md).

## Payload (`vm/`, Rust)

A realm runs its own Linux kernel. The payload is its `/init`, and the only
program in it.

| File | Does |
| --- | --- |
| `lib.rs` | `main`, the entry point. When it ends, the realm powers off |
| `init.rs` | Mounts `/dev`, configfs and the memory folder for the model |
| `server.rs` | Accepts the app's connections and answers requests in order. Reads the owner key from `/owner.pub` |
| `messages.rs` | The request and reply types, and their framing ([vm-messages.md](vm-messages.md)) |
| `cca.rs` | Gets the CCA token from the kernel |
| `delivery.rs` | Delivery state: attested, receiving, done. Verifies the manifest and release, decrypts segments |
| `storage.rs` | Keeps the model in realm memory while it arrives, and checks its hash |
| `engine.rs` | Loads the model in llama.cpp and generates text |
| `llama.rs` | Declarations for `llama.h`, and a check that the structs still match it |
| `log.rs` | `info!`, `warn!` and `error!` to the realm's console |

All cryptography comes from the `model-delivery` crate in `protocol/rust`. Any
failure during a delivery drops its keys and partial model; only a segment
with the wrong index can be retried.

`CMakeLists.txt` builds the crate with Cargo and llama.cpp from the submodule
into `vm-payload`, one static program. `initramfs.list` says what goes into the
realm's initramfs ([building.md](building.md)).

## Helper (`helper/`, Rust)

An Android app cannot create a realm: it needs root and OpenCCA's kvmtool. The
helper is a small root program that does this for one app.

| File | Does |
| --- | --- |
| `main.rs` | Options: the app's package name, the realm's folder, port and CPUs |
| `server.rs` | Accepts connections on loopback TCP and answers requests |
| `messages.rs` | The request and reply types ([helper-messages.md](helper-messages.md)) |
| `peer.rs` | Finds the user id of the app on the other end, and refuses others |
| `vm.rs` | Starts and stops kvmtool |
| `relay.rs` | Copies bytes between the app's connection and the realm's vsock |

Like the app, the helper is outside the realm and is not trusted: it carries
the encrypted model and the sealed key.

## Android library (`android/`, Kotlin)

| File | Does |
| --- | --- |
| `PrivateModel.kt` | The public API. Runs one operation at a time on a background thread and reports `status` |
| `PrivateModelConfig.kt` | Settings |
| `RealmHost.kt` | Starts and stops the realm through the helper, waits until the payload answers, and notices if the realm stops |
| `HelperClient.kt` | One connection to the helper, one method per request |
| `PayloadClient.kt` | One connection to the payload, one method per request |
| `MessageConnection.kt` | The message framing that both clients use |
| `DeliveryServer.kt` | HTTPS calls to the server, with an optional pinned CA |
| `ModelDownload.kt` | The downloaded ciphertext: resumable download, hash check, reading segments |
| `Manifest.kt` | Reads manifest fields; the payload, not the app, checks its signature |
| `Utf8Pieces.kt` | Joins generated text pieces that split a character |

The library handles only the encrypted model and the sealed key. `RealmHost.kt`
and `HelperClient.kt` replace the pKVM version's `VmHost.kt`; the rest follows
that library.

## Server (`server/`, Python)

| File | Does |
| --- | --- |
| `app.py` | The HTTP API: manifest, model, challenge, attest ([server-api.md](server-api.md)) |
| `verifiers.py` | One verifier per evidence format. `cca-token` uses `cca-attestation` |
| `package.py` | Loads the packaged model and checks it against the signing key |
| `__main__.py` | Configuration from environment variables, and TLS |

A session's nonce is used once, whatever the outcome, and expires after 120 s.

## Model delivery protocol (`protocol/`)

The protocol's code, in Rust and Python, both named `model-delivery`. The
payload uses the Rust crate (`protocol/rust`) to verify and decrypt; its tests
also package models. The server uses the Python package (`protocol/python`) to
package models and release keys. Both pass the same test vectors in
`protocol/test-vectors`.

## Tools

| Tool | Does |
| --- | --- |
| `builder/build.sh` | Runs a build in the builder container ([building.md](building.md)) |
| `tools/push-realm.sh` | Copies the realm's files and the helper to the phone |
| `tools/start-helper.sh` | Starts the helper for one app |
| `tools/device-check.sh` | Checks a phone over adb ([device-setup.md](device-setup.md)) |
| `tools/calculate-rim.py` | Calculates the realm's RIM from its files ([policy.md](policy.md)) |
| `tools/realm.py` | Test client: talks to the realm from the computer, without the app |
| `ca/generate.sh` | Test CA, server certificate and owner key |
| `python -m cca_attestation add-realm` | Approves a realm in the server's policy ([policy.md](policy.md)) |

## Compared with the pKVM version

| | pKVM | Arm CCA |
| --- | --- | --- |
| The VM runs | Microdroid, which calls the payload | A Linux kernel, with the payload as `/init` |
| Started by | The app, with Android's VM API | The helper, with kvmtool, as root |
| Evidence | Certificate chain up to Google's root | CCA token, with OpenCCA's sample key |
| Approved by | The APK's hash and signing key | The realm's RIM |
| After a restart | Loads the stored model | Attests again, and gets the app's encrypted copy |
