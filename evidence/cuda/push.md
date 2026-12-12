# Turing copy packet encodings (offline C2 work)

The evidence IDs below are SHA-256 identifiers for local public kernel sources
in `/usr/src/nvidia-595.112.07/nvidia-uvm`. No disassembly or GPU run was used.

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
subchannel 4. The builder encodes the fixed binding on 4. A trace of the
actual CUDA channel, engine allocation, work submission token and doorbell
write is still required before wiring these words into the Rust context.
No PUT update or channel submission is implemented. The mapped host poll
uses a deadline and requires a dedicated fresh payload. Neither completion
nor host visibility has been validated.
