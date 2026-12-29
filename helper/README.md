# Realm helper

A root program on the phone that starts the realm for one app, and relays the
bytes between the app and the realm. Written in Rust.

- [How it works](../docs/architecture.md)
- [Building it](../docs/building.md#helper)
- [Starting it at boot](../docs/system-service.md)
- [Messages between the app and the helper](../docs/helper-messages.md)

| Option | Default | Meaning |
| --- | --- | --- |
| `--app` | | Package name of the app it serves. Required |
| `--dir` | current folder | Folder with `lkvm`, `Image` and `initramfs.cpio` |
| `--port` | 5100 | Loopback TCP port |
| `--cid` | 100 | The realm's vsock address |
| `--host-cpus` | any | The phone's CPUs that run the realm, for example `4-7` |

`tools/start-helper.sh` sets them. Stopping the helper also stops the realm.
