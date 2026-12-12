#!/bin/sh
# Build in the checkout only. Never install a loader override system-wide.
set -eu
cd "$(dirname "$0")/.."
case "$*" in
    "") out=target/cuda; features=driver-abi ;;
    --vendor-interop) out=target/cuda-interop; features=driver-abi,vendor-interop ;;
    *) echo "Usage: $0 [--vendor-interop]" >&2; exit 2 ;;
esac
cargo rustc --lib --crate-type staticlib --release --locked --offline --target-dir "$out" --features "$features"
# Keep the normal cdylib's other API families out of the Driver API target.
printf '%s\n' '{ global: cu[A-Z]*; local: *; };' > "$out/exports.map"
cc -shared -Wl,-soname,libcuda.so.1 -Wl,--version-script="$out/exports.map" \
    -Wl,--gc-sections,-z,defs -Wl,--whole-archive "$out/release/libnvidia_userspace_re.a" \
    -Wl,--no-whole-archive -ldl -lm -lpthread -o "$out/release/libcuda_driver.so"
ln -sfn release/libcuda_driver.so "$out/libcuda.so.1"
ln -sfn libcuda.so.1 "$out/libcuda.so"
printf '%s\n' "$PWD/$out/libcuda.so.1"
