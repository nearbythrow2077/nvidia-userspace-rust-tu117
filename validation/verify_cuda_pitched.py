#!/usr/bin/env python3
"""Verify the device-only 2D option and every resolved CUDA 12 runtime request."""
import ctypes as ct
import hashlib
import os
from pathlib import Path
import subprocess

from verify_cuda_memory import ORACLE, ROOT, checked, preflight


def resolve(lib, symbol, version, flags):
    address = ct.c_void_p()
    result = ct.c_int(-1)
    rc = lib.cuGetProcAddress_v2(symbol.encode(), ct.byref(address), int(version),
                                ct.c_uint64(int(flags)), ct.byref(result))
    if rc or result.value not in (0, 1, 2) or bool(address.value) != (result.value == 0):
        raise RuntimeError(f"{lib._name}: invalid lookup for {symbol} {version} {flags}")
    return address.value


def verify_lookup(native):
    # Match addresses to ELF exports so additions need no hand-maintained allowlist.
    rust = ct.CDLL(str(native))
    vendor = ct.CDLL(str(ORACLE))
    symbols = checked(["nm", "-D", "--defined-only", "-P", native]).decode().splitlines()
    names = {ct.cast(getattr(rust, name), ct.c_void_p).value: name
             for name, kind, *_ in map(str.split, symbols) if kind == "T"}
    count = matched = 0
    pitched = False
    for line in (ROOT / "evidence/cuda/cudart.trace").read_text().splitlines():
        if line.startswith("PROC2 "):
            _, symbol, version, flags = line.split()
            count += 1
            address = resolve(rust, symbol, version, flags)
            if address:
                entry = names[address]
                expected = ct.cast(getattr(vendor, entry), ct.c_void_p).value
                if resolve(vendor, symbol, version, flags) != expected:
                    raise RuntimeError(f"Wrong ABI for {line}: {entry}")
                matched += 1
                if (symbol, version, flags, entry) == ("cuMemcpy2DAsync", "3020", "0", "cuMemcpy2DAsync_v2"):
                    pitched = True
    if count != 383 or not pitched:
        raise RuntimeError("Incomplete trace or missing 2D lookup")
    print(f"{count} requests, {matched} resolved to verified public ABIs, including cuMemcpy2DAsync_v2")


def main():
    native = ROOT / "target/cuda/libcuda.so.1"
    if native.samefile(ORACLE):
        raise RuntimeError("Candidate points to vendor library")
    os.environ["NVIDIA_USERSPACE_RE_DEVICE_2D"] = "1"
    verify_lookup(native)
    env = dict(os.environ)
    env.pop("LD_PRELOAD", None)
    for name in ("thread_context", "pitched"):
        binary = native.parent / name
        subprocess.run(["cc", "-Wall", "-Wextra", "-Werror", "-pthread", f"validation/cuda/{name}.c",
                        ORACLE, "-o", binary], cwd=ROOT, check=True)
        results = []
        for driver in (ORACLE, native):
            preflight()
            results.append(checked([binary], env=dict(env, LD_LIBRARY_PATH=str(driver.parent))))
        if not results[0] or results[0] != results[1]:
            raise RuntimeError(f"{name}: different bytes")
        print(name, len(results[0]), hashlib.sha256(results[0]).hexdigest())


if __name__ == "__main__":
    main()
