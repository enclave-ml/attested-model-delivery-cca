# Messages between the app and the payload

The app talks to the payload in the realm over vsock port 5555, through the
helper's [`connect`](helper-messages.md). The Android library does this for you;
this page is for debugging it or writing another client.

Each message is a u32 big-endian length, then one CBOR map with a `type`
field. A request gets any number of `data` replies, then one `ok` or `error`
(with a `message`). A connection can carry several requests, and the payload
serves one connection at a time.

| Request | Fields | `ok` reply |
| --- | --- | --- |
| `ready` | | |
| `restore` | | none: it always gets an `error`, because a realm stores nothing |
| `attest` | `nonce` | `token` (the CCA token), `public_key` |
| `provision` | `manifest`, `release` | `next_index` |
| `chunk` | `index`, `final`, `ciphertext` | `next_index` |
| `prompt` | `prompt`; optional `max_tokens` (default 128), `temperature`, `top_k`, `top_p` | none: the text comes in `data` replies |

The messages are the same as in the pKVM version, except that `attest` returns
a `token` instead of `certificates`.

## Delivery

1. `attest` makes a fresh key pair and attests `SHA-256(nonce || public_key)`.
   Any earlier delivery in progress is dropped.
2. `provision` checks the manifest and release against the owner key in the
   initramfs, `/owner.pub`, and opens the content key. It returns `0`. Sent
   again with the same release, it returns where to resume.
3. `chunk` sends the segments in order. A wrong index or `final` flag is
   rejected and can be retried. A segment that fails authentication ends the
   delivery. After the last segment the payload checks the model's hash and
   loads it before replying.

Only one `provision` is allowed per `attest`.

## Memory

While it arrives, the model is a file in `/model`, which is realm memory. Once
llama.cpp has loaded it, the payload deletes the file. When the realm stops, the
model is gone, and the app runs a new delivery.

## Text

`data` replies carry `text` as bytes. A piece can end inside a UTF-8
character, so decode the joined pieces, not each one. `prompt` is passed to
the model as is: apply the model's chat template first.

Without `temperature`, or with 0, the payload always takes the likeliest
token, so the same prompt gets the same answer. With it, the payload picks
each token at random among the likeliest ones, narrowed by `top_k` and `top_p`
if given. Use your model's recommended values.
