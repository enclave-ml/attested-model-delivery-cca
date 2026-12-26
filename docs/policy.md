# Approving realms

The server gives the model only to realms listed in
[`server/config/policy.json`](../server/config/policy.json), each by its
initial measurement (RIM). Every change to the realm gives another RIM, so
approve every realm you build. Start it from the app or
[by hand](device-setup.md#starting-a-realm-by-hand), and from the repository
root:

```bash
adb forward tcp:15000 vsock:100:5555
tools/realm.py attest evidence.json
PYTHONPATH=server/cca-attestation python3 -m cca_attestation add-realm server/config/policy.json evidence.json --replace
```

Then restart the server. `--replace` drops older realms of the same name.

The command takes the RIM from the evidence, without verifying it.

## What needs approving again

A new payload, owner key or guest kernel, and another memory size
or number of CPUs. A new app or helper does not, and neither does starting the
same realm again.

## The trusted key

`trusted_realm_keys` holds the hash of the key that signs the realm's token.
The one in the policy is OpenCCA's sample key
([prototype platform](security.md#prototype-platform)).

More, including what each policy field means, in cca-attestation's
[approving a realm](https://github.com/enclave-ml/cca-attestation/blob/main/docs/approving-a-realm.md).
