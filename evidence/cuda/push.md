# Turing copy packet encodings (C2)

The evidence IDs below are SHA-256 identifiers for local public kernel sources
in `/usr/src/nvidia-595.112.07/nvidia-uvm`. These definitions were checked against a live run below.

| Evidence ID | Source | Fields |
|---|---|---|
| `ev_f969ba1f00b41ef941579a5afdeab3c91d8241832cee71adb167a3ff1dabb58e` | clc46f.h | GP_ENTRY0/1, DMA_INCR, SET_OBJECT |
| `ev_86753483826c3b76523c3b72ee0c4f5dac658dcde5b9b91e43b0e95a724cf884` | cla06fsubch.h | Compute 1, copy 4 |
| `ev_bcbd67c4b80643d138d51c36394be47d09366882fb6abd9bee746b2f3351c09c` | clc5b5.h | 49-bit virtual offsets, remap, flush, launch and semaphore |
| `ev_ce84d0554367b302fd95455ee967b96604ca22087663695287ec4b386d41b2a0` | uvm_turing_ce.c | memcopy, memset_1 and semaphore_release sequences |

The GP entry carries a 40-bit fetch address and a 21-bit word count. C5B5
offset methods have 17 upper bits. The Rust builder checks both ends of
each range and encodes only single-line virtual copies, byte fills and
one-word system-flushed releases. Unit tests inspect the complete streams.

UVM's dedicated copy channel uses subchannel 0 for its initial SET_OBJECT
as an engine check. Its comments distinguish the graphics copy path requiring
subchannel 4. The builder encodes the fixed binding on 4.

## Live TU117 copy engine, 595.112.07 on 7.0.0-44-generic

The [vendor trace](c2-live/doorbell.trace) combines decoded RM parameters
with a GDB hardware watch on the owned vendor process's first channel PUT
during cuMemsetD8. The ring began at 0x200200000. Following the PUT update,
the process fenced stores, wrote the exact 32-bit token from 0xc36f0108 to
offset 0x90 in the 64 KiB write-only USERMODE mapping, and fenced again.
The group schedule input was 01 00 00. Class 0xc5b5 shared a channel with
0xc5c0. The Rust code requests a token per channel and uses the observed
ordering. A separate pinned buffer carries commands and a completion word.

```sh
python3 validation/verify_cuda_memory.py --copy --outdir "target/c2-$(date +%s)"
```

With Intel driving the display and no NVIDIA processes, a fence alone advanced
GET and PUT from 0 to 1. One byte then passed. The stress child completed
264 unaligned fill and host→device→device→host round trips totalling 4,732,002
bytes with fill canaries intact. 1,057 entries wrapped the ring once and left
GET and PUT at 33. Both implementations returned the input corpus exactly.
The Rust child checked for absence of libcuda. No timeout, crash or GPU hang
occurred. The queue waits after each command and rejects subsequent submission
on a timed-out context. Concurrent or asynchronous use remains untested.

| Evidence ID (SHA-256) | Artifact |
|---|---|
| `ev_ba8a83774062b0f454767ce15e7fa8636e757bdd8212adac221bae58015d897d` | [doorbell trace](c2-live/doorbell.trace) |
| `ev_1f2c20b42eba904d3aebe9335c8969cf9a92eedbed179a5103723dbf67466bd2` | [tiny differential ioctl counts](c2-live/tiny.json) |
| `ev_099acfd19f4b89730bfda89fb9403083285917ad2448d6eae9fc320d5d093cab` | [stress differential ioctl counts](c2-live/stress.json) |
