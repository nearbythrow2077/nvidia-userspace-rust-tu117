# Native CUDA Driver API subset on TU117

The SDK memory probe was linked once against 595.112.07. It ran unchanged
against the installed vendor driver and the isolated Rust libcuda.so.1, with
the actual loader selection checked before each run. It uses cuInit, single
device enumeration, cuCtxCreate_v2 with CU_CTX_MAP_HOST, pinned host memory
and its mapped address, device allocation, GPU byte fill including unaligned
edges, synchronous copies in three directions, synchronization and teardown.
The tiny run and all 264 stress cases matched. No GPU timeout, hang or crash
was observed. Reusing command storage reduced native UVM map calls in the
stress case from 2,642 to 1,058.

| Evidence ID (SHA-256) | Artifact |
|---|---|
| `ev_7cb33d6b95e9075b9d30677fe747d9fd3de61229758103c58c8c1ce2e29b7d74` | [one byte](c4-live/tiny.json) |
| `ev_874f793909d1afb6ca40ec711cd1f575708985b16ec0fdbe190c87ba5985bf2e` | [stress](c4-live/stress.json) |

```sh
validation/verify_cuda_loader.sh
python3 validation/verify_cuda_memory.py --driver-abi --outdir "target/abi-$(date +%s)"
```

The [ledger](../parity/cuda-ledger.md) separately records metadata, the
15 additional native calls in this probe, two procedure lookup ABIs, four
module and function calls and the optional vendor bridge.
All calls in the native target use this project's Rust implementation.
The normal package keeps its own API surface. The build script links a
Rust static library with a CUDA-only export map in a scratch directory.

## Limits

This is a single-device Linux x86-64 path. Context ownership is thread-local.
Handles cannot migrate across threads. Context flags support the default
and MAP_HOST, and pinned allocations support the default and DEVICEMAP.
Mapped host pointers and GPU addresses can differ. Device allocations retain
a CPU map and consume BAR1. Copies require nonzero sizes and separate buffers
for DtoD. Pageable host transfers use staging. Failures outside tested cases
have partial status translation. Asynchronous execution,
private export tables and module linking need separate validation.

## Procedure lookup

The loader test compares returned addresses with the expected symbol in
each library, including the legacy and five-argument cuGetProcAddress ABIs.
It also invokes cuDriverGetVersion through a resolved pointer and checks
the owning file by device and inode. The [differential probe](../../validation/verify_cuda_lookup.py)
passed 906 comparisons against 595.112.07, including optional query output,
invalid flags, out-of-range versions, missing names and output-slot changes.

The native resolver exposes only implemented signatures. For example,
cuCtxCreate versions 3020 through 11039 select v2. Later context creation
ABIs, older 32-bit memory APIs, per-thread default-stream copy variants and
other unsupported functions stay unavailable even when the vendor provides
them. The [shared runtime trace](cudart.md) describes what remains.

## File-based module lifecycle

```sh
tools/build_cuda.sh
python3 validation/verify_cuda_vector.py --module-only --native-dir target/cuda --outdir "target/modules-$(date +%s)"
```

[Module report](c4-live/module.json) SHA-256 Evidence ID
`ev_13721cbcb0de94a853ef066d5a43ee69bd3f1bc9aed147f05dab9404dbb8721b`.
The same SDK executable called cuModuleLoad, cuModuleGetFunction,
cuFuncGetAttribute and cuModuleUnload with the [SM75 vector fixture](vector-add.md)
in both file formats. Both drivers returned 12 registers, binary version 75,
a stable function handle for repeated lookup, 301 for a missing file and
500 for a missing symbol. All context and module lifecycle calls succeeded.

The native module holds the parsed image in host memory for the lifetime
of its context or until unload. It supports one scalar entry with the
observed parameter layout. PTX beginning with a version directive goes
through the installed /usr/bin/ptxas at -O3. Only register count and binary
version attributes are implemented. Device code residency and synchronous cuLaunchKernel passed the
[vector tests](compute.md). Relocation, fatbins and in-memory module inputs remain open.
