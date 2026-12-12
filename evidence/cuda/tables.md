# CUDA 12.0 shared runtime on the Rust driver

Evidence ID `ev_72fc3d578171f2f606725b1e7f6eb9a2fe12fd40e4e54a06cd37ae64e9231ed5`
identifies the [runtime report](c4-live/runtime.json) by SHA-256. Shared
cudart invoked the Rust driver to run vectorAdd (65 elements) and matrixMul
(9×9, four 8×8 blocks) on TU117. Both matched the CPU checks and vendor
stdout byte for byte. Each process was traced for libcuda opens. The native
children opened only target/cuda/libcuda.so.1. The separate interop run
required both the bridge and vendor files. Neither test changes the system
loader configuration.

```sh
tools/build_cuda.sh
python3 validation/verify_cuda_device.py
python3 validation/verify_cuda_runtime.py
python3 validation/verify_cuda_runtime.py --vendor-interop
```

## Runtime interfaces

The [GDB capture](cudart.md) supplies UUID bytes and entry offsets. A
second run placed breakpoints on the addresses returned through
cuGetProcAddress_v2 and recorded arguments at the private entries. Public
references include [ZLUDA's runtime ABI observations](https://github.com/vosen/ZLUDA/blob/ddfd719effbe3d42e1f64347856df7a89466289d/dark_api/src/lib.rs),
the installed CUDA 12.0 cuda.h and fatbinary_section.h, and
[RFC 1319](https://www.rfc-editor.org/rfc/rfc1319) for the MD2 algorithm
and substitution table. The Rust implementation uses the local process,
thread, actual tables, GPU UUID and PCI location. An independent check
using system Nettle matched the vendor's 12002 result in the same process.
The digest unit test includes three RFC vectors.

* The first runtime table returns an unretained primary handle through
  slot 2. The primary context is held independently from its stack bindings.
* Callback slots 2 and 6 expose initially zeroed storage, with counts
  1024 and 14. The tools TLS header reports 24 bytes. Instrumentation
  slots outside this unhooked runtime path remain unimplemented.
* Context-local storage supports registration, lookup, deletion and a
  destructor at teardown. The runtime registered a value for the current
  context using a null handle. The fifth table supports the three version
  requests 12000, 12001 and 12002.
* cuLibraryLoadData received a version 1 wrapper (0x466243b1), zero JIT
  options and CU_LIBRARY_BINARY_IS_PRESERVED. Within its 0xba55ed50
  container the driver selects the uncompressed SM75 ELF. The module
  is associated with the current context. Multi-context propagation,
  linking, general JIT options and other container variants remain open.

The extended device probe compared 129 attributes, lazy module mode, all
five table headers, callback counts, device and current-context results.
Serialized result SHA-256 Evidence ID
`ev_44beb8f7530adf50849dba086e85fcc7b824665d9a7627032227614e896a558e`.
The 1032 property bytes returned by cudaGetDeviceProperties also matched.

## Failures found in development

A late runtime release aborted the test process when Rust TLS was already
gone. The registry now uses try_with and returns CUDA_ERROR_DEINITIALIZED.
A separate host SIGSEGV in ggml startup and its isolated property probe
came from treating callback record counts as byte lengths. The property
path read offset 0x6e0 beyond the original buffer and called an absent
instrumentation entry. The buffers now reserve 16 bytes per index. Both
failures were reproduced and resolved without a GPU hang. The original
VMM-enabled ggml build subsequently detected the GPU and stopped on the
missing cuMemGetAllocationGranularity symbol.

## Multi-entry and aggregate follow-up

The [aggregate test](../../validation/cuda/aggregate.cu) selects two
different functions from one nvcc translation unit. The first consumes a
12-byte uint3 and the second an 80-byte struct on the same nonblocking
stream. An event orders completion before an asynchronous download.
All 20 integers matched the CPU calculation and the vendor child. The
[updated report](c4-live/aggregate.json) has SHA-256 Evidence ID
`ev_0070508e1a2676a32831dafbe31f2af8c1ebf796ac61e732b2a98af2c349ac552`.

The upper bits of the observed KPARAM_INFO word give the argument byte
count after shifting by 18. The low 18 bits must match 0x1f000.
Text, constant bank and parameter metadata are now checked per entry.
The loader rejects selected kernels needing executable relocations,
auxiliary constant bank 2 or nonempty static shared storage. The driver's
PCI bus query also matched the vendor for capacities 8, 12, 13, 16 and 32,
including truncation status and untouched bytes.
