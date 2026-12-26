# Realm payload

Rust code that runs inside the realm: attestation, delivery and llama.cpp. It
is the realm's `/init`.

- [How it works](../docs/architecture.md)
- [Building it](../docs/building.md)
- [Messages between the app and the realm](../docs/vm-messages.md)

After updating the llama.cpp submodule, check that the structs in
`src/llama.rs` still match `llama.h`. The payload refuses to load a model if
their sizes differ.
