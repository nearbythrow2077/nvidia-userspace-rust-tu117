#!/usr/bin/env python3
"""Run independent userspace differential validators against one compiled Rust .so."""
from pathlib import Path
import argparse, hashlib, json, subprocess, sys

ROOT=Path(__file__).resolve().parents[1]

def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--library',type=Path,default=ROOT/'bin/libnvidia_userspace_re.so')
    parser.add_argument('--outdir',type=Path,required=True,help='New directory for this run')
    parser.add_argument('--with-live',action='store_true',help='Also validate NVML against actual NVIDIA device access and owned child fixtures')
    parser.add_argument('--reference-dir',type=Path,help='Directory of pinned 595.99.02 libraries for the offline suite')
    args=parser.parse_args()
    if args.reference_dir and args.with_live:
        parser.error('--reference-dir only supports the offline suite')
    references = {'cuda':'cuda', 'nvml':'nvidia-ml', 'nvml_devices':'nvidia-ml',
                  'nvenc':'nvidia-encode', 'opticalflow':'nvidia-opticalflow', 'tls':'nvidia-tls'}
    library=args.library.resolve(strict=True)
    args.outdir.mkdir()  # Refuse to overwrite any prior validation run.
    outdir=args.outdir.resolve()
    commands=[
        ('nvml',['--rust-library',str(library),'--output',str(outdir/'nvml.json')]),
        ('cuda',['--library',str(library),'--out',str(outdir/'cuda.json')]),
        ('nvenc',['--library',str(library),'--out',str(outdir/'nvenc.json')]),
        ('opticalflow',['--library',str(library),'--output',str(outdir/'opticalflow.json')]),
    ]
    tls=ROOT/'validation/verify_tls.py'
    if tls.exists():
        commands.append(('tls',['--library',str(library),'--out',str(outdir/'tls.json')]))
    commands.append(('nvml_devices', ['--library', str(library), '--phase', 'preinit', '--out', str(outdir/'nvml-preinit.json')]))
    if args.with_live:
        for phase in ['live', 'lifecycle']:
            commands.append(('nvml_devices', ['--library', str(library), '--phase', phase, '--out', str(outdir/f'nvml-{phase}.json')]))
        commands.append(('process_name_live', ['--library', str(library), '--out', str(outdir/'process-name.json')]))
        if (ROOT / 'validation/verify_nvml_memory.py').exists():
            commands.append(('nvml_memory', ['--library', str(library), '--out', str(outdir/'nvml-memory.json')]))
        if (ROOT / 'validation/verify_nvml_temperature.py').exists():
            commands.append(('nvml_temperature', ['--library', str(library), '--out', str(outdir/'nvml-temperature.json')]))
        if (ROOT / 'validation/verify_thermal_policy.py').exists():
            commands.append(('thermal_policy', ['--library', str(library), '--out', str(outdir/'thermal-policy.json')]))
        if (ROOT / 'validation/verify_nvml_performance.py').exists():
            commands.append(('nvml_performance', ['--library', str(library), '--out', str(outdir/'nvml-performance.json')]))
        if (ROOT / 'validation/verify_rm_errno.py').exists():
            commands.append(('rm_errno', ['--library', str(library), '--out', str(outdir/'rm-errno.json')]))
        for component in ['nvml_clock', 'nvml_utilization']:
            commands.append((component, ['--library', str(library), '--out', str(outdir/f'{component}.json')]))
    results=[]
    for component,arguments in commands:
        command=[sys.executable,str(ROOT/f'validation/verify_{component}.py'),*arguments]
        if args.reference_dir:
            reference = args.reference_dir / f'lib{references[component]}.so.595.99.02'
            command.extend(['--original', str(reference.resolve(strict=True))])
        result=subprocess.run(command,cwd=ROOT,capture_output=True,text=True)
        report = Path(arguments[-1]).name
        label = Path(report).stem
        (outdir/f'{label}.stdout.txt').write_text(result.stdout)
        (outdir/f'{label}.stderr.txt').write_text(result.stderr)
        results.append(dict(component=component,exit_code=result.returncode,report=report))
        print(f'{label}: '+('passed' if result.returncode==0 else 'FAILED'))
    summary=dict(status='passed' if all(x['exit_code']==0 for x in results) else 'failed',
                 library=str(library),library_sha256=hashlib.sha256(library.read_bytes()).hexdigest(),components=results,
                 scope='Only the reconstructed, explicitly scoped userspace paths; this does not validate a complete driver')
    (outdir/'summary.json').write_text(json.dumps(summary,indent=2)+'\n')
    if summary['status']!='passed':
        raise SystemExit(1)

if __name__=='__main__':main()
