# Test keys and certificates

Creates the keys for testing: a private CA, the server's TLS certificate, and
the model owner's signing key. Needs `openssl`.

```bash
./ca/generate.sh
```

The certificate is for `127.0.0.1`, where the server listens by default.
For a server on the local network, set its address:
`SERVER_IP=192.168.1.20 ./ca/generate.sh`.

The keys go to `ca/out/`. It holds private keys and is git-ignored.

Running it again keeps the CA and the owner key and makes a new server
certificate. After deleting `model_signing.key` (new owner key), build the
realm's initramfs again and approve it.

## Files

| File | What | Secret |
| --- | --- | --- |
| `ca.crt` | CA that the app and `tools/realm.py` trust | No |
| `ca.key` | Signs server certificates | Yes |
| `server.crt`, `server.key` | Server TLS certificate and key. The key is readable by all, for Docker | Key: yes |
| `model_signing.key` | Owner key that signs the model and key releases | Yes |
| `model_signing.pub` | Its public key, copied into the realm's initramfs as `/owner.pub` | No |

## Options

| Variable | Default | Meaning |
| --- | --- | --- |
| `SERVER_IP` | `127.0.0.1` | Address in the certificate |
| `SERVER_DNS` | `localhost` | Name in the certificate |
| `CA_DAYS`, `SERVER_DAYS` | `365`, `90` | Days the certificates are valid |
| `OUT_DIR` | `ca/out` | Output folder |
