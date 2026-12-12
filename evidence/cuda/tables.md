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
  container the driver selects an SM75 ELF, with optional raw LZ4 compression. The module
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
The [launch tests](compute.md) cover paired UMOV relocations, bank 2
and combined static and dynamic shared memory up to 48 KiB. The driver's
PCI bus query also matched the vendor for capacities 8, 12, 13, 16 and 32,
including truncation status and untouched bytes.

## cuBLAS 12 startup and module globals

After 888 successful CUDA0 cases the full test process aborted during
cuBLAS initialization. A standalone vendor trace showed cuMemFree(0)
succeeded with the context current, then cuLibraryLoadData selected a
data-only module in libcublasLt.so.12. Its SM75 record has a 64-byte
header, flags 0x2011 and 374 compressed bytes before alignment padding.
The Rust decoder and system LZ4 library agreed on all 1032 ELF bytes,
SHA-256 Evidence ID
`ev_6f05759a311721a468770f1d933ef11fe89b5876f464506fee4c28c1ebb9b0f7`.
The 112-byte deviceConstants object occupies .nv.global.init. Rust
resolves its name through .symtab and .strtab. The allocation belongs
to the module and is shared between kernel relocations and symbol
queries. Uninitialized storage and relocations into data remain open.

The expanded [runtime comparison](../../validation/verify_cuda_runtime.py)
passed cuBLAS create/destroy, SHA-256 Evidence ID
`ev_94c7c8e22875b9d66c7f1974fa6322f4b551de0b58e9cc6583f714659476dd1d`.
The globals sample checks cudaGetSymbolSize, cudaGetSymbolAddress and
direct reads after kernel writes. Its output still matches the
[global relocation report](compute.md). Both tests ran in isolated
children with driver-open tracing. A separate SGEMM probe reached
cuBLAS status 15 after initialization, before any multiply launch.

## cuBLAS context and occupancy queries

A guarded cuBLAS 12 SGEMM trace on the TU117 showed two private calls.
The 24-byte 42d85a81 table at offset 16 returned the current context or
null. Table 21318c60971432488ca641ff7324c8f2 had a 760-byte header and
offset 32 returned the same 64-bit value as cuCtxGetId for three live
contexts (1, 2, 3). The Rust implementation supplies those measured slots.
The expanded device test's SHA-256 Evidence ID is
`ev_9a1d65350187a15cb1bd74dcfd6a5eb135f2b2519bec0c00f191f73bbc3b2414`.

The TU117 occupancy estimate uses four 16384-register partitions, 256
registers per warp allocation unit, 32 resident warps, 16 resident blocks
and 256-byte shared storage increments. The module comparison checks the
plain and flags APIs on nine block sizes and six dynamic sizes with both
PTX and cubin. SHA-256 Evidence ID
`ev_4002278688c24c6827185c8e3da5456df2c134e01d90472b581997782c95be81`.
This estimates capacity. Launch still checks bounds and the 48 KiB guard.

The small SGEMM module contained images for SM50, 60, 61, 70, 80, 86
and 90. The SM70 ELF had SHA-256 Evidence ID
`ev_15022a18c38666ea8ed702e356b16d79388be282082e8491f1db69f82631f6fb`.
The loader prefers SM75, otherwise selecting SM70 for this GPU. An SM70
reassembly of vector_add.ptx matched all 65 sums. After this change
[blas.cu](../../validation/cuda/blas.cu) returned 7, 10, 15 and 22 on
both drivers, SHA-256 Evidence ID
`ev_0f4721dd539f62fa027d304c2f2ba3ccccf192b67fcabbe553d35016fed91739`.
The same ggml build passed the previously failing batched multiply in
`--op REL_BIAS --pattern '^K=17,'`, SHA-256 Evidence ID
`ev_474612d83c7b025a11992f9eded713d484de6c7468a4e50fb42489e5eb91fb9f`.
An unfiltered run passed 1093 cases before a different relocatable
SGEMM image failed to load and ggml aborted on the host. No Xid occurred.

## Transposed SGEMM and stream IDs

The existing ggml DSV4_HC_POST case selected a transposed cuBLAS product
with m=4, n=64 and k=384. The selected SM75 image is ET_REL, SHA-256
Evidence ID `ev_801af0cbb98a286db26458dfb9aff19764fe6e22b2939ef1a4fead208b2baa4b`.
For volta_sgemm_32x32_sliced1x4_tn the SDK gave 86 registers, 640 maximum
threads, 32768 static shared bytes and two resident blocks at 128 threads.
The ELF contained a zero-filled PROGBITS .nv.shared of the same length
and an R_CUDA_32 marker at byte 32764 referencing the undefined symbol
shmem_reloc_volta_sgemm_32x32_sliced1x4_tn with addend zero. Rust accepts
only this marker layout for ET_REL. General linking remains unsupported.

The first standalone default-stream reproducer hit a host SIGSEGV in
cuBLAS via a null private slot. Vendor calls into the 760-byte table at
offsets 408 and 312 resolved stream handles then produced 64-bit IDs.
The result agreed with cuStreamGetId on null, legacy, per-thread, default
and nonblocking streams. Null and legacy shared an ID. Tests compare
identity and uniqueness rather than assuming specific numeric values.
The extended runtime probe checked all 260 SGEMM values against a CPU
reference and NVIDIA. SHA-256 Evidence ID
`ev_a88cc45cf1804397d880eb158509e1ae9404e8fe84b2ad0ac86b0b4657988ab2`.

The following selection passed in verify_cuda_ggml.py, SHA-256 Evidence ID
`ev_c8c814adfc07db83f7f65ce27c978985a33a0a9cfd6dc3731a9ac0d7060066e8`.

```sh
python3 validation/verify_cuda_ggml.py --bin-dir "$HOME/Projects/llama.cpp/build/bin" \
    --op DSV4_HC_POST --pattern '^wtype=q4_0,n_embd=96,n_tokens=64,gated_pre=1' \
    --outdir "target/ggml-$(date +%s)"
```
