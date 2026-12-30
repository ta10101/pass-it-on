#!/usr/bin/env bash
# Build a test version for the Android emulator. Run inside the toolkit's Android shell, after
# scripts/build.sh (see the README).
set -euo pipefail; cd "$(dirname "$0")/.."

# The shell's Android SDK is read-only and lacks build-tools 36. Borrow it from a writable folder,
# where the build downloads what's missing.
SDK=$PWD/.android-sdk
if [ ! -d "$SDK" ]; then
  mkdir -p "$SDK"/{build-tools,platforms,ndk}
  for item in "$ANDROID_HOME"/*; do
    case $(basename "$item") in build-tools|platforms|ndk|ndk-bundle|licenses) ;; *) ln -s "$item" "$SDK/" ;; esac
  done
  for kind in build-tools platforms ndk; do ln -s "$ANDROID_HOME/$kind"/* "$SDK/$kind/"; done
  cp -rL "$ANDROID_HOME/licenses" "$SDK/"; chmod -R u+w "$SDK/licenses"
fi
export ANDROID_HOME=$SDK ANDROID_SDK_ROOT=$SDK

# A phone can't read this computer's settings, so the test server's address is built in.
export INTERNAL_IP=${INTERNAL_IP:-$(ip -4 route get 1.1.1.1 | sed -n 's/.* src \([0-9.]*\).*/\1/p')}
export BOOTSTRAP_PORT=${BOOTSTRAP_PORT:-18888}
npx tauri android build --debug --apk --target x86_64
echo "Built for a test server at $INTERNAL_IP:$BOOTSTRAP_PORT"
