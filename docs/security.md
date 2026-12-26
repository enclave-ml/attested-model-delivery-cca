# Security properties and limits

## What the formats guarantee

| Property | How |
| --- | --- |
| The CEK reaches only the attested TEE | Sealed with HPKE to `e_pub`, which the evidence covers through `C` |
| Evidence cannot be replayed | `N` is single use; `C` binds it to `e_pub` |
| A release cannot be redirected | It names `e_pub` and the manifest digest, and the CEK is sealed with the digest as AAD |
| The model cannot be modified or swapped | Owner-signed manifest, per-segment AEAD, plaintext hash |
| A manifest is never taken for a release | Different COSE content types |

These properties assume that the owner key is safe, that the realm's initramfs
holds the right owner public key, and that the platform's attestation is sound.

## Prototype platform

OpenCCA runs CCA's software, including the realm management monitor (RMM), on
hardware without CCA. The software and the protocol are the same as on CCA
hardware, but three platform guarantees are missing on a Pixel 6:

| Guarantee | On CCA hardware | On a Pixel 6 with OpenCCA |
| --- | --- | --- |
| Memory isolation | The granule protection table blocks the host's access to realm memory | Not enforced: the host kernel can access realm memory |
| Realm attestation key | Known only to the platform | A sample key in public source code, so a token does not prove which device made it |
| Platform token | Signed by the manufacturer, describes the firmware | A fixed sample, whose signature the server does not check |

The prototype therefore evaluates the design, its implementation and its
performance, and not the confidentiality of the model against the host. On CCA
hardware the payload and the protocol would stay the same, and the verifier
would also check the platform token against the manufacturer's key.

## What they do not cover

- **Policy.** Which evidence is acceptable is the verifier's decision. See
  [cca-attestation](https://github.com/enclave-ml/cca-attestation).
- **One CEK per model version.** If one TEE is compromised, that version of the
  model is exposed on every device.
- **Revocation.** The owner can stop a model, a version or a realm only for new
  deliveries. A running realm keeps its model until it stops. After that it
  needs the server again, because the realm stores nothing.
- **Model use.** The TEE answers whatever the host asks. Querying a model
  enough can reveal its behaviour without its weights.
- **Prompts and answers.** They pass through the host, which can read them.
