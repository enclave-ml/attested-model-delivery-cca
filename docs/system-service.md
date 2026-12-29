# Helper as a system service

By default the helper is [started by hand](device-setup.md#the-helper). It can
also be part of the Android image, and then Android starts it at every boot.
This needs the source of the phone's Android image. The steps were tested with
`aosp_arm64` of Android 17.

## Add it to the image

`helper/android/` has the two files that Android needs:

| File | What it does |
| --- | --- |
| `Android.bp` | Adds the helper to Android's build |
| `realm-helper.rc` | Tells Android's `init` to start it after the boot |

`$AOSP` is the folder of the Android source. If it is on another computer, copy
the files there instead. From the repository root:

```bash
(cd helper && cargo build --release)
mkdir -p $AOSP/vendor/enclaveml/realm-helper
cp helper/android/* helper/target/aarch64-unknown-linux-musl/release/realm-helper $AOSP/vendor/enclaveml/realm-helper/
```

Two lists say what goes into the image, and the build checks that they agree.
Add the helper to both, in `$AOSP/build/make/target/product`:

- `aosp_arm64.mk`: a line with `PRODUCT_PACKAGES += realm-helper`
- `gsi/Android.bp`: `"realm-helper",` in the `deps` of `aosp_system_image`

## Build and flash

Use the same `lunch` target as for the image on the phone:

```bash
cd $AOSP
source build/envsetup.sh
lunch aosp_arm64-cp2a-userdebug
m systemimage
```

If the computer runs out of memory, limit the number of tasks, for example
`m -j12 systemimage` with 64 GB. The image is
`out/target/product/generic_arm64/system.img`. Keep a copy of the old one, to
be able to go back. Then flash the new one:

```bash
adb reboot fastboot
fastboot flash system system.img
fastboot reboot
```

The [realm's files](device-setup.md#the-files) are not in the image. They stay
in `/data/local/tmp/realm`, so a new realm does not need a new image. If the
phone's data was erased, copy them and install the app again.

## Check it

```bash
adb root
adb shell getprop init.svc.realm-helper
adb logcat -d -s realm-helper
```

The first line must be `running`, and the log says which app the helper serves.
The realm's console is in the same log.

The service and `tools/start-helper.sh` use the same port, so only one can run.
To start the helper by hand, stop the service first:

```bash
adb shell stop realm-helper
```

## Limits

- The app's package name is in `realm-helper.rc`. Another app needs another
  image.
- The service runs in the `su` SELinux domain, which exists only in debug
  builds of Android. A production build needs a domain for the helper.
