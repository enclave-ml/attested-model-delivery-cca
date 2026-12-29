# Attested model delivery with Arm CCA

Runs an ML model on an Android phone inside an Arm CCA realm. A server releases
the model's key only to a realm whose attestation it accepts. It is
[attested-model-delivery](https://github.com/enclave-ml/attested-model-delivery)
with a realm instead of a pKVM protected VM.

![The delivery server, the app and the realm](docs/images/overview.svg)

It runs on a Pixel 6 with OpenCCA, which provides the CCA software stack on
hardware without CCA. It is a prototype to study the design and its performance;
[security](docs/security.md#prototype-platform) describes which guarantees need
CCA hardware.

## Get started

**[Startup guide](docs/startup-guide.md)**: run the demo app on a phone, with the server on your computer.

## What is here

| Path | What |
| --- | --- |
| [`protocol/`](protocol) | The delivery formats, in Rust and Python |
| [`server/`](server) | The owner's server: checks attestation and releases the model |
| [`vm/`](vm) | The payload that runs inside the realm |
| [`helper/`](helper) | The phone's root helper, which starts the realm for the app |
| [`android/`](android) | `PrivateModel`, the Android library |
| [`demo/`](demo) | A chat app on the library |
| [`builder/`](builder) | The Docker image that builds the app |
| [`tools/`](tools) | Scripts to set up and check the phone, and a test client for the realm |

## Docs

- [Using the library](docs/android-library.md), [tests](docs/testing.md)
- [How it works](docs/architecture.md), [protocol](docs/protocol.md), [security](docs/security.md)
- [Device setup](docs/device-setup.md), [helper as a system service](docs/system-service.md), [building](docs/building.md), [approving realms](docs/policy.md)
- [Server API](docs/server-api.md), [app to realm messages](docs/vm-messages.md), [app to helper messages](docs/helper-messages.md)

Apache-2.0
