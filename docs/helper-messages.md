# Messages between the app and the helper

The app talks to the helper over TCP on `127.0.0.1:5100`. The Android library
does this for you; this page is for debugging it or writing another client.

The framing is that of the [messages to the payload](vm-messages.md): a u32
big-endian length, then one CBOR map with a `type` field. A request gets any
number of `data` replies, then one `ok` or `error` (with a `message`).

| Request | Fields | `ok` reply |
| --- | --- | --- |
| `status` | | `running`, and `unavailable`: why no realm can run, or null |
| `start` | `memory_mib`, `cpus` | none, once kvmtool runs. The payload answers some seconds later |
| `stop` | | none, once the realm has ended |
| `watch` | | `reason`, once the realm stops. Until then, `data` replies carry its console in `text` |
| `connect` | | none. After it, the connection carries bytes to and from the payload |

`connect` fails until the payload listens, so the app retries it.

## Who can use it

The helper finds the client's user id in `/proc/net/tcp`, and answers only the
app it was started for, and root.
