#!/bin/sh
# Create a new overlay for the Backup appliance. Never install on the build host.
set -eu
test "$#" = 2 || { echo "usage: $0 OVC_CHECKOUT NEW_OVERLAY_DIR" >&2; exit 2; }
here=$(cd "$(dirname "$0")" && pwd)
src=$(cd "$1" && pwd)
test "$(git -C "$src" rev-parse HEAD)" = "$(cat "$here/ovc-revision")"
test -z "$(git -C "$src" status --porcelain)"
mkdir "$2"
out=$(cd "$2" && pwd)
mkdir -p "$out/usr/bin" "$out/usr/lib" "$out/etc" "$out/var/lib/openvcp-backup"
install -m 0644 "$here/os-release" "$out/usr/lib/os-release"
ln -s ../usr/lib/os-release "$out/etc/os-release"
cd "$src"
CGO_ENABLED=0 GOOS=linux GOARCH=amd64 go build -mod=readonly -trimpath -o "$out/usr/bin/ovc" ./cmd/ovc
