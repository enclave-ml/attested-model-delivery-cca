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
# -t gives the helper a terminal, so that Ctrl-C or unplugging the phone ends it.
exec adb shell -t "$dir/realm-helper" --app "$package" --dir "$dir" --host-cpus 4-7
