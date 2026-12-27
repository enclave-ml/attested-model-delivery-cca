# Startup guide

Run the demo app on a phone, with the delivery server on your computer. Run
every command from the repository root.

## What you need

- Docker, Rust and Python 3.10 or later.
- `adb`, and a Pixel 6 with OpenCCA connected over USB
  ([device setup](device-setup.md)).
- `lkvm`, OpenCCA's kvmtool ([device setup](device-setup.md#the-files)).
- A model in GGUF format. The demo's chat template is for Qwen3, for example
  `Qwen3-0.6B-Q8_0.gguf` from Hugging Face's `Qwen/Qwen3-0.6B-GGUF`.

## Set up once

Get the code:

```bash
git clone --recurse-submodules https://github.com/enclave-ml/attested-model-delivery-cca
cd attested-model-delivery-cca
```

Build the image that builds the Android app:

```bash
docker build --platform linux/amd64 -t android-builder builder
```

Install what the tools need:

```bash
pip install -r server/cca-attestation/requirements.txt
```

## Run the demo

1. Create test keys:

   ```bash
   ./ca/generate.sh
   ```

2. [Build the realm](building.md), with `ca/out/model_signing.pub` in it, and
   then the helper and the app:

   ```bash
   (cd helper && cargo build --release)
   (cd demo && ../builder/build.sh ./gradlew :app:assembleDebug)
   ```

3. Install everything on the phone, and check it:

   ```bash
   adb install demo/app/build/outputs/apk/debug/app-debug.apk
   tools/push-realm.sh /path/to/lkvm /path/to/Image /path/to/initramfs.cpio
   tools/device-check.sh
   ```

4. Start the helper, and leave it running in its own terminal:

   ```bash
   tools/start-helper.sh
   ```

5. Put the model in `models/`, then start the server and let the phone reach
   it over USB. The first start encrypts the model:

   ```bash
   MODEL_FILE=models/Qwen3-0.6B-Q8_0.gguf MODEL_ID=qwen3-0.6b docker compose -f server/compose.yaml up --build -d
   adb reverse tcp:8443 tcp:8443
   ```

6. On the phone, open **Private model (realm)** and tap **Start**. The server refuses a
   realm it does not know, and logs its measurement, the RIM. Copy it from the
   log and approve it:

   ```bash
   docker compose -f server/compose.yaml logs server | grep RIM | tail -1
   PYTHONPATH=server/cca-attestation python3 -m cca_attestation add-realm server/config/policy.json --rim <RIM> --replace
   docker compose -f server/compose.yaml restart server
   ```

7. Tap **Start** again. The Log tab shows the delivery; then ask something in
   the Chat tab.

8. Tap **Stop**, then **Start** again. The realm attests again and receives the
   encrypted model that the app keeps, without another download.

To stop the server:

```bash
docker compose -f server/compose.yaml down
```

To serve another model, stop the server, delete the old package, and start it
with a new version:

```bash
rm -rf model-package
MODEL_FILE=models/new.gguf MODEL_ID=my-model MODEL_VERSION=2 docker compose -f server/compose.yaml up -d
```

Then tap ⋮ → **Update model** on the phone. The server will not start while `model-package/` holds a different model or
version.

## If something fails

- **The server rejects the phone.** `docker compose -f server/compose.yaml
  logs server` says which check failed. Every rebuilt realm needs step 6 again.
- **The app says `The realm helper is not running`.** Run
  `tools/start-helper.sh`.
- **The app says `The helper does not serve uid ...`.** The helper was
  started for another app. Start it with this app's package name.
- **The app says `Chain validation failed`.** The phone's clock is behind, so the
  server's certificate is not valid yet. Copy the computer's time to the phone
  with `adb shell date @$(date +%s)`.
- **The payload refuses `provision`.** The realm's `/owner.pub` is not the pair
  of `ca/out/model_signing.key`. Build the initramfs again.
- **`build.sh` says there is no image.** Build it as in [Set up once](#set-up-once).
- **`server/cca-attestation` is empty.** Run `git submodule update --init`.

## More

- [Tests](testing.md)
- [Building](building.md), [approving realms](policy.md)
- [Using the library in your app](android-library.md)
