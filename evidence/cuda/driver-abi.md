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

This is a single-device Linux x86-64 path. A process-wide registry owns the contexts.
Each thread has its own current-context stack. Context flags support the default
and MAP_HOST, and pinned allocations support the default and DEVICEMAP.
Mapped host pointers and GPU addresses can differ. Device allocations use GPU-only mappings.
Copies require nonzero sizes and disjoint ranges for DtoD. Pageable host transfers use staging. Failures outside tested cases
have partial status translation. Asynchronous execution,
instrumentation and module linking need separate validation.

## Procedure lookup

The loader test compares returned addresses with the expected symbol in
each library, including the legacy and five-argument cuGetProcAddress ABIs.
It also invokes cuDriverGetVersion through a resolved pointer and checks
the owning file by device and inode. The [differential probe](../../validation/verify_cuda_lookup.py)
passed 2670 comparisons against 595.112.07, including optional query output,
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
of its context or until unload. It supports multiple entries with the
observed parameter layout. PTX beginning with a version directive goes
through the installed /usr/bin/ptxas at -O3. The expanded PTX and cubin probe checks all 16 function attributes
for the vector fixture. Both runs returned identical output, SHA-256 Evidence ID
`ev_cb9d0aff4324639dde089df886c1ded6fe633985b33c0dec277b314382abd4e4`.
The current limits cover ordinary unlinked TU117 kernels without launch bounds.
Device code residency and synchronous cuLaunchKernel passed the
[vector tests](compute.md). The [CUDA 12 runtime](tables.md) also loads multi-entry fatbins. The [paired UMOV relocation subset](compute.md) supports initialized global tables.

## TU117 device metadata

After building the native library, run `python3 validation/verify_cuda_device.py`.
The original device-only comparison produced identical serialized results
in both children, SHA-256 Evidence ID
`ev_45a86b6739664e937eb79e756a1d36e9f649f3708c6d7789a9f7bcb7f3ae2593`.
The probe checks 122 attribute IDs, cuDeviceGetName with seven buffer
lengths including the 64-byte write ceiling, both UUID ABIs and
cuDeviceTotalMem_v2. RM reported 0xe83b0000 usable framebuffer bytes.

The name, UUID, PCI attributes and heap are obtained from the live device.
Other attributes use measured limits for the specific 1f95 hardware,
driver and host configuration gated by ContextDevice::open. They describe
hardware capabilities. Features such as memory pools still require API
implementations, as recorded in the ledger. Rerun the probe on configuration
changes. It compares UUID digests in memory without publishing the UUID.

## Primary context and current-context bindings

The extended device probe's SHA-256 Evidence ID is
`ev_874dfdf5f68ad8c7136e311308939aba2701948a8613e1a55dbaa98fcc1dc038`.
Two retains returned the same primary handle without changing the current
context. After setting it current, push/pop preserved the original binding
and cuCtxGetDevice returned zero. The context synchronized after a legacy
release, detached on a null set and was released through the v2 ABI.
The separate 195-grid test with explicit context creation still matched.
The [thread probe](../../validation/cuda/thread_context.c) retained the same
primary handle on two threads. A worker with an initially empty stack
bound it, filled a device allocation belonging to the parent and
detached. The parent preserved its binding and read back all sixteen
bytes after the join. Both drivers returned output SHA-256 Evidence ID
`ev_1c712ecc21e27e374111d5a1beeaf75a4e343b3814c1847cba14013420809873`.
The registry mutex serializes submissions and owns every reference to
the channel. Per-thread default streams have separate identities.

Falcon-H1R-7B Q4_K_M previously failed with cuCtxSetCurrent(0x1000)
returning 201 on the llama-cli loader thread. With the shared registry
it offloaded 30/45 layers, allocating 2847.29 MiB on CUDA0, matching
NVIDIA. The next failure in warmup was cudaMemcpy2DAsync in ggml_cuda_cpy.

## Serialized streams and events

The [two-stream SDK probe](../../validation/cuda/streams.c) runs with
`python3 validation/verify_cuda_device.py`. It checks the RM heap against
cuDeviceTotalMem, creates default and nonblocking streams, reads the flags,
queries an unrecorded event and reuses it eight times. Each iteration
orders a pinned upload, unaligned byte fill, device copy and pinned
download across the two streams. Event and stream queries succeeded after
synchronization. Both drivers returned 32,776 matching bytes, SHA-256
Evidence ID `ev_5ac469ec1624fcae9dd420be60c6a388c3190f714f6ccf48a1e9cf469d071297`.

All work in a context shares one channel and completes before the call
returns. The Async entry points can therefore block the host. An event
record submits and waits for a channel fence and retains the completed
sequence number. Stream concurrency, timing, priority, capture and
interprocess event semantics have no coverage here. Free memory is a live
RM value. Tests compare bounds and total heap because free space changes
with context allocations.

## Virtual memory for the ggml pool

The [CUDA VMM probe](../../validation/cuda/vmm.c) is part of
`python3 validation/verify_cuda_device.py`. Minimum and recommended
granularity were both 2 MiB. The test reserved a 32 GiB **virtual**
interval, created two physical 2 MiB allocations and used RM-backed UVM
mappings. One was filled, unmapped, then remapped one page higher. The
handles were released before access was granted to the final mappings.
Readback preserved both distinct GPU fill patterns. Unmapping both pages
in one call and releasing the reservation succeeded. The 514-byte readback
matched, SHA-256 Evidence ID
`ev_176b60100f5e2c8b219b7e192295b38c82cb14e68cca8e047d666aa80dae6070`.

This subset supports one device, whole allocation mappings, no export
handles, zero address hint, one active mapping per physical allocation,
and read/write access. A context-local allocator reserves high virtual
addresses. cuMemMap creates the UVM range and cuMemSetAccess installs
the mapping. Physical buffers are GPU-only. Device copy operations
spanning separate physical allocations are outside this probe.

## Maximum dynamic shared memory

The module probe now sets attribute 8 through one function handle and
reads it through a repeated lookup. PTX and cubin agreed on -1, 0, 128,
49152, 65536 and 65537. Invalid values left the prior setting unchanged.
The combined probe output has SHA-256 Evidence ID
`ev_e48ce630e3a5abe2dd77bf4aaf67b1592560c3c5fbb265d61342f74ff91eeba4`.
Other setters remain unsupported. The [submission cap](compute.md)
is 48 KiB including static storage. The opt-in property alone does
not establish that a 64 KiB grid can run.

## Copies inside one allocation

The extended streams probe alternates both directions of a 1025-byte
copy between offsets 13 and 3072 of the same 4097-byte device buffer.
The CPU reference and both CUDA paths matched across eight iterations,
SHA-256 Evidence ID
`ev_b244e9dc9d679eea2cdaf1c5a168c423e015db2c9a1f6c3eaf762352c61052ab`.
The copy queue checks both ranges and rejects overlap before submission.

## Device-only pitched transfers

The on-disk CUDA 12 SDK header defines the 128-byte CUDA_MEMCPY2D_v2
layout on Linux x86-64. Each 56-byte plane carries X in bytes, Y in rows,
the memory type, host/device/array addresses, and pitch. The last two
size_t fields specify width in bytes and height in rows. Falcon's copy
in ggml-cuda/cpy.cu:478 uses cudaMemcpy2DAsync with device endpoints.

The driver validates the stream, pitch, checked offsets, final extent
and disjoint bounding ranges before emitting any C5B5 methods. It uses
up to 64 of the validated linear copy packets per submission and waits
for completion before reusing the 4096-byte command region. This
synchronous implementation excludes host endpoints, CUDA arrays and
overlapping rectangles. Unified addresses must resolve to device mappings.

The direct export is cuMemcpy2DAsync_v2. The Falcon launcher opts into
advertising this partial implementation through cuGetProcAddress with
`NVIDIA_USERSPACE_RE_DEVICE_2D=1`. The existing pre-init lookup validator
has a fixed list of targets, omitting this symbol. With the option on,
its recorded lookup for cuMemcpy2DAsync version 3020 fails at the vendor
probe because the target is absent from that list. The default profile
passes unchanged. The [additional validator](../../validation/verify_cuda_pitched.py)
enables the option, inspects ELF export addresses and compares all
resolved requests in the 383-entry capture to the matching NVIDIA ABI.
It verifies 62 resolved requests, including cuMemcpy2DAsync_v2. NVIDIA
also has distinct entry addresses for cuDeviceGetUuid and cuDeviceGetUuid_v2.
The native driver keeps those entry identities separate even on TU117.

The [SDK probe](../../validation/cuda/pitched.c) copied 67 rows of
97 bytes between different pitches and nonzero X and Y offsets using a
nonblocking stream. All 17,664 destination bytes, including untouched
padding, matched the host reference and NVIDIA. Output SHA-256 Evidence ID
`ev_0f81b391332d30c332065a021b7eece99e585ca111293b1738ccdc4deac04879`.

```sh
tools/build_cuda.sh
python3 validation/verify_cuda_pitched.py
```
