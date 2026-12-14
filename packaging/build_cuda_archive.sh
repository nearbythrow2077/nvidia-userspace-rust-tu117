#!/bin/sh
# Assemble a process-local CUDA distribution from a clean checkout.
set -eu
cd "$(dirname "$0")/.."
test -z "$(git status --porcelain)" || { echo "Use a clean checkout" >&2; exit 1; }
version=$(python3 -c 'import tomllib; print(tomllib.load(open("Cargo.toml", "rb"))["package"]["version"])')
name="nvrs-cuda-tu117-$version-amd64"
out="$PWD/dist/$version"
mkdir -p "$out"
test ! -e "$out/$name.tar.xz"
tools/build_cuda.sh
stage=$(mktemp -d "$PWD/target/cuda-archive.XXXXXXXX")
dir="$stage/$name"
mkdir -p "$dir/lib" "$dir/validation"
install -m 755 target/cuda/libcuda.so.1 "$dir/lib/libcuda.so.1"
install -m 644 LICENSE evidence/device-backend/NVIDIA-UAPI-NOTICE.txt \
    evidence/rm-backend/NVIDIA-RM-UAPI-NOTICE.txt "$dir/"
install -m 644 "packaging/RELEASE_NOTES-v$version.md" "$dir/README.md"
install -m 644 validation/verify_cuda_memory.py "$dir/validation/"
sed -e 's|/\.\."|/."|' -e '/^tools\/build_cuda.sh /d' -e 's|target/cuda|lib|' \
    tools/run_cuda_falcon.sh >"$dir/run-falcon.sh"
chmod 755 "$dir/run-falcon.sh"
sh -n "$dir/run-falcon.sh"
git rev-parse HEAD >"$dir/SOURCE_COMMIT"
tar --sort=name --mtime="@$(git log -1 --format=%ct)" --owner=0 --group=0 \
    --numeric-owner -cJf "$out/$name.tar.xz" -C "$stage" "$name"
