#!/usr/bin/env python3
"""Compare a local llama-simple CUDA decode with the installed driver."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import statistics
import subprocess

from verify_cuda_memory import ROOT, ORACLE, checked, preflight


def digest(path):
    with path.open("rb") as data:
        return hashlib.file_digest(data, "sha256").hexdigest()


def run(program, model, layers, label, driver, log, prompt):
    preflight()
    env = {k: v for k, v in os.environ.items() if k not in ("LD_PRELOAD", "LD_DEBUG_OUTPUT")}
    env["LD_LIBRARY_PATH"] = str(driver.parent)
    with log.open("wb") as stream:
        output = checked(["env", "LD_DEBUG=libs", program, "-m", model, "-ngl", str(layers),
                          "-n", "16", prompt], env=env, stderr=stream)
    text = log.read_text(errors="replace")
    loaded = {Path(p).resolve() for p in re.findall(r"calling init: (.*?/libcuda\.so[^\n]*)", text)}
    expected = {driver.resolve()}
    if label == "cuda-interop":
        expected.add(ORACLE.resolve())
    if loaded != expected:
        raise SystemExit(f"{label}: expected {expected}, got {loaded}")
    offload = re.search(r"offloaded (\d+)/(\d+) layers to GPU", text)
    buffer = re.search(r"CUDA0 model buffer size =\s+([\d.]+) MiB", text)
    speed = re.search(r"eval time =[^\n]*?/\s+(\d+) runs\s+\([^\n]*?,\s+([\d.]+) tokens per second", text)
    if not offload or not buffer or not speed or not output.strip() or int(offload[1]) == 0:
        raise SystemExit(f"{label}: missing CUDA offload, decode timing or output in {log}")
    return output, dict(offloaded=int(offload[1]), total=int(offload[2]), buffer_mib=float(buffer[1]),
                        decode_runs=int(speed[1])), float(speed[2])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--bin-dir", type=Path, required=True)
    parser.add_argument("--model", type=Path, required=True)
    parser.add_argument("--layers", type=int, required=True)
    parser.add_argument("--outdir", type=Path, required=True)
    parser.add_argument("--vendor-interop", action="store_true")
    parser.add_argument("--prompt", default="The capital of France is")
    parser.add_argument("--require-full-offload", action="store_true")
    args = parser.parse_args()
    if args.layers < 1:
        parser.error("Specify at least one GPU layer")
    build = "cuda-interop" if args.vendor_interop else "cuda"
    flags = ["--vendor-interop"] if args.vendor_interop else []
    subprocess.run(["tools/build_cuda.sh", *flags], cwd=ROOT, check=True)
    out = args.outdir.resolve()
    out.mkdir()
    model = args.model.resolve(strict=True)
    binary = (args.bin_dir / "llama-simple").resolve(strict=True)
    drivers = {"vendor": ORACLE, build: ROOT / "target" / build / "libcuda.so.1"}
    if drivers[build].samefile(ORACLE):
        raise SystemExit("Candidate points to installed driver")
    rates = {label: [] for label in drivers}
    report = dict(prompt=args.prompt, graphs_disabled="GGML_CUDA_DISABLE_GRAPHS" in os.environ,
                  model=model.name, model_sha256=digest(model), llama_simple_sha256=digest(binary),
                  requested_layers=args.layers, driver_sha256={k: digest(v) for k, v in drivers.items()})
    reference = None
    for i in range(4):
        for label in (list(drivers) if i % 2 == 0 else list(reversed(drivers))):
            output, config, speed = run(binary, model, args.layers, label, drivers[label],
                                        out / f"{i}-{label}.log", args.prompt)
            if args.require_full_offload and config["offloaded"] != config["total"]:
                raise SystemExit(f"{label}: incomplete GPU offload {config}")
            if reference is None:
                reference = output, config
                (out / "reference.txt").write_bytes(output)
                report.update(config, output_sha256=hashlib.sha256(output).hexdigest())
            if (output, config) != reference:
                raise SystemExit(f"{label}: output, offload or decode length changed")
            rates[label].append(speed)
            print(f"{i} {label}: {speed} tokens/s", flush=True)
    report["decode_tokens_per_second"] = rates
    report["medians"] = {k: statistics.median(v) for k, v in rates.items()}
    text = json.dumps(report, indent=2) + "\n"
    (out / "llama.json").write_text(text)
    print(text)


if __name__ == "__main__":
    main()
