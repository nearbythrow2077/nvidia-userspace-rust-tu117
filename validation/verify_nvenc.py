#!/usr/bin/env python3
"""Differential checks of recovered stateless NVENC logic; never open a session.

The direct internal-helper call is admitted only for the exact analyzed library
SHA-256, and its mapped instructions are compared with the same on-disk bytes.
"""
import argparse
import ctypes
import hashlib
import json
from pathlib import Path
import random
import struct

ORIGINAL=Path('/usr/lib/x86_64-linux-gnu/libnvidia-encode.so.595.99.02')
EXPECTED_SHA256='2dcf63dce0a05ca17eadfc7feb1800036bbcdbd3f34dec2ed73680d38089bbb9'
PUBLIC_VERSION_VA=0x38EB0
DECODER_VA=0x1C7B0
DECODER_LENGTH=0x59

def file_offset(data, address):
    assert data[:6]==b'\x7fELF\x02\x01', 'expected ELF64 little endian'
    assert struct.unpack_from('<H',data,18)[0]==62, 'expected x86-64'
    phoff=struct.unpack_from('<Q',data,32)[0]
    entsize,count=struct.unpack_from('<HH',data,54)
    for i in range(count):
        kind,flags,off,va,pa,filesz,memsz,align=struct.unpack_from('<IIQQQQQQ',data,phoff+i*entsize)
        if kind==1 and va<=address<va+filesz:
            return off+(address-va)
    raise AssertionError('unmapped virtual address')

def query_check(function, offset, initial):
    storage=(ctypes.c_ubyte*24)(*([0xA5]*24))
    initial_bytes=initial.to_bytes(4,'little')
    for i,b in enumerate(initial_bytes): storage[offset+i]=b
    before=bytes(storage)
    status=function(ctypes.cast(ctypes.byref(storage,offset),ctypes.POINTER(ctypes.c_uint32)))
    after=bytes(storage)
    assert after[:offset]==before[:offset] and after[offset+4:]==before[offset+4:], 'store exceeded four-byte output'
    return status,int.from_bytes(after[offset:offset+4],'little')

def main():
    ap=argparse.ArgumentParser(description=__doc__)
    ap.add_argument('--library',required=True,type=Path,help='built Rust cdylib')
    ap.add_argument('--out',type=Path,help='write JSON validation report; refuses overwrite')
    ap.add_argument('--original',type=Path,default=ORIGINAL)
    args=ap.parse_args()
    data=args.original.read_bytes()
    original_digest=hashlib.sha256(data).hexdigest()
    assert original_digest==EXPECTED_SHA256, 'original library changed; static analysis must be repeated'
    original=ctypes.CDLL(str(args.original))
    rebuilt_path=args.library.resolve(strict=True)
    rebuilt=ctypes.CDLL(str(rebuilt_path))
    original_query=original.NvEncodeAPIGetMaxSupportedVersion
    rebuilt_query=rebuilt.NvEncodeAPIGetMaxSupportedVersion
    for fn in [original_query,rebuilt_query]:
        fn.argtypes=[ctypes.POINTER(ctypes.c_uint32)]
        fn.restype=ctypes.c_int
    assert original_query(None)==rebuilt_query(None)==6
    rng=random.Random(0x4E56454E43)
    query_cases=0
    for offset in range(1,16):
        for initial in [0,1,0xFFFFFFFF,0xA5A5A5A5]+[rng.getrandbits(32) for _ in range(128)]:
            expected=query_check(original_query,offset,initial)
            actual=query_check(rebuilt_query,offset,initial)
            assert expected==actual==(0,0xD0),(offset,initial,expected,actual)
            query_cases+=1

    # Recovered pure function only. No session, CUDA init, or driver calls.
    base=ctypes.cast(original_query,ctypes.c_void_p).value-PUBLIC_VERSION_VA
    off=file_offset(data,DECODER_VA)
    code=data[off:off+DECODER_LENGTH]
    assert ctypes.string_at(base+DECODER_VA,DECODER_LENGTH)==code, 'loaded helper differs from analyzed on-disk bytes'
    OriginalDecoder=ctypes.CFUNCTYPE(ctypes.c_uint32,ctypes.c_uint32,ctypes.c_void_p)
    original_decode=OriginalDecoder(base+DECODER_VA)
    rebuilt_decode=rebuilt.nvrsNvencDecodeApiVersion
    rebuilt_decode.argtypes=[ctypes.c_uint32,ctypes.c_void_p]
    rebuilt_decode.restype=ctypes.c_uint32
    values=[]
    for tag in range(8):
        for minor in range(16):
            for low in [0,1,13,0xFFFF,0x00FFFFFF]:
                packed=(tag<<28)|(minor<<24)|low
                values.extend([packed,packed|0x80000000])
    values.extend(rng.getrandbits(32) for _ in range(16384))
    decoder_cases=0
    for value in values:
        # Null output is independent of the returned conversion.
        assert original_decode(value,None)==rebuilt_decode(value,None)
        # Test unaligned stores as well as sentinel preservation.
        offset=1+(value%4)
        a=(ctypes.c_ubyte*16)(*([0x5A]*16))
        b=(ctypes.c_ubyte*16)(*([0x5A]*16))
        old=original_decode(value,ctypes.byref(a,offset))
        new=rebuilt_decode(value,ctypes.byref(b,offset))
        assert old==new and bytes(a)==bytes(b),(hex(value),old,new,bytes(a).hex(),bytes(b).hex())
        assert bytes(a)[:offset]==bytes([0x5A])*offset
        assert bytes(a)[offset+4:]==bytes([0x5A])*(16-offset-4)
        decoder_cases+=1

    create=original.NvEncodeAPICreateInstance
    create.argtypes=[ctypes.c_void_p];create.restype=ctypes.c_int
    assert create(None)==6
    create_rejections=[]
    for tag in [0,6]:
        for minor in [0,1,15]:
            for low in [0,0x00FFFFFF]:
                packed=(tag<<28)|(minor<<24)|low
                buffer=(ctypes.c_ubyte*1024)(*([0xA5]*1024))
                ctypes.c_uint32.from_buffer(buffer).value=packed
                before=bytes(buffer)
                status=create(buffer)
                assert status==15 and before==bytes(buffer)
                create_rejections.append({'packed_version':hex(packed),'status':status,'buffer_unchanged':True})
    report={
        'status':'passed',
        'original_path':str(args.original),'original_sha256':original_digest,
        'rebuilt_path':str(rebuilt_path),'rebuilt_sha256':hashlib.sha256(rebuilt_path.read_bytes()).hexdigest(),
        'max_supported_version':{'value':0xD0,'major':13,'minor':0,'nonnull_cases':query_cases,'null_cases':1,'sentinels_unchanged':True},
        'version_decoder':{'elf_virtual_address':hex(DECODER_VA),'analyzed_bytes_sha256':hashlib.sha256(code).hexdigest(),'packed_inputs':decoder_cases,'null_output_cases':decoder_cases,'unaligned_output_cases':decoder_cases,'matched_original':True},
        'create_instance_characterization_only':{'null_status':6,'rejected_versions':create_rejections,'implemented_in_rust':False},
        'limits':['Stateless version logic only','No encoder or device session opened','Original NvTool instrumentation is not replicated','Internal helper address is valid only for the exact verified original SHA-256','No ABI compatibility or functional equivalence claim for encoding']
    }
    rendered=json.dumps(report,indent=2)+'\n'
    if args.out:
        with args.out.open('x') as out:out.write(rendered)
    print(rendered)

if __name__=='__main__':main()
