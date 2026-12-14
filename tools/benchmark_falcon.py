#!/usr/bin/env python3
"""Time complete, deterministic Falcon-H1R turns on two CUDA drivers."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import statistics
import subprocess
import sys
import time

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "validation"))
from verify_cuda_falcon import PROMPT
from verify_cuda_llama import digest
from verify_cuda_memory import ORACLE, checked, preflight


def measure(cli, model, directory, log, layers, microbatch):
    flags = ["-ngl", str(layers), "-c", "8192", "-fa", "on", "-ctk", "q8_0", "-ctv", "q8_0",
             "-b", "512", "-ub", str(microbatch), "-np", "1", "--jinja", "-p", PROMPT,
             "--temp", "0", "--seed", "1234", "--single-turn", "--verbose"]
    env = dict(os.environ, LD_LIBRARY_PATH=str(directory), GGML_NO_BACKTRACE="1",
               GGML_CUDA_DISABLE_GRAPHS="1", NVIDIA_USERSPACE_RE_DEVICE_2D="1")
    for key in ("LD_PRELOAD", "LD_DEBUG", "LD_DEBUG_OUTPUT"):
        env.pop(key, None)
    start = time.monotonic()
    preflight()
    with log.open("wb") as stderr:
        output = checked(["env", "LD_DEBUG=libs", cli, "-m", model, *flags],
                         stdin=subprocess.DEVNULL, stderr=stderr, hard_limit="5m", env=env)
    elapsed = time.monotonic() - start
    text = log.read_text(errors="replace")
    loaded = {Path(p).resolve() for p in re.findall(r"calling init: (.*?/libcuda\.so[^\n]*)", text)}
    if loaded != {(directory / "libcuda.so.1").resolve()}:
        raise RuntimeError(f"Unexpected libraries in {log}: {loaded}")
    patterns = [rf"offloaded {layers}/45 layers to GPU", r"flash_attn\s+= enabled",
                r"8192 cells,.*K \(q8_0\).*V \(q8_0\)", rf"n_ubatch\s+= {microbatch}\b"]
    if not all(re.search(p, text) for p in patterns):
        raise RuntimeError(f"Unexpected model configuration in {log}")
    buffers = re.findall(r"CUDA0 model buffer size =\s+([\d.]+) MiB", text)
    times = re.findall(r"slot print_timing:.*?eval time =.*?/\s+(\d+) tokens .*?,\s+([\d.]+) tokens per second", text)
    if not buffers or float(buffers[-1]) <= 0 or len(times) != 2:
        raise RuntimeError(f"Missing GPU buffer or rates in {log}")
    response = output.partition(b"> " + PROMPT.encode() + b"\n\n")[2].partition(b"\n[ Prompt:")[0]
    answer = response.partition(b"[End thinking]")[2].decode()
    if "1243477" not in re.sub(r"[,{}\s]", "", answer):
        raise RuntimeError(f"Missing or incorrect final answer in {log}")
    return dict(wall_s=round(elapsed, 3), model_mib=float(buffers[-1]),
                prompt_tokens=int(times[0][0]), prompt_tps=float(times[0][1]),
                decode_tokens=int(times[1][0]), decode_tps=float(times[1][1]),
                response_sha256=hashlib.sha256(response).hexdigest())


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--layers", type=int, default=34)
    parser.add_argument("--ubatch", type=int)
    parser.add_argument("--rounds", type=int, default=3)
    parser.add_argument("--outdir", type=Path, required=True)
    parser.add_argument("--bin-dir", type=Path, default=Path.home() / "Projects/llama.cpp/build/bin")
    parser.add_argument("--model", type=Path, default=Path.home() / "Downloads/Falcon-H1R-7B-Q4_K_M.gguf")
    args = parser.parse_args()
    ub = args.ubatch if args.ubatch is not None else (64 if args.layers == 36 else 512)
    if args.rounds < 1 or not 1 <= args.layers <= 45 or not 1 <= ub <= 512:
        parser.error("Check rounds, layer count and microbatch size")
    args.outdir.mkdir()
    subprocess.run(["tools/build_cuda.sh"], cwd=ROOT, check=True)
    native = ROOT / "target/cuda/libcuda.so.1"
    if native.samefile(ORACLE):
        raise RuntimeError("Expected a separate native library")
    drivers = {"nvidia": ORACLE, "rust": native}
    cli = (args.bin_dir / "llama-cli").resolve(strict=True)
    model = args.model.resolve(strict=True)
    runs = {label: [] for label in drivers}
    report = dict(layers=args.layers, ubatch=ub, prompt=PROMPT, cli_sha256=digest(cli),
                  model_sha256=digest(model), drivers={k: digest(v) for k, v in drivers.items()}, runs=runs)
    expected = None
    for i in range(args.rounds):
        for label in (list(drivers) if i % 2 == 0 else list(reversed(drivers))):
            result = measure(cli, model, drivers[label].parent, args.outdir / f"{i}-{label}.log",
                             args.layers, ub)
            identity = tuple(result[k] for k in ("model_mib", "prompt_tokens", "decode_tokens", "response_sha256"))
            if expected is not None and identity != expected:
                raise RuntimeError(f"Output or workload mismatch in round {i}, {label}")
            expected = identity
            runs[label].append(result)
            print(i, label, result, flush=True)
    report["medians"] = {label: {key: statistics.median(r[key] for r in rows)
                                 for key in ("wall_s", "prompt_tps", "decode_tps")}
                         for label, rows in runs.items()}
    (args.outdir / "timing.json").write_text(json.dumps(report, indent=2) + "\n")
    print(report["medians"])


if __name__ == "__main__":
    main()
