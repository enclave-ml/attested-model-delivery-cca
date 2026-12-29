# Device setup

With the phone connected, and the app and the realm's files installed, run:

```bash
tools/device-check.sh
```

It checks the phone, the files and the app, and says how to fix each problem.

## The phone

You need a Pixel 6 that boots an Android kernel with OpenCCA, and where `adb
root` works. This must print both devices:

```bash
adb root
adb shell ls /dev/kvm /dev/vhost-vsock
```

Protected VMs need pKVM and realms need OpenCCA's KVM, so a phone runs one or
the other, depending on the kernel it booted.

## The files

Build OpenCCA's fork of kvmtool as a static arm64 program, `lkvm`. Then copy it
with the two files of the [realm](building.md) and the helper:

```bash
tools/push-realm.sh /path/to/lkvm /path/to/Image /path/to/initramfs.cpio
```

They go to `/data/local/tmp/realm`:

| File | From |
| --- | --- |
| `lkvm` | OpenCCA's kvmtool |
| `Image` | The [guest kernel](building.md#guest-kernel) |
| `initramfs.cpio` | The [payload and the owner's key](building.md#initramfs) |
| `realm-helper` | The [helper](building.md#helper) |

## The helper

It runs as root and serves one app, by default the demo:

```bash
tools/start-helper.sh
```

For another app, add its package name. Ctrl-C stops the helper and the realm.

It can also start by itself when the phone boots, as a
[system service](system-service.md).

## Reaching the server

By default everything is set up for USB: the certificate, the app and the
server all use `127.0.0.1`. Forward the port to the phone:

```bash
adb reverse tcp:8443 tcp:8443
```

For a server on the local network, use its address in three places:
`SERVER_IP=<address> ./ca/generate.sh`, the app built with
`-PserverUrl=https://<address>:8443`, and the server started with
`SERVER_IP=<address>`.

## Logs

```bash
adb logcat -s PrivateModel
```

This is also what the app's Log tab shows. The realm's console appears in the
terminal that runs `tools/start-helper.sh`.

## Starting a realm by hand

The helper starts the realm with these options. To run it without the app, for
example with [`tools/realm.py`](../tools/README.md):

```bash
adb root
adb shell -t 'cd /data/local/tmp/realm && HOME=/data/local/tmp ./lkvm run --realm --restricted_mem --disable-sve -c 4 -m 3072 --vcpu-affinity 4-7 -k Image -i initramfs.cpio --console serial -p "console=ttyS0" -n mode=none --vsock 100 --name realm1'
```

| Option | Meaning |
| --- | --- |
| `--realm --restricted_mem` | A realm, with memory of its own |
| `-c 4 -m 3072` | 4 CPUs and 3 GiB of memory |
| `--vcpu-affinity 4-7` | Runs on the faster cores |
| `-n mode=none` | No network |
| `--vsock 100` | The realm's address (CID) for vsock |

The terminal shows the realm's console. To stop the realm, press Ctrl-A and
then `x`, or run `adb shell pkill lkvm` in another terminal.

The payload listens on vsock port 5555, the only one that `adb forward` can
reach in a VM.

## Memory

While it loads, the model is in the realm's memory twice: the file and
llama.cpp's copy. With 3 GiB, use a model under about 1.2 GB.
