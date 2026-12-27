# Tools

| Tool | Does |
| --- | --- |
| `push-realm.sh LKVM IMAGE INITRAMFS` | Copies the realm's files and the helper to the phone |
| `start-helper.sh [PACKAGE]` | Starts the helper for the app, until Ctrl-C |
| `device-check.sh [PACKAGE]` | Checks over adb that a phone can run the app, and says how to fix what is missing |
| `calculate-rim.py IMAGE INITRAMFS` | Calculates the realm's RIM, to [approve it](../docs/policy.md) |
| `realm.py` | Talks to a running realm from the computer. Needs `cbor2` |

See [device setup](../docs/device-setup.md).

## Testing a realm without the app

`realm.py` reaches the payload over `adb forward`, without the app or the
helper:

| Command | Does |
| --- | --- |
| `realm.py ready` | Checks that the payload answers |
| `realm.py attest FILE` | Saves evidence from the realm |
| `realm.py deliver` | Delivers the server's model to the realm, if the server accepts its evidence |
| `realm.py chat PROMPT` | Asks the model one question |

With the server running and the realm approved, start a realm
[by hand](../docs/device-setup.md#starting-a-realm-by-hand), and then:

```bash
adb forward tcp:15000 vsock:100:5555
tools/realm.py deliver
tools/realm.py chat "What is Arm CCA?"
```
