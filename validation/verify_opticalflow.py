#!/usr/bin/env python3
"""Differentially test the original and reconstructed stateless version helper."""
from pathlib import Path
import argparse, ctypes as C, hashlib, json, random

def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--library',type=Path,required=True)
    parser.add_argument('--output',type=Path,required=True)
    parser.add_argument('--original',type=Path,default=Path('/usr/lib/x86_64-linux-gnu/libnvidia-opticalflow.so.595.99.02'))
    args=parser.parse_args()
    original=args.original
    libraries=[C.CDLL(str(p.resolve())) for p in (original,args.library)]
    functions=[]
    for lib in libraries:
        function=lib.NvOFGetMaxSupportedApiVersion
        function.argtypes=[C.POINTER(C.c_uint32)];function.restype=C.c_int
        functions.append(function)
    assert functions[0](None)==functions[1](None)==4
    rng=random.Random(0x595)
    for _ in range(1000):
        values=[rng.getrandbits(32) for _ in range(3)]
        buffers=[(C.c_uint32*3)(*values) for _ in functions]
        results=[function(C.cast(C.byref(buffer,4),C.POINTER(C.c_uint32))) for function,buffer in zip(functions,buffers)]
        assert results==[0,0]
        assert list(buffers[0])==list(buffers[1])==[values[0],0x50,values[2]]
    report=dict(status='passed',cases=1001,original=str(original),original_sha256=hashlib.sha256(original.read_bytes()).hexdigest(),
                reconstructed_library=str(args.library.resolve()),reconstructed_sha256=hashlib.sha256(args.library.read_bytes()).hexdigest(),
                evidence='REA symbol disassembly: 22-byte helper at ELF virtual address 0x5280',
                observed_version=0x50,limitations=['No optical-flow session created; only the version query was tested'])
    with args.output.open('x') as output:
        json.dump(report,output,indent=2);output.write('\n')
    print(json.dumps(report,indent=2))

if __name__=='__main__':main()
