# Approving realms

The server gives the model only to realms listed in
[`server/config/policy.json`](../server/config/policy.json), each by its
initial measurement (RIM). Every change to the realm gives another RIM, so
approve every realm you build.

Calculate the RIM from the files you built, and put it in place of `RIM` in the
second command. From the repository root:

```bash
tools/calculate-rim.py /path/to/Image /path/to/initramfs.cpio
PYTHONPATH=server/cca-attestation python3 -m cca_attestation add-realm server/config/policy.json --replace --rim RIM
```

If the server is running, restart it:
`docker compose -f server/compose.yaml restart server`. `--replace` drops older
realms of the same name.

## How the RIM is calculated

`tools/calculate-rim.py` repeats what the RMM hashes while kvmtool creates the
realm: the realm's settings, its RAM, the kernel, the initramfs, the device
tree and the first CPU. The result does not depend on the phone's word, so the
server accepts only the realm you built.

kvmtool writes the device tree when it starts the realm. A copy is in
`vm/realm.dtb`, and the tool updates the initramfs's address in it. After
changing kvmtool, the memory size, the number of CPUs or the kernel's command
line, save a new copy: [start the realm by hand](device-setup.md#starting-a-realm-by-hand)
with `--dump-dtb realm.dtb` added, and copy the file from the phone to `vm/`.

The tool is for the Pixel 6. Another phone may have other numbers of
breakpoints and watchpoints, which are constants at the top of the tool.

## When the server refuses the realm

The server logs the RIM of a realm that is not approved:

```bash
docker compose -f server/compose.yaml logs server | grep RIM | tail -1
```

If it is not the one you calculated, the phone runs other files or settings.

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
