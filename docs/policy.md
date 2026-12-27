# Approving realms

The server gives the model only to realms listed in
[`server/config/policy.json`](../server/config/policy.json), each by its
initial measurement (RIM). Every change to the realm gives another RIM, so
approve every realm you build.

Tap **Start** in the app. The server refuses the realm and logs its RIM. From
the repository root, copy it from the log and approve it:

```bash
docker compose -f server/compose.yaml logs server | grep RIM | tail -1
PYTHONPATH=server/cca-attestation python3 -m cca_attestation add-realm server/config/policy.json --rim <RIM> --replace
docker compose -f server/compose.yaml restart server
```

`--replace` drops older realms of the same name.

The server logs a RIM only after checking the token's signature and nonce. It
cannot tell whether the realm is the one you built, so approve only a realm
that you started yourself.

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
