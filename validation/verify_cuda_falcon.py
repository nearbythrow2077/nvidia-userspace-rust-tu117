#!/usr/bin/env python3
"""Compare one complete Falcon-H1R turn with greedy sampling on TU117."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess

from verify_cuda_llama import digest
from verify_cuda_memory import ROOT, ORACLE, checked, preflight

PROMPT = "Calculate 567234+676243"


def run(binary, model, driver, log):
    env = dict(os.environ, LD_LIBRARY_PATH=str(driver.parent), GGML_NO_BACKTRACE="1",
               NVIDIA_USERSPACE_RE_DEVICE_2D="1", GGML_CUDA_DISABLE_GRAPHS="1")
    for key in ("LD_PRELOAD", "LD_DEBUG_OUTPUT"):
        env.pop(key, None)
    preflight()
    with log.open("wb") as stderr:
        stdout = checked(["env", "LD_DEBUG=libs", binary, "-m", model, "-ngl", "30",
                          "-c", "8192", "-fa", "on", "-ctk", "q8_0", "-ctv", "q8_0",
                          "-b", "512", "-ub", "512", "-np", "1", "--jinja", "-p", PROMPT,
                          "--temp", "0", "--seed", "1234", "--single-turn", "--verbose"],
                         hard_limit="5m", env=env, stdin=subprocess.DEVNULL, stderr=stderr)
    text = log.read_text(errors="replace")
    libraries = {Path(v).resolve() for v in re.findall(r"calling init: (.*?/libcuda\.so[^\n]*)", text)}
    if libraries != {driver.resolve()}:
        raise SystemExit(f"Unexpected libcuda selection: {libraries}")
    buffers = re.findall(r"CUDA0 model buffer size =\s+([\d.]+) MiB", text)
    if ("offloaded 30/45 layers to GPU" not in text or not buffers or float(buffers[-1]) <= 0
            or not re.search(r"flash_attn\s+= enabled", text)
            or not re.search(r"8192 cells,.*K \(q8_0\).*V \(q8_0\)", text)):
        raise SystemExit(f"Missing Falcon offload or cache evidence in {log}")
    timings = re.findall(r"eval time =[^\n]*?/\s+(\d+) tokens .*?,\s+([\d.]+) tokens per second", text)
    if len(timings) != 2:
        raise SystemExit(f"Missing prompt or generation timing in {log}")
    response = stdout.partition(b"> " + PROMPT.encode() + b"\n\n")[2].partition(b"\n[ Prompt:")[0]
    final = response.partition(b"[End thinking]")[2]
    if not final or str(567234 + 676243).encode() not in re.sub(rb"[,{} ]", b"", final):
        raise SystemExit(f"Missing or incorrect final answer for {driver}")
    return response, dict(driver_sha256=digest(driver), model_mib=float(buffers[-1]),
                          prompt_tokens=int(timings[0][0]), prompt_tps=float(timings[0][1]),
                          decode_tokens=int(timings[1][0]), decode_tps=float(timings[1][1]))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--bin-dir", type=Path, default=Path.home() / "Projects/llama.cpp/build/bin")
    parser.add_argument("--model", type=Path, default=Path.home() / "Downloads/Falcon-H1R-7B-Q4_K_M.gguf")
    parser.add_argument("--outdir", type=Path, required=True)
    args = parser.parse_args()
    model = args.model.resolve(strict=True)
    binary = (args.bin_dir / "llama-cli").resolve(strict=True)
    args.outdir.mkdir()
    subprocess.run(["tools/build_cuda.sh"], cwd=ROOT, check=True)
    native = ROOT / "target/cuda/libcuda.so.1"
    if native.samefile(ORACLE):
        raise SystemExit("Candidate points to installed driver")
    vendor, baseline = run(binary, model, ORACLE, args.outdir / "vendor.log")
    rust, measured = run(binary, model, native, args.outdir / "rust.log")
    if rust != vendor or any(baseline[k] != measured[k] for k in ("model_mib", "prompt_tokens", "decode_tokens")):
        raise SystemExit("Falcon output, model buffer or token counts differ")
    report = dict(prompt=PROMPT, model=model.name, model_sha256=digest(model),
                  binary_sha256=digest(binary), offloaded=30, total=45, graphs_disabled=True,
                  response_sha256=hashlib.sha256(rust).hexdigest(), vendor=baseline, rust=measured)
    data = json.dumps(report, indent=2) + "\n"
    (args.outdir / "falcon.json").write_text(data)
    print(data)


if __name__ == "__main__":
    main()
