#!/usr/bin/env bash
# Checks over adb that the connected phone can run the realm app, and says how to fix what is missing.
#
#   tools/device-check.sh [PACKAGE]      PACKAGE defaults to io.github.enclaveml.realmapp
#
# Set ANDROID_SERIAL to choose a device when several are connected.
set -uo pipefail

package="${1:-io.github.enclaveml.realmapp}"
dir=/data/local/tmp/realm
failed=0

ok() { echo "  ok    $1"; }
fail() { echo "  FAIL  $1"; echo "        $2"; failed=1; }
prop() { adb shell getprop "$1" 2>/dev/null | tr -d '\r'; }
exists() { adb shell "[ -e $1 ]" 2>/dev/null; }

command -v adb >/dev/null || { echo "adb is not installed (Android SDK platform-tools)"; exit 1; }
if [[ "$(adb get-state 2>/dev/null)" != "device" ]]; then
    echo "No device: connect one with USB debugging on, or set ANDROID_SERIAL."
    exit 1
fi
echo "$(prop ro.product.model), Android $(prop ro.build.version.release)"

sdk="$(prop ro.build.version.sdk)"
if [[ "$sdk" -ge 35 ]]; then
    ok "API level $sdk"
else
    fail "API level $sdk" "The app needs Android 15 (API 35) or later."
fi

adb root >/dev/null 2>&1
adb wait-for-device
if [[ "$(adb shell id -u | tr -d '\r')" == "0" ]]; then
    ok "adb root"
else
    fail "no adb root" "The helper runs as root. Use a userdebug build of Android."
fi

for device in /dev/kvm /dev/vhost-vsock; do
    if exists "$device"; then
        ok "$device"
    else
        fail "no $device" "Boot the kernel with OpenCCA. See docs/device-setup.md."
    fi
done

for file in lkvm Image initramfs.cpio realm-helper; do
    if exists "$dir/$file"; then
        ok "$dir/$file"
    else
        fail "no $dir/$file" "Copy it with tools/push-realm.sh."
    fi
done

if adb shell pm path "$package" 2>/dev/null | grep -q '^package:'; then
    ok "$package installed"
else
    fail "$package not installed" "Build it (docs/building.md) and adb install the APK."
fi

# Information only: the app may reach the server over the network instead.
if adb reverse --list 2>/dev/null | grep -q 'tcp:8443'; then
    ok "adb reverse forwards port 8443 to this computer"
else
    echo "  info  no adb reverse for port 8443; fine if the app reaches the server over the network"
fi

exit "$failed"
