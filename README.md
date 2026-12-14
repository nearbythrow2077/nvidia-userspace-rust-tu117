# NVIDIA userspace reconstruction in Rust

This project contains a runnable reconstruction of selected host-side NVIDIA driver routines from the **595.99.02** reference release. REA supplied static binary evidence; direct calls to the original libraries supplied the behavioral oracle. The Rust library has its own name, `libnvidia_userspace_re.so`.

The **0.4.0 default build covers 41 native exports**, including NVML lifecycle, identity, lookup, process-name, framebuffer-memory, BAR1-memory, GPU-temperature, performance-state, clock and utilization queries. Initialization allocates a kernel Resource Manager client. Memory and telemetry queries create and retain device/subdevice objects and read live kernel data; shutdown releases the owned objects. Its independent Rust backend does not load NVIDIA's userspace libraries. **Full one-to-one parity remains unachieved.** Rendering, video encoding, most telemetry and full device management remain unimplemented. A [separate CUDA target](#cuda-export-status) runs scoped GPU workloads on TU117. Installing this library under NVIDIA library names would not provide a working replacement driver.

[Release v0.4.0](https://github.com/nearbythrow2077/nvidia-userspace-rust-tu117/releases/tag/v0.4.0)
provides the default Debian package and a separate experimental TU117 CUDA archive.
Use the CUDA archive or the [source launcher](#cuda-export-status) for Falcon.
The checked-in `bin/` artifacts are historical builds.

## Build and run

The Rust crate has no external dependencies. Rust 2024 edition is required; verification used rustc 1.98.1 on Linux x86-64.

```sh
cargo build --release --locked --offline
cargo run --example query --locked --offline
cargo test --locked --offline
cargo clippy --all-targets --locked --offline -- -D warnings
```

The supplied x86-64 binary and C demo can also run directly:

```sh
./bin/query
./bin/devices
```

To link the C example against a fresh Cargo build:

```sh
cc -std=c11 -Wall -Wextra -Werror examples/query.c -I include \
  -L target/release -lnvidia_userspace_re \
  -Wl,-rpath,"$PWD/target/release" -o target/query
./target/query
```

The C header is `include/nvidia_userspace_re.h`. `examples/devices.c` links the same way as `examples/query.c`. The device demo needs access to `/dev/nvidiactl`, the GPU device nodes, `/proc/driver/nvidia`, and PCI sysfs. The backend supports **595.99.02** and **595.112.07** and completes a strict version handshake before using the RM UAPI. On the tested host it prints:

```text
GPUs: 1
GPU 0: NVIDIA GeForce GTX 1650 Ti
  UUID: GPU-b75db427-27a3-be68-c44e-fdb9b343a7db
  PCI: 00000000:01:00.0
  VBIOS: 90.17.4C.00.1D
  Framebuffer bytes: total=4294967296 reserved=398786560 free=3847356416 used=48824320
  BAR1 bytes: total=268435456 free=263913472 used=4521984
```

Only the differential validators load the original NVIDIA libraries to compare results. Initialization opens the kernel control node read/write, checks its version, enumerates cards and allocates an RM root client. Name, UUID, VBIOS and subsystem metadata are correlated with kernel records. The first memory query maps the GPU's kernel ID to its RM instances, registers an owned GPU fd, allocates device/subdevice objects, and issues `NV2080_CTRL_CMD_FB_GET_INFO_V2` (`0x20801303`). Objects persist until shutdown. Public UAPI declarations retain their [OS UAPI notice](evidence/device-backend/NVIDIA-UAPI-NOTICE.txt) and [RM UAPI notice](evidence/rm-backend/NVIDIA-RM-UAPI-NOTICE.txt). No GPU workload or setting is changed.

## Debian package and GitHub release

The experimental amd64 package installs the library under
`/usr/lib/x86_64-linux-gnu/nvidia-userspace-re/`, the C header under
`/usr/include/nvidia-userspace-re/`, and two commands: `nvrs-query` and
`nvrs-devices`. Its runtime dependencies are generated from the actual ELF
symbols; this release needs `libc6 (>= 2.34)` and `libgcc-s1 (>= 4.2)`.
GPU queries from a development build require the 595.99.02 or 595.112.07 kernel driver.

The historical [v0.2.0 source tag](https://github.com/nearbythrow2077/nvidia-userspace-rust/tree/v0.2.0) remains available.
The original v0.1.0 and v0.2.0 package files and validation attachments are
archived offline.

Build from a clean source checkout without root or network access:

```sh
python3 packaging/build_deb.py
python3 packaging/verify_deb.py \
  --package dist/0.4.0/nvidia-userspace-re_0.4.0-1_amd64.deb \
  --outdir /tmp/nvrs-deb-check-new --with-live --with-regressions
```

Build tools: Rust/Cargo, Python 3.11+, a C compiler, GNU binutils, `dpkg-dev`
and `dpkg`. Verification also uses `lintian`; hardware-backed API comparisons
need the recorded original NVIDIA libraries and actual device access.
The builder uses the Git commit timestamp as `SOURCE_DATE_EPOCH`, normalizes
archive ownership, permissions, timestamps and gzip headers, strips binaries,
and writes `SHA256SUMS` and `build-info.json`. Verification extracts into a new
directory, checks all file hashes, paths, dependencies, ownership and C exports,
compiles against the extracted header, and runs the relocated demos. It does
not install the package or change the host package database. The package verifier
writes a validation report. Use `--allow-dirty` for local packaging development.

The builder writes into `dist/<upstream-version>/`. The Debian package
contains the private library and demos. It leaves system CUDA files untouched.

## Before/after benchmark

`tools/benchmark_userspace.py` measures **NVML API latency** using a compiled
C timing loop. Python does not sit inside the timed calls. It saves raw samples,
median, median absolute deviation, and p95 of batch means for fourteen API calls
and a complete initialization/shutdown cycle. These are warm-library timings;
the first initialization is recorded separately as a single observation.

Before installing the Rust package, save your NVIDIA baseline from this checkout:

```sh
python3 tools/benchmark_userspace.py run --backend system \
  --label before --output ~/nvidia-before.json
```

After installing the `.deb`, explicitly select its Rust library and compare:

```sh
python3 tools/benchmark_userspace.py run --backend rust \
  --label after --output ~/nvidia-after.json
python3 tools/benchmark_userspace.py compare \
  ~/nvidia-before.json ~/nvidia-after.json --output ~/nvidia-comparison.json
```

Installing the `.deb` leaves system NVIDIA libraries in place. `--backend system`
loads `libnvidia-ml.so.1`; `--backend rust` loads only the installed private Rust
library and fails clearly if it has not been installed. Use `--library PATH` to
benchmark an explicit local build or an extracted package without installation.
Each report prints and hashes the actual loaded file. The comparison warns if
both runs measured identical library bytes.

The first run needs a C compiler (`cc`); the helper is cached under `target/benchmark/`.
Default settings use 21 samples per case, target 50 ms per sample, and pin the
benchmark child to the first CPU permitted by its affinity. Both runs should
use the same CPU; `--cpu N` selects one explicitly. Keep power mode and background
activity similar. Saved host metadata includes affinity, CPU model, governor,
observed frequency/load, kernel and AC-power state. The tool changes only its
own child CPU affinity and creates one owned process with a stable command line
for the process-name case. It does not change GPU clocks, power settings or drivers.

Queries must succeed during timing, lookup handles are checked by UUID, and
the comparison withholds ratios for mismatched outputs, hardware, native harness
or benchmark settings. Negative latency change means faster. JSON results
preserve raw samples and cannot be overwritten accidentally. Use the default
settings for your baseline; the shorter validation runs in
`validation/benchmark-tool/` check that the tool works and are not performance claims.

This measures the common supported API surface. The Rust backend implements
less of the full driver stack and caches static identity, so lower call latency
does not establish full-driver equivalence or a GPU throughput improvement.
Rendering, FPS, CUDA kernels, video encoding and telemetry workloads are outside
this benchmark. The library now supports selected memory and temperature queries. Batch p95 is not per-call
tail latency, and no overall score or statistical significance is claimed.

Run the comparison logic tests without GPU access:

```sh
python3 -B validation/test_benchmark_comparison.py
```

## Reconstructed public entry points

| Component | Entry point | Recovered behavior |
|---|---|---|
| NVML | `nvmlErrorString` | All 31 recognized error codes, permanent strings, shared unknown fallback |
| NVML | `nvmlSystemGetNVMLVersion` | `13.595.99.02`, null and size errors, exact output extent |
| NVML | `nvmlInit`, `nvmlInit_v2`, `nvmlInitWithFlags`, `nvmlShutdown` | Driver connection, reference counting, observed initialization flag behavior |
| NVML | `nvmlDeviceGetCount`, `_v2` | Physical device count and initialization/argument guards |
| NVML | `nvmlDeviceGetHandleByIndex`, `_v2`, `nvmlDeviceGetHandleByUUID`, `nvmlDeviceGetHandleByPciBusId`, `_v2` | Opaque handles, index/UUID/PCI matching, legacy failure writes, exact libc hexadecimal parser |
| NVML | `nvmlDeviceGetIndex`, `nvmlDeviceGetMinorNumber` | Current index and kernel device minor |
| NVML | `nvmlDeviceGetName`, `nvmlDeviceGetUUID`, `nvmlDeviceGetVbiosVersion` | Kernel-backed identity and exact buffer behavior |
| NVML | `nvmlDeviceGetArchitecture`, `nvmlDeviceGetCudaComputeCapability` | Physical-device architecture and compute capability from cached RM replies |
| NVML | `nvmlDeviceGetPciInfo`, `_v2`, `_v3` | Original 32/36/68-byte layout writes, preserved array tails |
| NVML | `nvmlSystemGetDriverVersion` | Kernel release verified during initialization |
| NVML | `nvmlSystemGetProcessName` | Raw `/proc/<unsigned pid>/cmdline` reads, truncation and error behavior |
| NVML | `nvmlDeviceGetMemoryInfo`, `_v2` | Live framebuffer counters, separate v2 reserved memory, legacy reserved+used accounting, version/status/write behavior |
| NVML | `nvmlDeviceGetBAR1MemoryInfo` | Live BAR1 counters and recovered physical-device output behavior |
| NVML | `nvmlDeviceGetTemperature` | Discovered GPU sensor, live thermal RM queries, cached discovery/error results, recovered retries and exact output behavior |
| NVML | `nvmlDeviceGetPerformanceState`, `nvmlDeviceGetPowerState` | Live P0–P15 or UNKNOWN state, exact mask decoding and recovered ordinary RM-control retries |
| NVML | `nvmlDeviceGetClockInfo` | Current graphics, SM, memory and video clocks in MHz, with cached clock-domain discovery |
| NVML | `nvmlDeviceGetUtilizationRates` | GPU and memory-controller utilization percentages via the same clock-domain cache |
| CUDA | `cuGetErrorName` | All 102 entries in this build's error dictionary; unknown clears the output pointer |
| CUDA | `cuGetErrorString` | All 102 descriptions, invalid-code and null-output behavior |
| CUDA | `cuDriverGetVersion` | Observed driver-interface value `13020`, null validation |
| NVENC | `NvEncodeAPIGetMaxSupportedVersion` | Observed packed value `0xd0`, exact 4-byte write, null validation |
| Optical flow | `NvOFGetMaxSupportedApiVersion` | Observed packed value `0x50`, exact 4-byte write, null validation |
| TLS helper | `_nv023tls` | Ten-byte version handshake including NUL, static version fallback |
| TLS helper | `_nv021tls` | Set the independent process-wide flag to one |
| TLS helper | `_nv028tls` | Read the independent process-wide flag |

The recovered internal NVENC packed-version decoder is available as Rust's `nvenc::decode_api_version`. The project-specific C export `nvrsNvencDecodeApiVersion` exists for differential tests; it is not an NVIDIA public API.

The three TLS scalar exports do not supply the original library's TLS dispatch ABI. That ABI includes seven actual ELF `STT_TLS` data exports and thread-pointer-relative relocations. Rust's stable `thread_local!` interface does not recreate those exported ELF objects; no ordinary globals were substituted. Only the separate process-wide flag uses a Rust relaxed atomic; this adds data-race safety without claiming synchronization behavior from the original plain loads/stores.

Version values are build observations. The native CUDA and NVENC functions cover the ordinary unhooked paths listed above. String addresses differ between the original and reconstructed libraries; contents, lifetime, and observed same-library aliases are tested.

## TU117 class selection and optional driver integration

Rust callers can open a kernel-backed session with `linux_backend::connect(0)` and call `DriverSession::gpfifo_selection(index)`. It queries RM architecture and supported-class data, applies the recorded TU117 preference order, and returns both the architecture default and the selected class. On the tested TU117 with driver 595.112.07, both were `0xc46f`. The shipped selection policy covers the verified TU117 architecture and implementation pair and runs before any channel allocation.

Build with `cargo build --release --features vendor-interop` to add the CUDA context, module, and link entry points and the three Vulkan ICD loader entry points. CUDA calls use the installed `libcuda.so.1` for context and RM/UVM resource lifecycle and for PTX compilation through the public module/link API. Vulkan calls use the installed `libGLX_nvidia.so.0`, which selects the GLX or EGL backend. CUDA callers can use the SDK's Driver API declarations for the provided functions. Vendor context, module, and Vulkan handles retain the vendor's ownership rules. The default build keeps the independent Rust and RM paths.

On 595.112.07, the bridge created and destroyed a CUDA context, reproduced the recorded SM75 cubin at each tested optimization level, and returned status 218 for invalid PTX. The system Vulkan loader enumerated one GPU through a temporary ICD manifest in both X11 and headless runs. The native Rust context below provides a separate resource lifecycle. Independent Vulkan implementation and PTX compiler internals remain open reconstruction work. [CUDA module and link ABI](https://docs.nvidia.com/cuda/cuda-driver-api/cuda_driver_api/group__CUDA__MODULE.html) · [Vulkan loader ICD interface](https://github.com/KhronosGroup/Vulkan-Loader/blob/main/docs/LoaderDriverInterface.md)

### Native TU117 context

On driver 595.112.07, `cuda_context::ContextDevice::open(index)` retains the RM device connection and a UVM GPU registration. Each `create_context()` allocates a private GPU VA space, one Turing GPFIFO channel, and a shared backing allocation for the CPU/GPU-mapped ring and USERD. UVM registers the channel against a separate VA window for its internal compute resources. Dropping a context closes its UVM fds, unmaps the CPU view, and frees its RM objects. The Rust context owns one idle channel and exposes the observed hardware queue indices. CUDA kernel submission and vendor CUDA C ABI handle compatibility are outside this interface.

Run the native context timing with `cargo run --release --example tu117_context`. On the GTX 1650 Ti with driver 595.112.07, three rotated blocks of 40 warm cycles measured a 9.225 ms median and an 8.580 ms minimum with a retained device and the default 2 MiB allocation. Reopening the device each cycle measured 61.114 ms median in the same experiment. A separate comparison of the one-shot constructor, `Context::create`, measured 62.734 ms median before removing its extra UVM keepalive registration and 60.005 ms after. Both constructors register each context's fresh channel with UVM.

The NVIDIA default context measured 134.526 ms median and allocated 20 channels in the reference trace. The Rust benchmark measures one idle channel. In the retained-device profile, ioctl and close accounted for 99.12% of traced syscall wall time. Eight UVM channel registrations took 1.619–1.775 ms each.

The offline SM75 path is available as `ptx::assemble_sm75` with an explicitly selected `ptxas` executable. It compiles PTX and returns an owned cubin or the assembler diagnostics without opening a GPU context. The installed 12.0 assembler reproduced the expected CUDA ELF format and rejected invalid PTX. Its cubin bytes and timing reflect that assembler release.

### Experimental TU117 allocations

`Context::allocate` requests CPU-visible device or pinned host memory and
registers an external GPU mapping with UVM. The one-byte and 128-pair C1 mapping tests passed on TU117 with 595.112.07.
See [the memory evidence and guarded test command](evidence/cuda/memory.md).
The scratch Driver API build uses these buffers for synchronous memory calls.

### Native synchronous copies

`Context::create_for_copy(0)` schedules a TU117 channel. Its `copy_queue()`
supports bounded byte fills and copies between allocations in that context.
The native path passed the [C2 copy and ring-wrap test](evidence/cuda/push.md)
without loading libcuda. This Rust API is separate from the Driver API exports.

## CUDA export status

`tools/build_cuda.sh` builds a separate Driver API target at
`target/cuda/libcuda.so.1`. Its [75 scoped exports](evidence/cuda/driver-abi.md)
cover metadata, versioned procedure lookup, initialization, shared contexts
with per-thread bindings, serialized streams and events, memory operations and SM75 module
loading for multi-entry cubins and PTX. [Native kernel launch](evidence/cuda/compute.md)
passed 195 vector grids with the same cubin as NVIDIA. [Shared cudart](evidence/cuda/tables.md)
ran vectorAdd, matrixMul, aggregate, shared storage, globals and cuBLAS
SGEMM through the Rust driver. [GPU-only buffers](evidence/cuda/memory.md)
allow allocations larger than the 256 MiB BAR1 aperture.
Keep the loader path local to the process.

```sh
validation/verify_cuda_loader.sh
LD_LIBRARY_PATH="$PWD/target/cuda" target/cuda/metadata
```

The loader test links a small C application against the installed SDK,
checks the library selected by the loader on each run, compares its output,
and runs the complete CPU-only CUDA metadata comparison on the scratch build.
Do not install this file or export the path in your shell profile.

For temporary interoperability only, `tools/build_cuda.sh --vendor-interop`
writes a separate `target/cuda-interop/libcuda.so.1`. It opens the absolute
595.112.07 vendor path to avoid looking up its own SONAME. The loader test
checks that a procedure returned through this bridge belongs to the vendor
library. Work reached through procedure or table lookup is vendor execution.
The [forwarded ggml-cuda tests](evidence/cuda/ggml-linkage.md) passed
23,771 supported CUDA0 cases and matched vendor text generation with
12 layers offloaded. The native build resolves all direct imports, including the eight
virtual-memory calls. In [filtered CUDA0 runs](evidence/cuda/ggml-linkage.md#native-backend-coverage),
it matched NVIDIA on 1,789 supported cases. With graph capture disabled,
it generated byte-identical Stories15M text on two prompts with
[all 7 layers offloaded](evidence/cuda/ggml-linkage.md#native-full-offload-on-tu117).
With [cached launch metadata](evidence/cuda/ggml-linkage.md#reusing-parsed-kernel-metadata),
median decode was 415–422 tokens/s in Rust and 1430–1472 on NVIDIA.
The unfiltered suite stops at an IQ4_NL matrix multiply that exceeds the
[48 KiB shared memory guard](evidence/cuda/compute.md#opt-in-shared-memory-incident).

To repeat the small decode, place [Stories15M Q4_0](https://huggingface.co/ggml-org/models/resolve/main/tinyllamas/stories15M-q4_0.gguf)
at `target/ref/stories15M-q4_0.gguf`. The launcher builds the native driver,
checks the display, then runs a bounded decode with graph capture disabled.
It defaults to `~/Projects/llama.cpp/build/bin`. Override `BIN_DIR` and
`MODEL` with absolute paths if needed.

```sh
tools/run_cuda_llama.sh "Once upon a time"
```


For [Falcon-H1R-7B Q4_K_M](evidence/cuda/ggml-linkage.md#native-falcon-h1r-7b),
place the model at `~/Downloads/Falcon-H1R-7B-Q4_K_M.gguf`. The launcher
runs the local CUDA llama-cli with 34 GPU layers, an 8192-token context,
Flash Attention, Q8_0 K and V caches and 512-token batches. The interactive
session has a 15-minute timeout. To supply a different prompt, pass it as
an argument. The launcher accepts the same path overrides as the small decode.

```sh
tools/run_cuda_falcon.sh "Calculate 567234+676243"
```

See the [paired timings](evidence/cuda/falcon-performance.md) for each split.
Set `FALCON_GPU_LAYERS=30` to reproduce v0.4.0. An idle 4 GiB GTX 1650 Ti
also ran `FALCON_GPU_LAYERS=36 tools/run_cuda_falcon.sh`. That setting
uses a 64-token microbatch and left just 28 MiB of VRAM free. It can
change generated text and may run out of memory with other workloads.

To compare the native and installed NVIDIA drivers, choose a fresh output
directory. The benchmark runs three rounds per driver with greedy sampling,
checks the loaded libraries and compares the full responses. Use
`--layers 30` for the original settings or `--layers 36` for the smaller
microbatch.

```sh
python3 tools/benchmark_falcon.py --layers 34 --outdir target/falcon-34
```

This workload requires the native [device-only 2D copy](evidence/cuda/driver-abi.md#device-only-pitched-transfers)
lookup. The launcher sets `NVIDIA_USERSPACE_RE_DEVICE_2D=1` and
`GGML_CUDA_DISABLE_GRAPHS=1` only for the child. Generic CUDA programs
may also require host and array transfers, which are unsupported.

The [CUDA ledger](evidence/parity/cuda-ledger.md) compares the two Rust builds
with the installed amd64 libcuda 595.112.07. To check it and repeat the
CPU-only metadata comparison, run the following from the repository root.

```sh
tools/build_cuda.sh
tools/build_cuda.sh --vendor-interop
python3 tools/cuda_ledger.py --check
python3 validation/verify_cuda.py --library target/cuda/libcuda.so.1 \
  --original /usr/lib/x86_64-linux-gnu/libcuda.so.595.112.07
```

## Validation and evidence

On hosts with a newer driver, pass `--reference-dir DIR` to the offline
runner to use archived 595.99.02 shared objects under their original filenames.
The validators retain their existing digest checks. Live tests use system paths.

The full differential suite uses the original 595.99.02 libraries. Run it against a fresh release build, writing results to a **new** directory:

```sh
python3 validation/run_all.py --library target/release/libnvidia_userspace_re.so \
  --outdir /tmp/nvrs-validation-new
```

Include the hardware-backed device, lifecycle, and process-name checks with:

```sh
python3 validation/run_all.py --library target/release/libnvidia_userspace_re.so \
  --with-live --outdir /tmp/nvrs-validation-live-new
```

Run the live checks in a process that can access the actual NVIDIA devices. A sandbox that hides `/dev/nvidiactl` produces `Driver Not Loaded` even when the host driver works. The process-name validator compiles owned child fixtures and compares complete output buffers, including interior NULs, subsequent arguments, non-UTF-8 bytes, truncation, empty zombie cmdlines, and missing PIDs.

Or use `--library target/release/libnvidia_userspace_re.so` after rebuilding. Python 3 and the four original amd64 libraries at their recorded paths are required. The NVENC internal-helper test checks the exact original file SHA-256 and mapped instruction bytes before calling a private address. No test invokes an encoder or CUDA compute session.

The current integrated reports in **`validation/performance-backed/`** rerun all existing components: **401 NVML pre-initialization cases, 414 live device cases, 168 lifecycle cases, 144 process-name cases**, **16,822 stateless NVML cases**, **159,484 CUDA comparisons**, **1,981 NVENC version cases plus 35,328 internal-decoder calls**, **1,001 optical-flow cases**, and **2,555 TLS version cases plus flag-state tests**. The new memory validator adds **30 exact guard/ABI/error cases and 15 bracketed live samples**, all passing without failures or inconclusive samples on this run. Temperature adds **62 exact ABI/guard cases, 10 bracketed live samples and 16 synthetic-response scenarios**, all passing. The synthetic tests compare caller buffers and thermal query/retry traces against the original in owned child processes. Performance-state coverage adds **16 exact guard/output cases, 20 live samples and 530 synthetic cases**, including transient failures and virtual-time validation of long busy retries. **37 Rust unit tests** and Clippy pass. Live counters are read sequentially: bracketing and accounting checks are evidence of observed agreement, not proof of simultaneous equality or all workload states. The 13 NVENC instance-creation probes characterize original rejection paths; instance creation is not implemented in Rust.

`validation/final/` is the earlier ten-export build's record. `validation/kernel-backed/` preserves the intermediate lifecycle failure that identified missing NO_ATTACH behavior; the current build corrects it. Each report records its tested library hash, so historical and current results remain distinguishable.

`evidence/` retains REA JSON records with Evidence IDs, GNU disassembly, build IDs, file hashes, recovered tables, observations, and exclusions. `validation/` contains rerunnable validators and result files. Static disassembly corroborates the tested paths; testing finite inputs is not a proof of equivalence for every process state.

The installed userspace survey is in `evidence/inventory/installed-userspace.json`: **14 installed packages, 64 shared libraries (39 amd64 and 25 i386), 1,328,842,280 stored bytes**. These expose 9,993 amd64 and 7,098 i386 function-symbol entries, including aliases. Inventory coverage is much larger than implementation coverage. The i386 libraries were inventoried only.

Regenerate this static inventory into a new file with Python's installed `pyelftools`:

```sh
python3 tools/inventory_userspace.py --out /tmp/nvidia-userspace-new.json
```

## Current boundary and continuation

The earlier `nvmlInit_v2` result of **9 (`Driver Not Loaded`)** came from sandbox device isolation. Outside that sandbox, both original NVML and the Rust backend initialize successfully against the real GPU. Process-name behavior is now recovered and validated with genuine original initialization.

The backend is an independent implementation of the observed API behavior, rather than a translation of NVIDIA's entire Resource Manager stack. Live coverage is one physical GTX 1650 Ti on Linux x86-64. The original suites use driver 595.99.02. On 595.112.07, live comparisons also covered memory, temperature, performance state, clocks and utilization against the installed NVML. Multi-GPU ordering, physically GPU-less hosts, MIG, excluded GPUs, hotplug, fork recovery, and initialization failures beyond the recorded kernel checks remain unverified. The NO_ATTACH flag (`0x2`) exposes an initialized empty inventory on this host; unknown flag bits are accepted on the tested paths. Initialization reference counts preserve that first session until the last shutdown.

Opaque handles belong to this library and must not be passed to NVIDIA's library, or vice versa. The Rust facade rejects unknown handle tokens instead of dereferencing them; the original library can crash on arbitrary non-null invalid handles. That out-of-contract behavior is intentionally not reproduced. Original instrumentation, environment hooks, and full attachment/teardown semantics remain outside coverage. The proc process-name reader uses libc to preserve observed byte behavior; permission-denied and mid-read errors have static evidence but no dynamic fault injection.

Framebuffer and BAR1 memory now use recovered RM controls. The original memory method's 103-entry RM-to-NVML status table, unusual bad-v2-version return13, and exact padding/output writes are retained. An invalid null BAR1 handle can crash the original; the Rust facade deliberately rejects it safely, so that out-of-contract behavior differs. Original zero-memory branches have static evidence and unit tests but no hardware fault injection. RM attachment-error translation, protected/MIG memory, concurrent loss/recovery and the original full control/initialization sequence remain unproved.

`evidence/rm-backend/` retains the original and Rust ioctl captures, public-header provenance, independent direct-kernel probe, and cleanup checks. These demonstrate actual allocation/control/free operations, not full trace equivalence. The ordinary physical-GPU temperature path is implemented with sensor discovery, cached success/errors and the recovered five-attempt retry policy. [Temperature evidence](evidence/temperature/NOTES.md) links static paths, live comparisons and simulated-response comparisons. Alternate capability-dependent thermal backends remain unimplemented. Malformed discovery counts above seven are safely rejected instead of reproducing the original unchecked cache writes. [Performance-state evidence](evidence/performance/NOTES.md) records the query paths and shared RM-control retries. Persistent raw busy responses can block for approximately 24 hours, matching the recovered original wall-time timeout; tests use a virtual clock. [RM syscall evidence](evidence/rm-errno/NOTES.md) covers immediate retries on `EINTR` and `EAGAIN` and error translation for ordinary controls. [Clock evidence](evidence/clock/NOTES.md) covers current frequencies and cached domains shared with utilization. Platform-specific P0 adjustments and alternate telemetry backends remain unverified. Graphics rendering, CUDA kernel submission, and encoder sessions still require their own ABI and workload verification.

REA 6.8.0 was acquired from the official `rea-agents` npm package and used locally through its CLI. GNU objdump supports these x86-64 inputs. The host had Node 22.23.3; REA ran successfully, but its declared minimum is 22.23.4. No Ghidra/Hopper decompilation was performed, and no automatic recovery of original source is claimed.

Primary API references: [NVIDIA CUDA error handling](https://docs.nvidia.com/cuda/cuda-driver-api/cuda_driver_api/group__CUDA__ERROR.html), [NVIDIA NVML system queries](https://docs.nvidia.com/deploy/nvml-api/latest/api/group__nvmlSystemQueries.html), and [REA](https://github.com/morluto/rea). Build-specific behavior comes from the locally recorded binaries and differential tests.

### Dynamic CUDA runtime probes

`python3 validation/verify_cuda_runtime.py --build-only` builds six small
SM75 applications with nvcc and shared cudart. The 65-element vector add
and 9×9 matrix multiply check every output against a CPU calculation. They
exercise partial blocks and use only ordinary CUDA runtime calls.

Once the driver and display checks pass, omit
`--build-only` for a time-bounded comparison with the installed driver.
`--vendor-interop` selects a separate forwarded run. The runner records
library opens and fails if the native case loads the vendor driver. All six
samples matched the vendor on both native and forwarded builds.
