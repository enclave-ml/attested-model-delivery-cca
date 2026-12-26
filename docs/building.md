# Building

There are three things to build: the realm, the helper and the app. The realm
boots two files: a guest kernel, and an initramfs that holds the
payload and the owner's public key. Run every command from the repository
root, unless it says otherwise.

## Payload

You need CMake 3.22 or later, Rust, and zig, which compiles C++ for the realm
on any computer:

```bash
git submodule update --init
rustup target add aarch64-unknown-linux-musl
pip install ziglang
```

Then:

```bash
cmake -S vm -B vm/build --toolchain toolchain.cmake -DCMAKE_BUILD_TYPE=Release
cmake --build vm/build --target vm-payload --parallel 8
```

The payload is `vm/build/vm-payload`. The first build takes a few minutes.

## Guest kernel

Build it on Linux, from the same source tree as the phone's OpenCCA kernel.
`$K` is that tree, and its `clang` must be on `PATH`:

```bash
make -C $K O=$PWD/guest-build ARCH=arm64 LLVM=1 defconfig
$K/scripts/config --file guest-build/.config -e VIRT_DRIVERS -e ARM_CCA_GUEST -e VSOCKETS -e VIRTIO_VSOCKETS -d KVM
make -C $K O=$PWD/guest-build ARCH=arm64 LLVM=1 olddefconfig
make -C $K O=$PWD/guest-build ARCH=arm64 LLVM=1 -j$(nproc) Image
```

| Option | Why |
| --- | --- |
| `ARM_CCA_GUEST` | Gives the payload its CCA token. Needs `VIRT_DRIVERS` |
| `VSOCKETS`, `VIRTIO_VSOCKETS` | The connection to the host |
| `KVM` off | A realm cannot run VMs |

The kernel is `guest-build/arch/arm64/boot/Image`. It changes only when you
change these options or the source.

## Initramfs

`vm/initramfs.list` names every file in it. Put the list, the payload and the
owner's public key (`ca/out/model_signing.pub`, made by `./ca/generate.sh`) in
one folder on the Linux computer, next to `guest-build/`, and run there:

```bash
guest-build/usr/gen_init_cpio initramfs.list > initramfs.cpio
```

## Helper

It is a static arm64 program, built with the same Rust target as the payload:

```bash
(cd helper && cargo build --release)
```

The helper is `helper/target/aarch64-unknown-linux-musl/release/realm-helper`.

## Android app

It builds inside a Docker image. The Gradle build is in `demo/`; it builds the
library in `android/` with it. Once, from the repository root:

```bash
docker build --platform linux/amd64 -t android-builder builder
./ca/generate.sh
```

Then, every time:

```bash
(cd demo && ../builder/build.sh ./gradlew :app:assembleDebug)
```

The APK is in `demo/app/build/outputs/apk/debug/`. Install it with
`adb install`.

| Option | Meaning |
| --- | --- |
| `-PserverUrl=https://...` | Another delivery server |
| `-PserverCaFile=...` | Another CA for its certificate |
| `-PrealmConsole=true` | Shows the realm's console in the Log tab |

## Good to know

- Every change to the payload, the owner key or the kernel gives the realm a
  new RIM, so it needs [approving](policy.md) again. Changes to the app or the
  helper do not.
- CMake prints `HAVE_DOTPROD - Failed` and similar lines. They only say that
  the build uses the basic Arm instructions.
