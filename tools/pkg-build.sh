#!/bin/sh
set -eu
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
TARGET=armv7-unknown-linux-gnueabihf
XTOOLS=${XTOOLS:-$HOME/x-tools/arm-kindlehf-linux-gnueabihf/bin}
GCC=$XTOOLS/arm-kindlehf-linux-gnueabihf-gcc
[ -x "$GCC" ] || { echo "Run tools/setup-toolchain.sh first" >&2; exit 1; }
export PATH="$XTOOLS:$PATH"
export CARGO_TARGET_ARMV7_UNKNOWN_LINUX_GNUEABIHF_LINKER="$GCC"
STUB="$ROOT/target/kindlehf-sysroot/lib"
[ -e "$STUB/liblipc.so" ] || { echo "Missing liblipc stub; run setup-toolchain.sh" >&2; exit 1; }
export RUSTFLAGS="${RUSTFLAGS:+$RUSTFLAGS }-L native=$STUB"
cargo build --release --target "$TARGET" -p zlibraryd
V=$(python3 -c 'import json;print(".".join(map(str,json.load(open("'"$ROOT"'/kpm/manifest.json"))["version"])))')
TMP=$(mktemp -d); trap 'rm -rf "$TMP"' EXIT
mkdir -p "$TMP/pkg/zlibrary/sbin" "$TMP/pkg/zlibrary/scripts" "$TMP/pkg/common" "$TMP/pkg/waf" "$TMP/pkg/scriptlets"
cp -R "$ROOT/kpm/." "$TMP/pkg/"
cp "$ROOT/target/$TARGET/release/zlibraryd" "$TMP/pkg/zlibrary/sbin/zlibraryd"
cp "$ROOT/common/pkg-lib.sh" "$TMP/pkg/common/pkg-lib.sh"
cp "$ROOT/common/pkg-lib.sh" "$TMP/pkg/zlibrary/scripts/pkg-lib.sh"
cp "$ROOT/kpm/pkg.env" "$TMP/pkg/zlibrary/scripts/pkg.env"
cp "$ROOT/common/waf-base.js" "$TMP/pkg/waf/"; cp "$ROOT/common/waf-base.css" "$TMP/pkg/waf/"
python3 "$ROOT/tools/kpm-helper.py" package pack "$TMP/pkg" "$TMP"
mkdir -p "$ROOT/dist"; cp "$TMP"/*.kpkg "$ROOT/dist/"
echo "KPM package created in dist/"
