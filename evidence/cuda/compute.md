# C5C0 compute on TU117

The [initialization excerpt](compute-init.trace) has SHA-256 Evidence ID
`ev_c2963257ca5490966fb4affad57d0942ac92da6bfe5f4e7c5c0eb4b8f3a4773f`.
For the same vendor [vector experiment](vector-add.md), reading the first
channel's CPU-mapped GPFIFO after synchronization from entry 0 up to PUT
also exposed the earlier compute initialization. The columns give entry,
method, decoded name and data. Only the relevant subchannel 1 methods from
entries 0, 1, 3 and 81 are shown. The 260 output bytes retained the vendor
reference hash. Process-specific pointers must be replaced at submission.

Field sources downloaded into scratch space from NVIDIA open-gpu-doc

* [clc5c0.h](https://github.com/NVIDIA/open-gpu-doc/blob/master/classes/compute/clc5c0.h)
  SHA-256 `c716205f0786d1bfdec9f37a8a39bf735363dc2f1f17d3a16809aa87e7c51f2e`
* [clc5c0qmd.h](https://github.com/NVIDIA/open-gpu-doc/blob/master/classes/compute/clc5c0qmd.h)
  SHA-256 `542956ce8e7570d8f671cbae8e4dfdb885aaee240e4644818d47cec1cbc7f149`

The vector trace has SPA 0x703, QMD version 2.3, SASS tag 0x73, 16
allocated registers for 12 used, local high size 0x640, 0x320000 local
bytes per TPC and a count of eight. The kernel has no stack frame, shared
storage, textures or executable relocations. The [tinygrad NVIDIA backend](https://github.com/tinygrad/tinygrad/blob/master/tinygrad/runtime/ops_nv.py)
also uses separate generic address windows, a padded program, a bank-zero
parameter prefix and per-TPC local backing. Its newer QMD layout differs.

`cargo test --locked --offline tu117_push::compute` compares all 66 words
of the inline command payload with the [captured launch](vector-launch.trace)
using the recorded addresses and buffer sizes as offline inputs. It clears
only the valid bits and descriptors for banks 1 and 7 absent from the
vector SASS. Online sizes must be derived from the resident code and bank
instead. Header-based checks also cover invalid dimensions and addresses.

## Live native Driver API launch

```sh
tools/build_cuda.sh
python3 validation/verify_cuda_vector.py --native-dir target/cuda --outdir "target/grid-$(date +%s)"
python3 validation/verify_cuda_vector.py --native-dir target/cuda --stress --outdir "target/grids-$(date +%s)"
```

The SDK-linked executable loaded the same SM75 cubin in separate vendor
and Rust processes. The trace checks each successful libcuda open against
the selected file, including runtime opens. The native process loaded no
NVIDIA libcuda. The first 3×32 grid matched all 65 CPU sums and all 260
vendor bytes. A separate 195-launch run varied inputs, counts from 65 down
to 1 and block widths 32, 64 and 128. All untouched tail bytes remained
0xff. All 50,700 bytes matched. No hang, timeout, crash or Xid was observed.
The reports include differential RM/UVM ioctl counts and SHA-256 hashes.

| Evidence ID (SHA-256) | Report |
|---|---|
| `ev_23237102b26c10a399996d43d57a92bd5c0fbe3b81ac3e40a3a72f8e0d314e05` | [single](c3-live/single.json) |
| `ev_2c9728bcdd64637bf2da0621d375a3d85342ff6f14feb915d29dd925a8f07f85` | [stress](c3-live/stress.json) |

The Rust driver retains code and bank zero per module. The session holds
span overflow and local memory backing, plus a mapped QMD destination.
Launch uses the inline C5C0 command and waits for both the descriptor's
one-word release and the trailing report semaphore. Both waits are bounded
and a timeout poisons the channel.

## Shared memory

Repeating the vector trace with a 32-thread block and an extern shared
array gave these QMD v2.3 fields. The low 18 bits of word 17 give the
combined shared size in bytes, rounded up to 256. Words 17 and 20 select
the SM shared-memory configuration. The driver uses the observed
32-thread threshold for all blocks. This is a conservative choice of
carveout, with no claim of tuning for other block sizes.

| Requested bytes | Word 17 | Word 20 bits 17–21 |
|---:|---|---:|
| 128 | 22240100 | 9 |
| 257 | 22240200 | 9 |
| 1536 static | 22240600 | 9 |
| 2048 | 22240800 | 9 |
| 2049 | 22440900 | 17 |
| 49152 | 2244c000 | 17 |

The [shared runtime fixture](../../validation/cuda/shared.cu) combines
1536 static bytes with 128, 513 and 47616 dynamic bytes. Both drivers
returned 1536 and 47616 for function attributes 1 and 8. Threads read
other lanes' data after a barrier. All 96 results matched, SHA-256
Evidence ID `ev_dfbb688f97654f5feaa0c4d7296953f8e71d8dbeee683c03900f59ad087172ab`.
Run `python3 validation/verify_cuda_runtime.py` to repeat. No hang or Xid.

## Opt-in shared memory incident

2026-12-12 14:57:47 IST. The expanded shared runtime test (SHA-256
Evidence ID `ev_7df5fc62cf7a3a7ea03e56c8d8b473b94707629393f032021bc2e8f81b76fb13`)
exercised up to 65536 combined bytes. NVIDIA completed. The Rust driver
`ev_d1f33cad93c35e3c968b55f0ef492c6c91e1943e6b8c3733eab10be2c4f25341`
returned CUDA error 702 at cudaGetLastError. The kernel reported Xid 13,
SKEDCHECK18_L1_CONFIG_TOO_SMALL, on C5C0 for the shared process. Its
context was abandoned. Within 11 seconds nvidia-smi showed 1 MiB used,
no processes and an inactive display. No reset or module change was made.

Both the launch API and QMD encoder now reject totals above 49152 bytes
before submission, even when a function opts into a higher ceiling.
The 65536-byte workload was excluded from the rerun. A new context
immediately passed the 65-element vector test. The expanded fixture
then passed at totals of 1664, 2049 and 49152 bytes, followed by a
second kernel using double constants. The 128 results matched NVIDIA,
SHA-256 Evidence ID
`ev_9f35776ed028896f39b5d2e5f64073866194d6a4bcb32b9e8ed08ae4b703b530`.
The reason for the scheduler exception beyond the tested range remains
open. Do not remove the submission guard based on device attributes alone.

## Constant bank 2 and launch bounds

The SM75 scale kernel uses DMUL and DFMA with c[2] at offsets 0 and 8.
A vendor vector trace with those constants and __launch_bounds__(64)
gave QMD word 20 low byte 0x87 and words 36–37 0x9ea3e500 and
0x0008745c. The 16-byte read-only bank is valid and has no invalidate
bit. Rust copies it before the aligned program and rejects any relocations
targeting it. The .nv.info record with format 4 and attribute 5 carried
(64, 1, 1), matching cuFuncGetAttribute(0). The driver checks the total
thread count across the three block dimensions before launch.

## Initialized global lookups

The IQ3_XXS variant in the ggml SM75 image references iq3xxs_grid, a
1024-byte local object at offset 0x3c20 in .nv.global.init. cuobjdump
identified paired R_CUDA_ABS32_LO_32 and R_CUDA_ABS32_HI_32 relocations
(0x38 and 0x39) at text offsets 0x4f0 and 0x510. Both are zero-immediate
UMOV instructions. A separate four-float test cubin (SHA-256 Evidence ID
`ev_6b4ed1af45d97757a3a81fd3c9fab1cf6514787a8e0a4df861583df74e7b70f1`)
had the pair at 0xa0 and 0xc0. Copying driver code through cuMemcpyDtoH
returned error 1. Instead, changing instruction bytes 4–7 in an offline
copy to 0x56789abc and 0x1234 gave those exact UMOV immediates in
cuobjdump. The unmodified cubin returned 65 identical sums on both
drivers. The driver checks target, symbol range, opcode, alignment and
pair counts before patching. Other relocation types remain unsupported.

[globals.cu](../../validation/cuda/globals.cu) verifies a shared initialized
table across two functions and three successive reads. All 96 values
matched, SHA-256 Evidence ID
`ev_16b04ddd26bf6ed18bac0ad2b92ed96c4348cb5f4f4e568044b27806df63c0d5`.
The IQ3_XXS ADD test with `--pattern '^type=iq3_xxs,n=256'` also matched
via verify_cuda_ggml.py, SHA-256 Evidence ID
`ev_3612fd259f52e47809e6124abbc01717da87c775b6f91a28e763a3e30c142bfe`.
The larger IQ4_NL ADD test requested 57856 dynamic bytes. The 48 KiB
guard refused it before submission, and ggml aborted on the host.

## Exact dynamic shared-memory size

Two vendor-only vector probes each ran six launches with no static shared
memory. The first used three 32-thread blocks with a 65,536-byte opt-in.
The second used a single 32×8 block with a 57,856-byte opt-in, matching
the IQ4_NL grid, block and request limit. Both used a vector kernel. The
[channel excerpt](shared-series.tsv) has SHA-256 Evidence ID
`ev_fbc05e9411c97b3c499618d96b0325e29d0d4af344115631c042e01310889fa4`.
Each synchronized launch advanced GPFIFO PUT by one. The first inline
upload (header 6058206d) carried the exact request at byte offset 0x2c.
QMD word 17 contained 0x22450000 for **both** 57,856 and 65,536 bytes.
On the 32×8 block, 49,152 bytes gave 0x2244c000 and even 49,153
gave 0x22450000. Both sequences restored their first configuration on
returning to 1,664 bytes.
This trace does not establish what setup is required to prevent the
scheduler fault. The Rust launch path retains the 48 KiB limit.

The [runtime probe](../../validation/cuda/shared.cu) uses inline PTX
to read `%dynamic_smem_size` and `%total_smem_size`. On this binary,
`cuobjdump -sass` shows c[0x0][0x2c] and SR_SMEMSZ respectively.
Before the fix, Rust returned zero for all three dynamic sizes. With
1,536 static bytes the observed pairs on both drivers are now
(128, 1792), (513, 2304) and (47616, 49152). Only the second component
includes static storage and alignment. The same module and argument
buffer are reused for all three launches. The updated 131-line output
from `python3 validation/verify_cuda_runtime.py` has SHA-256 Evidence ID
`ev_0142fa91c83c1e5a6a9f7225886426433e1464b67acc2a7f80f26079ae1bf213`.
