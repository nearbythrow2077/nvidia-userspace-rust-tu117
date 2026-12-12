# TU117 memory mapping (C1, live mapping test passed)

Evidence ID `ev_855392836d1ef437a6c1ef98689e1708fe1240471fc8f70ed0e537f7656068ad`
is the SHA-256 of [the trace excerpt](memory.trace), extracted from existing
595.112.07 vendor context runs. It contains ioctl records 107–117 and
strace lines 430–445. No disassembly was used for this increment.

| Observed | Framebuffer | System memory |
|---|---|---|
| RM class | 0x40 | 0x3e |
| NVOS33 handle | subdevice | device |
| Mapping fd | /dev/nvidia0 | /dev/nvidiactl |
| Mapping size in excerpt | 2 MiB | 56 MiB |
| CPU address update (0x5e) | yes | absent before UVM mapping |
| UVM operations | 0x49 then 0x21 | 0x49 then 0x21 |

The trace covers internal context buffers. It does not reveal the class 0x3e
allocation attributes or establish parity with cuMemHostAlloc. The host request
selects PCI, noncontiguous and cached using NV_MEMORY_ALLOCATION_PARAMS in
the locally archived public 595.99.02 nvos.h (SHA-256
`5786e4c046f08dd627f13760474599624d578325938fe269cb4321c2e3502c02`).
The host flags are a local choice. They differ from internal vendor buffers.
The framebuffer request reuses the existing ring recipe.

The installed 595.112.07 nvidia-uvm/uvm_ioctl.h (SHA-256
`9cc909360f2d19135852390fb66a12fe4d22ca39c19e2609b2ff5e925df4bdf4`)
defines CREATE_EXTERNAL_RANGE, MAP_EXTERNAL_ALLOCATION and FREE.
uvm_va_range.c routes FREE to the external range by exact base address.
The Rust allocator uses 64 KiB granularity and a private 4 GiB window above
the ring and channel resources. These are local policy choices. CPU addresses
come from mmap and may differ from GPU addresses. Device buffers consume BAR1.

## Reproduction

Run from the checkout on the target host with Intel driving the display.

```sh
python3 validation/verify_cuda_memory.py --outdir "target/c1-$(date +%s)"
```

The runner checks display state before each child and uses GNU timeout with
a kill deadline. The vendor child uses CUDA copies. The Rust child reads and
writes CPU mappings, checks the UVM map status, verifies fd counts and rejects
a loaded libcuda. The test compares both outputs with identical input bytes
and records ioctl counts and traces. It starts at one byte and then exercises
128 allocation pairs around page boundaries. GPU access to the Rust buffers
requires a separate C2 copy test.

On 2026-12-12 both probes built. Preflight stopped at nvidia-smi exit 9 on
7.0.0-44-generic before either child ran. No GPU hang or crash was observed.

After installing the matching signed open modules, the same kernel and
595.112.07 passed the one-byte probe and all 128 stress cases on 2026-12-12.
The stress run compared 5,439,984 bytes. Rust issued 257 create/map pairs
(including the context ring) and 256 explicit UVM frees. The vendor issued
281 maps and 283 frees across 20 channels. No fd growth, libcuda mapping
in the Rust process, hang or crash was observed.

| Evidence ID (SHA-256) | Differential ioctl counts |
|---|---|
| `ev_5bd22108abed63e73c3984ea9c142630c95e6ef6aec8dd8d346e81efb219e5b9` | [one byte](c1-live/tiny.json) |
| `ev_7d29cf339ac1ab73e597a0ca2f79a8e9c2e9245b27ce9d67d85debe2d0d26078` | [stress](c1-live/stress.json) |
