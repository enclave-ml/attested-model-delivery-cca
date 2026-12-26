#!/usr/bin/env bash
# Copies the realm's files and the helper to the phone, over adb.
#
#   tools/push-realm.sh LKVM IMAGE INITRAMFS
#
# LKVM is OpenCCA's kvmtool, a static arm64 build; docs/building.md builds the others.
# The helper comes from helper/target. Set ANDROID_SERIAL to choose a device.
set -euo pipefail

[[ $# -eq 3 ]] || { sed -n '4,7p' "$0"; exit 2; }
root="$(cd "$(dirname "$0")/.." && pwd)"
dir=/data/local/tmp/realm
helper="$root/helper/target/aarch64-unknown-linux-musl/release/realm-helper"
for file in "$@" "$helper"; do
    [[ -f "$file" ]] || { echo "No $file" >&2; exit 1; }
done

adb root >/dev/null
adb wait-for-device
adb shell mkdir -p "$dir"
adb push "$1" "$dir/lkvm"
adb push "$2" "$dir/Image"
adb push "$3" "$dir/initramfs.cpio"
adb push "$helper" "$dir/realm-helper"
adb shell chmod 755 "$dir/lkvm" "$dir/realm-helper"
