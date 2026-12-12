#!/bin/sh
# Build in the checkout only. Never install a loader override system-wide.
set -eu
cd "$(dirname "$0")/.."
case "$*" in
    "") out=target/cuda ;;
    --vendor-interop) out=target/cuda-interop; set -- --features vendor-interop ;;
    *) echo "Usage: $0 [--vendor-interop]" >&2; exit 2 ;;
esac
mkdir -p "$out"
cargo rustc --example cuda_driver --release --locked --offline --target-dir "$out" "$@" \
    -- -C link-arg=-Wl,-soname,libcuda.so.1
driver="$out/release/examples/libcuda_driver.so"
readelf -d "$driver" | grep -F '(SONAME)' | grep -F '[libcuda.so.1]' >/dev/null
ln -sfn release/examples/libcuda_driver.so "$out/libcuda.so.1"
ln -sfn libcuda.so.1 "$out/libcuda.so"
printf '%s\n' "$PWD/$out/libcuda.so.1"
