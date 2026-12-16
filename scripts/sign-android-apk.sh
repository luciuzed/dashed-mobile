#!/usr/bin/env bash
set -euo pipefail

apk_dir=$1
release_apk=$2
expected_version=${3:-}
build_tools="$ANDROID_HOME/build-tools/$ANDROID_BUILD_TOOLS"

shopt -s nullglob
apks=("$apk_dir"/*.apk)
if (( ${#apks[@]} != 1 )); then
  echo "Expected one release APK in $apk_dir, found ${#apks[@]}." >&2
  exit 1
fi

umask 077
signing_dir=$(mktemp -d "$RUNNER_TEMP/android-signing.XXXXXX")
keystore="$signing_dir/release.keystore"
aligned_apk="$signing_dir/aligned.apk"
signed_apk="$signing_dir/signed.apk"
trap 'rm -f -- "$keystore" "$aligned_apk" "$signed_apk" "$signed_apk.idsig"; rmdir -- "$signing_dir"' EXIT

printf '%s' "$ANDROID_KEYSTORE_BASE64" | base64 --decode > "$keystore"

"$build_tools/zipalign" -P 16 -f 4 "${apks[0]}" "$aligned_apk"
"$build_tools/apksigner" sign \
  --ks "$keystore" \
  --ks-key-alias "$ANDROID_KEY_ALIAS" \
  --ks-pass env:ANDROID_KEYSTORE_PASSWORD \
  --key-pass env:ANDROID_KEY_PASSWORD \
  --out "$signed_apk" "$aligned_apk"

"$build_tools/apksigner" verify "$signed_apk"

badging=$("$build_tools/aapt" dump badging "$signed_apk")
if [[ -n "$expected_version" && "$badging" != *"versionName='$expected_version'"* ]]; then
  echo "The APK version does not match $expected_version." >&2
  exit 1
fi
if grep -q '^application-debuggable' <<< "$badging"; then
  echo "The release APK is debuggable." >&2
  exit 1
fi

abi=$(unzip -Z1 "$signed_apk" | awk -F/ '$1 == "lib" && $3 ~ /\.so$/ { print $2 }' | sort -u)
if [[ "$abi" != arm64-v8a ]]; then
  echo "Expected arm64-v8a, found: $abi" >&2
  exit 1
fi

# Only verified APKs belong in the upload directory.
mkdir -p -- "$(dirname -- "$release_apk")"
mv -- "$signed_apk" "$release_apk"
