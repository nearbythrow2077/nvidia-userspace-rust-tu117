#!/usr/bin/env python3
"""Clock discovery/cache, ordinary RM frequency scaling, errors, ABI and live samples."""
import argparse
import ctypes as C
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
ROOT = Path(__file__).resolve().parents[1]
ORIGINAL = Path('/usr/lib/x86_64-linux-gnu/libnvidia-ml.so.595.99.02')
EXPECTED = '770e9de75c14b07cce9718b214700b10e6d6866f7383101d6fe530352543b1de'

def bind(path):
    lib = C.CDLL(str(path))
    for name in ['nvmlInit_v2', 'nvmlShutdown']:
        f = getattr(lib, name); f.argtypes = []; f.restype = C.c_int
    lib.nvmlDeviceGetHandleByIndex_v2.argtypes = [C.c_uint, C.POINTER(C.c_void_p)]
    lib.nvmlDeviceGetHandleByIndex_v2.restype = C.c_int
    lib.nvmlDeviceGetClockInfo.argtypes = [C.c_void_p, C.c_uint, C.c_void_p]
    lib.nvmlDeviceGetClockInfo.restype = C.c_int
    return lib

def handle(lib):
    h = C.c_void_p()
    assert lib.nvmlDeviceGetHandleByIndex_v2(0, C.byref(h)) == 0
    return h

def observe(lib, h, kind, null=False):
    data = (C.c_ubyte * 37)(*([0xa5] * 37)); before = bytes(data)
    status = lib.nvmlDeviceGetClockInfo(h, kind, None if null else C.byref(data, 17))
    after = bytes(data)
    assert before[:17] == after[:17] and before[21:] == after[21:], 'out-of-bounds write'
    if status: assert before == after, 'error changed output'
    return {'status': status, 'output_hex': after.hex(),
            'mhz': int.from_bytes(after[17:21], 'little') if status == 0 else None}

def fixture_child(path):
    shim = C.CDLL(None)
    shim.nvrs_clock_arm.argtypes = [C.c_uint] * 7; shim.nvrs_clock_arm.restype = None
    for name in ['nvrs_clock_calls', 'nvrs_clock_input']:
        getattr(shim, name).argtypes = [C.c_uint]; getattr(shim, name).restype = C.c_uint
    shim.nvrs_clock_bad.argtypes=[]; shim.nvrs_clock_bad.restype=C.c_uint
    shim.nvrs_clock_ns.argtypes=[]; shim.nvrs_clock_ns.restype=C.c_uint64
    lib=bind(path); rows=[]
    # support,scale,kHz,targetcommand,rawstatus,failcount
    cases=[(support,100,405999,2,0,0xffffffff) for support in range(16)]
    cases += [(15,scale,khz,2,0,0xffffffff)
              for scale in [0,1,99,100,101,125,0xffffffff]
              for khz in [0,999,1000,1234567,0xffffffff]]
    cases += [(15,100,405999,target,raw,0xffffffff)
              for target in range(3) for raw in list(range(1,104))+[0xffffffff]]
    cases += [(15,100,405999,target,raw,count)
              for target in range(3) for raw in [3,102] for count in [1,2,3,45]]
    for case_number, case in enumerate(cases):
        if os.environ.get('NVRS_CLOCK_PROGRESS'):
            print(f'case {case_number}: {case}',file=sys.stderr,flush=True)
        assert lib.nvmlInit_v2()==0
        try:
            h=handle(lib)
            shim.nvrs_clock_arm(1,*case)
            observations=[]
            for kind in [0,1,2,3,0,2,4,0xffffffff]:
                observations.append({'kind':kind,'result':observe(lib,h,kind)})
            # Output validation must precede domain discovery/type validation.
            observations.append({'kind':4,'null':True,'result':observe(lib,h,4,True)})
            rows.append({'case':case,'observations':observations,
                         'calls':[shim.nvrs_clock_calls(i) for i in range(3)],
                         'domain_inputs':[shim.nvrs_clock_input(i) for i in range(min(16,shim.nvrs_clock_calls(1)))],
                         'bad_request':shim.nvrs_clock_bad(),'virtual_ns':shim.nvrs_clock_ns()})
            assert rows[-1]['bad_request']==0,rows[-1]
        finally:
            shim.nvrs_clock_arm(0,0,0,0,0,0,0)
            assert lib.nvmlShutdown()==0
    print(json.dumps(rows))

def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--library',type=Path,required=True)
    parser.add_argument('--out',type=Path)
    parser.add_argument('--fixture-child',action='store_true')
    parser.add_argument('--null-handle-child', type=int)
    args=parser.parse_args()
    if args.fixture_child: fixture_child(args.library); return
    if args.null_handle_child is not None:
        import resource
        resource.setrlimit(resource.RLIMIT_CORE, (0, 0))
        lib = bind(args.library)
        assert lib.nvmlInit_v2() == 0
        print(json.dumps(observe(lib, None, args.null_handle_child)), flush=True)
        assert lib.nvmlShutdown() == 0
        return
    if args.out is None or args.out.exists(): parser.error('--out must be a new file')
    assert hashlib.sha256(ORIGINAL.read_bytes()).hexdigest()==EXPECTED
    path=args.library.resolve(strict=True); old,new=bind(ORIGINAL),bind(path)
    exact=[]; samples=[]; failures=[]; inconclusive=[]
    def same(case,ho,hn,kind,null,expected):
        a,b=observe(old,ho,kind,null),observe(new,hn,kind,null)
        row={'case':case,'kind':kind,'original':a,'rust':b}; exact.append(row)
        if a!=b or a['status']!=expected: failures.append(row)
    for h in [None,C.c_void_p(1)]:
        for kind in [0,4,0xffffffff]:
            for null in [False,True]: same('preinit',h,h,kind,null,1)
    assert old.nvmlInit_v2()==0,'actual NVIDIA device access required'
    initialized=False
    try:
        assert new.nvmlInit_v2()==0;initialized=True
        ho,hn=handle(old),handle(new)
        for kind in [0,1,2,3,4,0xffffffff]:
            same('null-output',ho,hn,kind,True,2)
        for kind in [4,0xffffffff]: same('invalid-type',ho,hn,kind,False,3)
        for kind in range(4):
            for sample in range(5):
                attempts=[]
                for attempt in range(8):
                    a,b,c=observe(old,ho,kind),observe(new,hn,kind),observe(old,ho,kind)
                    row={'original_before':a,'rust':b,'original_after':c};attempts.append(row)
                    if any(x['status'] for x in [a,b,c]): failures.append(row);break
                    if a['mhz']==b['mhz']==c['mhz']:break
                else: inconclusive.append({'kind':kind,'sample':sample})
                samples.append({'kind':kind,'sample':sample,'attempts':attempts})
    finally:
        if initialized: assert new.nvmlShutdown()==0
        assert old.nvmlShutdown()==0
    same('postshutdown',ho,hn,0,False,1)
    malformed=[]
    for kind in [0, 4, 0xffffffff]:
        row={'kind':kind}
        for label, library in [('original', ORIGINAL), ('rust', path)]:
            result=subprocess.run([sys.executable,str(Path(__file__).resolve()),'--null-handle-child',str(kind),'--library',str(library)],capture_output=True,text=True,timeout=15)
            row[label]={'returncode':result.returncode,'stdout':result.stdout.strip()}
        malformed.append(row)
    synthetic={};source=ROOT/'validation/clock_reply_fixture.c'
    with tempfile.TemporaryDirectory(prefix='nvrs-clock-') as tmp:
        shim=Path(tmp)/'fixture.so'
        subprocess.run(['cc','-std=c11','-O2','-Wall','-Wextra','-Werror','-shared','-fPIC',str(source),'-o',str(shim)],check=True)
        env={k:v for k,v in os.environ.items() if k not in ['LD_PRELOAD','LD_LIBRARY_PATH']};env['LD_PRELOAD']=str(shim)
        for label,library in [('original',ORIGINAL),('rust',path)]:
            result=subprocess.run([sys.executable,str(Path(__file__).resolve()),'--fixture-child','--library',str(library)],
                                  env=env,capture_output=True,text=True,timeout=120)
            assert result.returncode==0,(label,result.stderr,result.returncode)
            synthetic[label]=json.loads(result.stdout)
    for a,b in zip(synthetic['original'],synthetic['rust'],strict=True):
        if a!=b:failures.append({'original':a,'rust':b})
    report={'status':'failed' if failures else 'inconclusive' if inconclusive else 'passed',
            'exact_case_count':len(exact),'live_sample_count':len(samples),
            'synthetic_case_count':len(synthetic['original']),'failure_count':len(failures),
            'inconclusive_count':len(inconclusive),'failures':failures,'inconclusive':inconclusive,
            'exact_cases':exact,'live_samples':samples,'synthetic_cases':synthetic,'malformed_handle_observations':malformed,
            'original_sha256':EXPECTED,'library_sha256':hashlib.sha256(path.read_bytes()).hexdigest(),
            'fixture_sha256':hashlib.sha256(source.read_bytes()).hexdigest(),
            'limits':['Initialized null-handle queries may crash the original; Rust returns error2, an explicit safety divergence',
                      'One physical GTX1650Ti ordinary RM path; alternate capability/MIG/vGPU paths unimplemented',
                      'Synthetic replies and virtual time exercise userspace behavior; no GPU clocks or settings changed',
                      'Sequential live values establish only stable observed samples, not simultaneous all-state equality']}
    with args.out.open('x') as f:f.write(json.dumps(report,indent=2)+'\n')
    print(json.dumps({k:report[k] for k in ['status','exact_case_count','live_sample_count','synthetic_case_count','failure_count','inconclusive_count']},indent=2))
    if failures:raise SystemExit(1)
    if inconclusive:raise SystemExit(2)
if __name__=='__main__':main()
