#!/usr/bin/env python3
"""Capture the vendor SM75 vector reference and optionally compare a native Driver API build."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess

from verify_cuda_memory import ROOT, ORACLE, checked, preflight


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--outdir", required=True, type=Path)
    parser.add_argument("--native-dir", type=Path, help="Directory containing a native libcuda.so.1")
    parser.add_argument("--module-only", action="store_true",
                        help="Compare file loading and attributes for PTX and cubin without launching")
    args = parser.parse_args()
    out = args.outdir.resolve()
    out.mkdir()
    cubin = out / "vector_add.cubin"
    probe = out / ("module_driver" if args.module_only else "vector_driver")
    subprocess.run(["ptxas", "-arch=sm_75", "-O3", "validation/cuda/vector_add.ptx",
                    "-o", cubin], cwd=ROOT, check=True)
    subprocess.run(["cc", "-Wall", "-Wextra", "-Werror", f"validation/cuda/{probe.name}.c",
                    ORACLE, "-o", probe], cwd=ROOT, check=True)
    builds = {"vendor": ORACLE}
    if args.native_dir:
        builds["native"] = args.native_dir.resolve() / "libcuda.so.1"
        if builds["native"].samefile(ORACLE):
            raise SystemExit("Native library resolves to the oracle")
    report = {"cubin_sha256": hashlib.sha256(cubin.read_bytes()).hexdigest(), "runs": {}}
    for label, driver in builds.items():
        env = {k: v for k, v in os.environ.items() if k != "LD_PRELOAD"}
        env["LD_LIBRARY_PATH"] = str(driver.parent)
        loaded = re.search(r"libcuda\.so\.1 => (\S+)", checked(["ldd", probe], env=env).decode())
        if not loaded or not driver.samefile(loaded[1]):
            raise SystemExit(f"Unexpected library selected for {label}")
        preflight()
        if args.module_only:
            result = checked([probe, cubin, "validation/cuda/vector_add.ptx", out / "absent"], env=env)
            report["metadata"] = result.decode().splitlines()
        else:
            result = checked([probe, cubin], env=env)
        if not result or (not args.module_only and len(result) != 65 * 4):
            raise SystemExit(f"Unexpected result size from {label}")
        (out / f"{label}.bin").write_bytes(result)
        report["runs"][label] = dict(driver_sha256=hashlib.sha256(driver.read_bytes()).hexdigest(),
                                     result_sha256=hashlib.sha256(result).hexdigest())
        if result != (out / "vendor.bin").read_bytes():
            raise SystemExit("Native result differs")
    text = json.dumps(report, indent=2) + "\n"
    (out / ("module.json" if args.module_only else "vector.json")).write_text(text)
    print(text)


if __name__ == "__main__":
    main()
