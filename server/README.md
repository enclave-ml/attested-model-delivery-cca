# Delivery server

Serves an encrypted model, and releases its key only to a realm whose
attestation passes your policy. CCA evidence is checked with
[cca-attestation](https://github.com/enclave-ml/cca-attestation), a submodule
in `cca-attestation/`.

## Run

From the repository root:

1. Make test keys:

   ```bash
   ./ca/generate.sh
   ```

2. Approve your realm ([more](../docs/policy.md)):

   ```bash
   PYTHONPATH=server/cca-attestation python3 -m cca_attestation add-realm server/config/policy.json evidence.json --replace
   ```

3. Put the model in `models/` and start it, naming the model. The first start
   encrypts it into `model-package/`:

   ```bash
   MODEL_FILE=models/model.gguf MODEL_ID=my-model docker compose -f server/compose.yaml up --build
   ```

   To serve another model, delete `model-package/` and start again with a new
   `MODEL_VERSION` (default 1). The server will not start while
   `model-package/` holds a different model or version.

It listens on `127.0.0.1:8443`. Set `SERVER_IP` to change the address. Set
`DEBUG_ERRORS=1` to see why a realm is rejected.

It serves one model at a time and keeps sessions in memory.

## Settings

The compose file sets these; change them only to run the server another way.

| Variable | Meaning |
| --- | --- |
| `DELIVERY_TLS_CERT`, `DELIVERY_TLS_KEY` | TLS certificate and key |
| `DELIVERY_SIGNING_KEY` | Owner key that signed the package |
| `DELIVERY_PACKAGE` | Folder made by `python -m model_delivery package` |
| `DELIVERY_POLICY` | Policy file |
| `DELIVERY_DEBUG_ERRORS` | `1` to name the failed check in 403 responses |
| `DELIVERY_SAVE_EVIDENCE` | Folder to keep each evidence received. Development only |
| `DELIVERY_HOST`, `DELIVERY_PORT` | Default `127.0.0.1:8443` |

## More

- [HTTP API](../docs/server-api.md), [approving realms](../docs/policy.md)
- [Test keys](../ca/README.md), [tests](../docs/testing.md)
