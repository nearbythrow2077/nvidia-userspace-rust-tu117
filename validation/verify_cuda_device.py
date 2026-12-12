#!/usr/bin/env python3
"""TU117 SDK metadata and primary context comparison in isolated children."""
import argparse
import ctypes as ct
import hashlib
import json
import os
from pathlib import Path
import sys
import subprocess

from verify_cuda_memory import ROOT, ORACLE, checked, preflight


def probe(path):
    cuda = ct.CDLL(str(path))

    def call(name, *args):
        result = getattr(cuda, name)(*args)
        if result:
            raise SystemExit(f"{name} returned {result}")

    call("cuInit", 0)
    result = {}
    for n in (1, 5, 26, 27, 64, 65, 256):
        buf = ct.create_string_buffer(b"x" * 258)
        call("cuDeviceGetName", buf, n, 0)
        if buf.raw[n:] != b"x" * (258 - n) + b"\0":
            raise SystemExit("Name extended past caller's buffer")
        result[f"name_{n}"] = buf.raw[:n].hex()
    for n in (8,12,13,16,32):
        buf = ct.create_string_buffer(b"x"*33)
        status = cuda.cuDeviceGetPCIBusId(buf, n, 0)
        result[f"pci_{n}"] = [status, buf.raw.hex()]
    for name in ("cuDeviceGetUuid", "cuDeviceGetUuid_v2"):
        uuid = ct.create_string_buffer(16)
        call(name, uuid, 0)
        result[name] = hashlib.sha256(uuid.raw).hexdigest()
    total = ct.c_size_t()
    call("cuDeviceTotalMem_v2", ct.byref(total), 0)
    result["heap"] = total.value
    attributes = {}
    for key in range(1, 130):
        value = ct.c_int(-1)
        call("cuDeviceGetAttribute", ct.byref(value), key, 0)
        attributes[key] = value.value
    result["attributes"] = attributes
    mode = ct.c_int()
    call("cuModuleGetLoadingMode", ct.byref(mode))
    result["loading_mode"] = mode.value
    slots = {}
    for raw, size in [("21318c60971432488ca641ff7324c8f2", 760),
                      ("6bd5fb6c5bf4e74a8987d93912fd9df9", 104),
                      ("a094798c2e742e7493f20800200c0a66", 56),
                      ("42d85a8123f6cb478298f6e78a3aecdc", 24),
                      ("c693336e1121df11a8c368f355d89593", None),
                      ("d4082055bde6704b8d34ba123c66e1f2", 24)]:
        ptr = ct.c_void_p()
        call("cuGetExportTable", ct.byref(ptr), bytes.fromhex(raw))
        table = ct.cast(ptr, ct.POINTER(ct.c_size_t))
        if not table or not table[0] or (size and table[0] != size):
            raise SystemExit(f"Unexpected table for {raw}")
        if raw.startswith("42d85"):
            slots["current"] = ct.CFUNCTYPE(ct.c_int, ct.POINTER(ct.c_void_p))(table[2])
        if size == 760:
            slots["id"] = ct.CFUNCTYPE(ct.c_int, ct.c_void_p, ct.POINTER(ct.c_uint64))(table[4])
        if size == 56:
            for slot in (2, 6):
                array, count = ct.c_void_p(), ct.c_size_t()
                ct.CFUNCTYPE(None, ct.c_void_p, ct.c_void_p)(table[slot])(ct.byref(array), ct.byref(count))
                if not array.value:
                    raise SystemExit("Missing callback storage")
                result[f"count_{slot}"] = count.value
    first, second, active = ct.c_void_p(), ct.c_void_p(), ct.c_void_p()
    current = []

    def record():
        call("cuCtxGetCurrent", ct.byref(active))
        private = ct.c_void_p()
        if slots["current"](ct.byref(private)) or active.value != private.value:
            raise SystemExit("Current context slot mismatch")
        if active.value:
            public_id, table_id = ct.c_uint64(), ct.c_uint64()
            call("cuCtxGetId", active, ct.byref(public_id))
            if slots["id"](active, ct.byref(table_id)) or public_id.value != table_id.value:
                raise SystemExit("Context ID slot mismatch")
            result.setdefault("context_ids", []).append(public_id.value)
        current.append("empty" if not active.value else "primary" if active.value == first.value else "other")

    record()
    call("cuDevicePrimaryCtxRetain", ct.byref(first), 0)
    call("cuDevicePrimaryCtxRetain", ct.byref(second), 0)
    if not first.value or first.value != second.value:
        raise SystemExit("Primary handle changed")
    record()
    call("cuCtxSetCurrent", first)
    record()
    dev = ct.c_int(-1)
    call("cuCtxGetDevice", ct.byref(dev))
    call("cuCtxPushCurrent_v2", second)
    call("cuCtxPopCurrent_v2", ct.byref(active))
    if active.value != first.value or dev.value != 0:
        raise SystemExit("Unexpected context binding")
    record()
    call("cuDevicePrimaryCtxRelease", 0)
    call("cuCtxSynchronize")
    call("cuCtxSetCurrent", None)
    record()
    call("cuDevicePrimaryCtxRelease_v2", 0)
    result["bindings"] = current
    print(json.dumps(result, sort_keys=True))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--probe", type=Path, help=argparse.SUPPRESS)
    args = parser.parse_args()
    if args.probe:
        probe(args.probe)
        return
    candidate = ROOT / "target/cuda/libcuda.so.1"
    if candidate.samefile(ORACLE):
        raise SystemExit("Candidate points to vendor")
    env = {k: v for k, v in os.environ.items() if k not in ("LD_LIBRARY_PATH", "LD_PRELOAD")}
    results = []
    for lib in (ORACLE, candidate):
        preflight()
        results.append(checked([sys.executable, Path(__file__).resolve(), "--probe", lib], env=env))
    if results[0] != results[1]:
        a, b = map(json.loads, results)
        raise SystemExit(f"Device probe differed in {[key for key in a if a[key] != b[key]]}")
    print("Device metadata matched", hashlib.sha256(results[0]).hexdigest())
    for name, library in [("properties", "-lcudart"), ("streams", ORACLE), ("vmm", ORACLE), ("large", ORACLE)]:
        probe_binary = ROOT / "target/cuda" / name
        subprocess.run(["cc", "-Wall", "-Wextra", "-Werror", f"validation/cuda/{name}.c",
                        library, "-o", probe_binary], cwd=ROOT, check=True)
        outputs = []
        for lib in (ORACLE, candidate):
            preflight()
            outputs.append(checked([probe_binary], env=dict(env, LD_LIBRARY_PATH=str(lib.parent))))
        if not outputs[0] or outputs[0] != outputs[1]:
            raise SystemExit(f"{name} bytes differ")
        print(name, "matched", len(outputs[0]), "bytes", hashlib.sha256(outputs[0]).hexdigest())


if __name__ == "__main__":
    main()
