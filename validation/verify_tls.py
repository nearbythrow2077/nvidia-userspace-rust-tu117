#!/usr/bin/env python3
"""Compare independent TLS-library scalar functions in separate child processes.

No TLS data symbol, callback, thread-list, or dispatch-function API is invoked.
"""
import argparse
import ctypes
import hashlib
import json
from pathlib import Path
import subprocess
import sys

ORIGINAL=Path('/usr/lib/x86_64-linux-gnu/libnvidia-tls.so.595.99.02')
EXPECTED_SHA256='d078f608c3c77471f1bb2dca4aedc567e2dd319e45e07aba40d85ac30aa1d67d'
VERSION=b'595.99.02\0'

def worker(path):
    lib=ctypes.CDLL(str(Path(path).resolve(strict=True)))
    version=lib._nv023tls
    version.argtypes=[ctypes.c_void_p];version.restype=ctypes.c_void_p
    get=lib._nv028tls;get.argtypes=[];get.restype=ctypes.c_uint32
    set_flag=lib._nv021tls;set_flag.argtypes=[];set_flag.restype=None
    returned=version(None)
    assert returned is not None and ctypes.string_at(returned)==VERSION[:-1]
    cases=[]
    samples=[None,b'',VERSION,VERSION+b'ignored suffix',b'595.99.03\0']
    for i in range(len(VERSION)):
        for byte in range(256):
            if byte==VERSION[i]:continue
            sample=bytearray(VERSION);sample[i]=byte;samples.append(bytes(sample))
    for sample in samples:
        storage=ctypes.create_string_buffer(sample) if sample is not None else None
        before=bytes(storage) if storage is not None else None
        p=version(storage)
        matches=sample is not None and sample[:10]==VERSION
        assert (p is None)==matches
        if p is not None:
            assert p==returned, 'non-null results must point to the same static version'
            assert ctypes.string_at(p)==VERSION[:-1]
        if storage is not None:assert bytes(storage)==before
        cases.append({'sample_hex':sample.hex() if sample is not None else None,'null_result':p is None})
    states=[get()]
    set_flag();states.append(get())
    set_flag();states.append(get())
    assert states==[0,1,1],states
    # Run in a new thread only to characterize that this scalar flag is global.
    import threading
    thread_values=[]
    t=threading.Thread(target=lambda:thread_values.append(get()));t.start();t.join()
    assert thread_values==[1]
    return {'version_string':ctypes.string_at(returned).decode(),'version_case_count':len(cases),'cases':cases,'input_buffers_unchanged':True,'same_pointer_for_all_nonnull_results':True,'process_flag_states':states,'new_thread_observes_flag':thread_values[0]}

def main():
    if len(sys.argv)==3 and sys.argv[1]=='--worker':
        print(json.dumps(worker(sys.argv[2]),sort_keys=True));return
    ap=argparse.ArgumentParser(description=__doc__)
    ap.add_argument('--library',required=True,type=Path,help='built reconstructed cdylib')
    ap.add_argument('--out',type=Path,help='new JSON report path; refuses overwrite')
    ap.add_argument('--original',type=Path,default=ORIGINAL)
    args=ap.parse_args()
    digest=hashlib.sha256(args.original.read_bytes()).hexdigest()
    assert digest==EXPECTED_SHA256,'original changed; repeat analysis first'
    rebuilt=args.library.resolve(strict=True)
    script=Path(__file__).resolve()
    def run(path):
        completed=subprocess.run([sys.executable,str(script),'--worker',str(path)],check=True,capture_output=True,text=True,timeout=30)
        return json.loads(completed.stdout)
    old=run(args.original);new=run(rebuilt)
    assert old==new,'scalar observations differ'
    # Keep the report compact; inputs are deterministically enumerated in source.
    old.pop('cases')
    result={'status':'passed','original_path':str(args.original),'original_sha256':digest,'rebuilt_path':str(rebuilt),'rebuilt_sha256':hashlib.sha256(rebuilt.read_bytes()).hexdigest(),'observations':old,'execution':'original and rebuilt loaded in separate short-lived child processes','limits':['Only3 independent scalar functions reconstructed','No vendor ELF STT_TLS data symbols exported','No full TLS dispatch compatibility claim','Rust flag uses relaxed atomics; original concurrent data-race behavior not reproduced','No callback/allocator/registration/destruction APIs invoked']}
    rendered=json.dumps(result,indent=2)+'\n'
    if args.out:
        with args.out.open('x') as out:out.write(rendered)
    print(rendered)

if __name__=='__main__':main()
