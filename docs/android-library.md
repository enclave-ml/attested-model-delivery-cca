# Using the realm library in your app

`PrivateModel` runs a model inside a CCA realm on the phone. It starts the
realm, gets the model from your delivery server, and streams answers. Its API
is that of the pKVM version's library.

You need a phone with OpenCCA and the helper running
([device setup](device-setup.md)), and a delivery server that approves your
realm ([policy](policy.md)).

## Add it

In `settings.gradle.kts`:

```kotlin
include(":realm")
project(":realm").projectDir = file("path/to/attested-model-delivery-cca/android")
```

In your app module:

```kotlin
android {
    defaultConfig { minSdk = 35; ndk { abiFilters += "arm64-v8a" } }
}
dependencies { implementation(project(":realm")) }
```

If your server's certificate is not publicly trusted, put its CA (`ca.crt` from
`ca/generate.sh`) in your app's assets, with any file name. The owner's public
key is in the realm's initramfs, not in the app ([building](building.md#initramfs)).

## Use it

```kotlin
val model = PrivateModel(context, PrivateModelConfig(
    serverUrl = "https://127.0.0.1:8443",
    serverCaAsset = "server_ca.crt",
))

lifecycleScope.launch {
    model.ensureLoaded()
    model.generate(prompt).collect { piece -> output.append(piece) }
}
```

`ensureLoaded()` starts the realm and loads the model. The first time it
downloads the encrypted model and keeps it. Every new realm attests to the
server again. `update()` gets a newer version. Apply your model's chat template
to `prompt` before `generate()`. Without `sampling`, the answer to a prompt is
always the same; pass your model's recommended
`Sampling(temperature, topK, topP)` for more natural answers.

`PrivateModel.unavailableReason(config)` says why this phone cannot run the
model, or returns `null`.

## Reference

| Call | Does |
| --- | --- |
| `ensureLoaded()` | Starts the realm and loads the model |
| `update()` | Gets the server's newer model, if any |
| `generate(prompt, maxTokens, sampling)` | The answer, as a `Flow<String>` |
| `stop()` | Stops the realm, which discards its model. The encrypted download stays |
| `reset()` | Stops the realm and deletes the download |
| `close()` | Releases the library without waiting |
| `status` | A `StateFlow` for your UI: starting, downloading, attesting, delivering, ready, failed |

Calls run one at a time. Errors are thrown, and also shown in `status`.

| Setting | Default | Meaning |
| --- | --- | --- |
| `serverUrl` | | Delivery server |
| `serverCaAsset` | `null` | CA to pin; `null` trusts the system's CAs |
| `helperPort` | 5100 | The helper's TCP port |
| `memoryBytes` | 3 GiB | Realm memory. Holds the model twice while loading |
| `cpus` | 4 | Realm CPUs |
| `console` | `false` | Sends the realm's console to `log` |
| `log` | logcat | Where progress goes |

`memoryBytes` and `cpus` are part of the RIM, so the server has to approve the
realm again after a change.

## Troubleshooting

| Message | Fix |
| --- | --- |
| `The realm helper is not running` | Run `tools/start-helper.sh` |
| `The helper does not serve uid ...` | Restart the helper: a reinstalled app has a new user id |
| `POST /attest returned HTTP 403` | The server rejected the realm, usually because its RIM is not approved. Start it with `DEBUG_ERRORS=1` to see why |
| `llama.cpp ABI mismatch` in the realm's console | `vm/src/llama.rs` no longer matches the llama.cpp submodule |
