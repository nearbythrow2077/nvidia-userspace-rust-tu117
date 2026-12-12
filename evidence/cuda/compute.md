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
