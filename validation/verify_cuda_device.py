#!/usr/bin/env python3
"""TU117 SDK metadata and primary context comparison in isolated children."""
import argparse
import ctypes as ct
import hashlib
import json
import os
from pathlib import Path
import sys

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
    for name in ("cuDeviceGetUuid", "cuDeviceGetUuid_v2"):
        uuid = ct.create_string_buffer(16)
        call(name, uuid, 0)
        result[name] = hashlib.sha256(uuid.raw).hexdigest()
    total = ct.c_size_t()
    call("cuDeviceTotalMem_v2", ct.byref(total), 0)
    result["heap"] = total.value
    attributes = {}
    for key in range(1, 123):
        value = ct.c_int(-1)
        call("cuDeviceGetAttribute", ct.byref(value), key, 0)
        attributes[key] = value.value
    result["attributes"] = attributes
    first, second, active = ct.c_void_p(), ct.c_void_p(), ct.c_void_p()
    current = []

    def record():
        call("cuCtxGetCurrent", ct.byref(active))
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


if __name__ == "__main__":
    main()
