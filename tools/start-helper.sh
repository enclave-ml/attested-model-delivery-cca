#!/usr/bin/env bash
# Runs the realm helper on the phone, for one app, until Ctrl-C.
#
#   tools/start-helper.sh [PACKAGE]      PACKAGE defaults to io.github.enclaveml.realmapp
#
# Stopping the helper also stops the realm. Set ANDROID_SERIAL to choose a device.
set -euo pipefail

package="${1:-io.github.enclaveml.realmapp}"
dir=/data/local/tmp/realm

adb root >/dev/null
adb wait-for-device
uid="$(adb shell pm list packages -U "$package" | tr -d '\r' \
    | sed -n "s/^package:${package//./\\.} uid:\([0-9]*\).*/\1/p")"
[[ -n "$uid" ]] || { echo "$package is not installed on the phone" >&2; exit 1; }

echo "Serving $package (uid $uid)"
# -t gives the helper a terminal, so that Ctrl-C or unplugging the phone ends it.
exec adb shell -t "$dir/realm-helper" --dir "$dir" --allow-uid "$uid" --host-cpus 4-7
