#!/usr/bin/env python3
"""Compare CPU mappings or native engine copies against CUDA, starting at one byte."""
import argparse
from collections import Counter
import json
import os
from pathlib import Path
import random
import re
import subprocess

ROOT = Path(__file__).resolve().parents[1]
ORACLE = Path("/usr/lib/x86_64-linux-gnu/libcuda.so.595.112.07")


def checked(command, *, hard_limit="30s", **kwargs):
    result = subprocess.run(["timeout", "-k", "2s", hard_limit, *command],
                            cwd=ROOT, stdout=subprocess.PIPE, **kwargs)
    if result.returncode:
        if result.returncode in (124, 137, -9):
            raise SystemExit(f"{command[0]} timed out. Check GPU health and log the timeout before retrying.")
        message = result.stdout[:512].decode(errors="replace") if command[0] == "nvidia-smi" else ""
        raise SystemExit(f"{command[0]} exited {result.returncode}. {message}")
    return result.stdout


def preflight():
    rows = checked(["nvidia-smi", "--query-gpu=name,driver_version,display_active",
                    "--format=csv,noheader"]).decode().strip().splitlines()
    if rows != ["NVIDIA GeForce GTX 1650 Ti, 595.112.07, Disabled"]:
        raise SystemExit(f"Expected one inactive TU117 display on 595.112.07, got {rows}")
    processes = checked(["nvidia-smi"]).decode().split("Processes:")[-1]
    if "No running processes found" not in processes:
        # Allow only compute-only rows. Reject graphics, mixed contexts and
        # unfamiliar process table formats rather than missing a compositor.
        rows = [row for row in processes.splitlines() if re.match(r"^\|\s*\d", row)]
        if not rows or any(not re.match(r"^\|\s*0\s+N/A\s+N/A\s+\d+\s+C\s+", row) for row in rows):
            raise SystemExit(f"Graphics process or unrecognized GPU process list\n{processes}")
    drm = Path("/sys/class/drm")
    active = set()
    for connector in drm.glob("card*-*/enabled"):
        if connector.read_text().strip() == "enabled":
            card = connector.parent.name.split("-")[0]
            active.add((drm / card / "device/vendor").read_text().strip())
    if active != {"0x8086"}:
        raise SystemExit(f"Could not verify Intel-only display, active vendors {active}")


def counts(path):
    return Counter(f"{node} {op}" for node, op in re.findall(
        r"ioctl\(\d+</dev/(nvidia[\w-]*)[^,]*, (0x[0-9a-f]+)", path.read_text()))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--outdir", required=True, type=Path)
    parser.add_argument("--copy", action="store_true", help="Exercise C2 GPU copies and GPFIFO wraparound")
    parser.add_argument("--driver-abi", action="store_true", help="Run one SDK executable against both libraries")
    args = parser.parse_args()
    if args.driver_abi:
        args.copy = True
    example = "tu117_copy" if args.copy else "tu117_memory"
    out = args.outdir.resolve()
    out.mkdir()
    vendor = out / "vendor"
    defines = ["-DTEST_COPY"] if args.copy else []
    subprocess.run(["cc", *defines, "-Wall", "-Wextra", "-Werror", "validation/cuda_memory_oracle.c",
                    ORACLE, "-o", vendor], cwd=ROOT, check=True)
    if args.driver_abi:
        example = "libcuda.so.1"
        subprocess.run(["tools/build_cuda.sh"], cwd=ROOT, check=True)
        native = vendor
    else:
        subprocess.run(["cargo", "build", "--release", "--locked", "--offline",
                        "--example", example], cwd=ROOT, check=True)
        native = ROOT / "target/release/examples" / example
    env = {k: v for k, v in os.environ.items() if k not in ("LD_LIBRARY_PATH", "LD_PRELOAD")}
    loaded = re.search(r"libcuda\.so\.1 => (\S+)", checked(["ldd", vendor], env=env).decode())
    if not loaded or Path(loaded[1]).resolve() != ORACLE:
        raise SystemExit("Unexpected vendor libcuda")
    native_env = env.copy()
    if args.driver_abi:
        native_env["LD_LIBRARY_PATH"] = str(ROOT / "target/cuda")
        loaded = re.search(r"libcuda\.so\.1 => (\S+)", checked(["ldd", native], env=native_env).decode())
        driver = ROOT / "target/cuda/libcuda.so.1"
        if not loaded or not driver.samefile(loaded[1]) or driver.samefile(ORACLE):
            raise SystemExit("Unexpected native libcuda")
    rng = random.Random(117)
    stress = ([1, 3, 31, 4095, 4096, 4097, 65535, 65536] * 33 if args.copy else
              [31, 4095, 4096, 4097, 65535, 65536, 65537, 131072] * 16)
    for label, sizes in [("tiny", [1]), ("stress", stress)]:
        data = rng.randbytes(sum(sizes))
        traces = {}
        for name, program in [("vendor", vendor), ("rust", native)]:
            preflight()
            trace = out / f"{label}-{name}.trace"
            output = checked(["strace", "-f", "-yy", "-X", "raw", "-e", "trace=ioctl",
                              "-o", trace, program, *map(str, sizes)], env=env if name == "vendor" else native_env, input=data)
            if output != data:
                raise SystemExit(f"{label} {name} round trip differed")
            traces[name] = counts(trace)
            if not traces[name]:
                raise SystemExit(f"No NVIDIA ioctls decoded in {trace}")
        diff = {op: [traces[name][op] for name in ("vendor", "rust")]
                for op in sorted(traces["vendor"].keys() | traces["rust"].keys())}
        report = dict(example=example, cases=len(sizes), bytes=len(data), columns=["vendor", "rust"], ioctl_counts=diff)
        (out / f"{label}.json").write_text(json.dumps(report, indent=2) + "\n")
        print(f"{label} passed ({len(sizes)} cases)")


if __name__ == "__main__":
    main()
