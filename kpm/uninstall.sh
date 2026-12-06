#!/bin/sh
SCRIPT_DIR=$(dirname -- "$(readlink -f -- "$0")")
. "$SCRIPT_DIR/../common/pkg-lib.sh"
. "$SCRIPT_DIR/pkg.env"
pkg_uninstall "$1"
