
/usr/lib/x86_64-linux-gnu/libnvidia-ml.so.595.99.02:     file format elf64-x86-64


Disassembly of section .text:

000000000010ce90 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x71320>:
  10ce90:	48 b8 01 00 00 00 02 	movabs rax,0x200000001
  10ce97:	00 00 00 
  10ce9a:	55                   	push   rbp
  10ce9b:	48 89 e5             	mov    rbp,rsp
  10ce9e:	41 57                	push   r15
  10cea0:	41 56                	push   r14
  10cea2:	41 55                	push   r13
  10cea4:	49 89 fd             	mov    r13,rdi
  10cea7:	41 54                	push   r12
  10cea9:	49 89 f4             	mov    r12,rsi
  10ceac:	53                   	push   rbx
  10cead:	48 83 ec 18          	sub    rsp,0x18
  10ceb1:	48 89 45 c4          	mov    QWORD PTR [rbp-0x3c],rax
  10ceb5:	c7 45 cc 03 00 00 00 	mov    DWORD PTR [rbp-0x34],0x3
  10cebc:	48 85 f6             	test   rsi,rsi
  10cebf:	74 08                	je     10cec9 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x71359>
  10cec1:	80 3e 01             	cmp    BYTE PTR [rsi],0x1
  10cec4:	74 03                	je     10cec9 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x71359>
  10cec6:	8b 46 14             	mov    eax,DWORD PTR [rsi+0x14]
  10cec9:	49 8d 9c 24 5c 52 02 	lea    rbx,[r12+0x2525c]
  10ced0:	00 
  10ced1:	31 c0                	xor    eax,eax
  10ced3:	49 8d bc 24 64 52 02 	lea    rdi,[r12+0x25264]
  10ceda:	00 
  10cedb:	49 c7 84 24 5c 52 02 	mov    QWORD PTR [r12+0x2525c],0x0
  10cee2:	00 00 00 00 00 
  10cee7:	48 83 e7 f8          	and    rdi,0xfffffffffffffff8
  10ceeb:	48 89 d9             	mov    rcx,rbx
  10ceee:	4c 8d 7d c0          	lea    r15,[rbp-0x40]
  10cef2:	49 c7 84 24 b4 52 02 	mov    QWORD PTR [r12+0x252b4],0x0
  10cef9:	00 00 00 00 00 
  10cefe:	48 29 f9             	sub    rcx,rdi
  10cf01:	4d 8d b4 24 bc 52 02 	lea    r14,[r12+0x252bc]
  10cf08:	00 
  10cf09:	83 c1 60             	add    ecx,0x60
  10cf0c:	c1 e9 03             	shr    ecx,0x3
  10cf0f:	f3 48 ab             	rep stos QWORD PTR es:[rdi],rax
  10cf12:	89 03                	mov    DWORD PTR [rbx],eax
  10cf14:	48 89 da             	mov    rdx,rbx
  10cf17:	4c 89 e6             	mov    rsi,r12
  10cf1a:	4c 89 ef             	mov    rdi,r13
  10cf1d:	48 83 c3 18          	add    rbx,0x18
  10cf21:	49 83 c7 04          	add    r15,0x4
  10cf25:	e8 d6 f9 ff ff       	call   10c900 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x70d90>
  10cf2a:	89 43 fc             	mov    DWORD PTR [rbx-0x4],eax
  10cf2d:	4c 39 f3             	cmp    rbx,r14
  10cf30:	74 0e                	je     10cf40 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x713d0>
  10cf32:	41 8b 07             	mov    eax,DWORD PTR [r15]
  10cf35:	eb db                	jmp    10cf12 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x713a2>
  10cf37:	66 0f 1f 84 00 00 00 	nop    WORD PTR [rax+rax*1+0x0]
  10cf3e:	00 00 
  10cf40:	48 83 c4 18          	add    rsp,0x18
  10cf44:	31 c0                	xor    eax,eax
  10cf46:	5b                   	pop    rbx
  10cf47:	41 5c                	pop    r12
  10cf49:	41 5d                	pop    r13
  10cf4b:	41 5e                	pop    r14
  10cf4d:	41 5f                	pop    r15
  10cf4f:	5d                   	pop    rbp
  10cf50:	c3                   	ret
  10cf51:	66 2e 0f 1f 84 00 00 	cs nop WORD PTR [rax+rax*1+0x0]
  10cf58:	00 00 00 
  10cf5b:	0f 1f 44 00 00       	nop    DWORD PTR [rax+rax*1+0x0]
  10cf60:	55                   	push   rbp
  10cf61:	48 89 e5             	mov    rbp,rsp
  10cf64:	41 57                	push   r15
  10cf66:	41 56                	push   r14
  10cf68:	49 89 ce             	mov    r14,rcx
  10cf6b:	41 55                	push   r13
  10cf6d:	41 89 d5             	mov    r13d,edx
  10cf70:	41 54                	push   r12
  10cf72:	53                   	push   rbx
  10cf73:	48 89 f3             	mov    rbx,rsi
  10cf76:	48 83 ec 18          	sub    rsp,0x18
  10cf7a:	8b 86 bc 52 02 00    	mov    eax,DWORD PTR [rsi+0x252bc]
  10cf80:	85 c0                	test   eax,eax
  10cf82:	75 3d                	jne    10cfc1 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x71451>
  10cf84:	49 89 fc             	mov    r12,rdi
  10cf87:	4c 8d be c0 52 02 00 	lea    r15,[rsi+0x252c0]
  10cf8e:	66 90                	xchg   ax,ax
  10cf90:	31 d2                	xor    edx,edx
  10cf92:	be 01 00 00 00       	mov    esi,0x1
  10cf97:	4c 89 ff             	mov    rdi,r15
  10cf9a:	e8 91 48 08 00       	call   191830 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xf5cc0>
  10cf9f:	85 c0                	test   eax,eax
  10cfa1:	75 ed                	jne    10cf90 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x71420>
  10cfa3:	8b 83 bc 52 02 00    	mov    eax,DWORD PTR [rbx+0x252bc]
  10cfa9:	85 c0                	test   eax,eax
  10cfab:	0f 84 cf 00 00 00    	je     10d080 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x71510>
  10cfb1:	31 f6                	xor    esi,esi
  10cfb3:	4c 89 ff             	mov    rdi,r15
  10cfb6:	8b 83 c0 52 02 00    	mov    eax,DWORD PTR [rbx+0x252c0]
  10cfbc:	e8 7f 48 08 00       	call   191840 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xf5cd0>
  10cfc1:	44 8b a3 c4 52 02 00 	mov    r12d,DWORD PTR [rbx+0x252c4]
  10cfc8:	48 8d 83 5c 52 02 00 	lea    rax,[rbx+0x2525c]
  10cfcf:	45 85 e4             	test   r12d,r12d
  10cfd2:	75 34                	jne    10d008 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x71498>
  10cfd4:	44 39 28             	cmp    DWORD PTR [rax],r13d
  10cfd7:	0f 84 c3 00 00 00    	je     10d0a0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x71530>
  10cfdd:	41 83 c4 01          	add    r12d,0x1
  10cfe1:	48 83 c0 18          	add    rax,0x18
  10cfe5:	41 83 fc 04          	cmp    r12d,0x4
  10cfe9:	75 e9                	jne    10cfd4 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x71464>
  10cfeb:	41 bc 03 00 00 00    	mov    r12d,0x3
  10cff1:	48 8d 65 d8          	lea    rsp,[rbp-0x28]
  10cff5:	44 89 e0             	mov    eax,r12d
  10cff8:	5b                   	pop    rbx
  10cff9:	41 5c                	pop    r12
  10cffb:	41 5d                	pop    r13
  10cffd:	41 5e                	pop    r14
  10cfff:	41 5f                	pop    r15
  10d001:	5d                   	pop    rbp
  10d002:	c3                   	ret
  10d003:	0f 1f 44 00 00       	nop    DWORD PTR [rax+rax*1+0x0]
  10d008:	48 8d 05 69 9a 00 01 	lea    rax,[rip+0x1009a69]        # 1116a78 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x107af08>
  10d00f:	83 38 01             	cmp    DWORD PTR [rax],0x1
  10d012:	7e dd                	jle    10cff1 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x71481>
  10d014:	48 8d 3d 45 9a 00 01 	lea    rdi,[rip+0x1009a45]        # 1116a60 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x107aef0>
  10d01b:	e8 a0 47 08 00       	call   1917c0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xf5c50>
  10d020:	bf ba 00 00 00       	mov    edi,0xba
  10d025:	31 c0                	xor    eax,eax
  10d027:	f3 0f 11 45 cc       	movss  DWORD PTR [rbp-0x34],xmm0
  10d02c:	e8 7f 26 f1 ff       	call   1f6b0 <syscall@plt>
  10d031:	f3 0f 10 45 cc       	movss  xmm0,DWORD PTR [rbp-0x34]
  10d036:	41 54                	push   r12
  10d038:	4c 8d 0d 31 3b 0c 00 	lea    r9,[rip+0xc3b31]        # 1d0b70 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x135000>
  10d03f:	f3 0f 59 05 01 b5 08 	mulss  xmm0,DWORD PTR [rip+0x8b501]        # 198548 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfc9d8>
  10d046:	00 
  10d047:	68 7e 0c 00 00       	push   0xc7e
  10d04c:	48 89 c2             	mov    rdx,rax
  10d04f:	41 b8 7e 0c 00 00    	mov    r8d,0xc7e
  10d055:	f3 0f 5a c0          	cvtss2sd xmm0,xmm0
  10d059:	48 8d 0d 70 da 0b 00 	lea    rcx,[rip+0xbda70]        # 1caad0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x12ef60>
  10d060:	48 8d 35 a8 8c 0d 00 	lea    rsi,[rip+0xd8ca8]        # 1e5d0f <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x14a19f>
  10d067:	b8 01 00 00 00       	mov    eax,0x1
  10d06c:	48 8d 3d ed b5 08 00 	lea    rdi,[rip+0x8b5ed]        # 198660 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfcaf0>
  10d073:	e8 88 70 02 00       	call   134100 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x98590>
  10d078:	58                   	pop    rax
  10d079:	5a                   	pop    rdx
  10d07a:	e9 72 ff ff ff       	jmp    10cff1 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x71481>
  10d07f:	90                   	nop
  10d080:	48 89 de             	mov    rsi,rbx
  10d083:	4c 89 e7             	mov    rdi,r12
  10d086:	e8 05 fe ff ff       	call   10ce90 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x71320>
  10d08b:	c7 83 bc 52 02 00 01 	mov    DWORD PTR [rbx+0x252bc],0x1
  10d092:	00 00 00 
  10d095:	89 83 c4 52 02 00    	mov    DWORD PTR [rbx+0x252c4],eax
  10d09b:	e9 11 ff ff ff       	jmp    10cfb1 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x71441>
  10d0a0:	4b 8d 04 64          	lea    rax,[r12+r12*2]
  10d0a4:	48 8d 04 c3          	lea    rax,[rbx+rax*8]
  10d0a8:	44 8b a0 70 52 02 00 	mov    r12d,DWORD PTR [rax+0x25270]
  10d0af:	45 85 e4             	test   r12d,r12d
  10d0b2:	74 5c                	je     10d110 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x715a0>
  10d0b4:	48 8d 05 bd 99 00 01 	lea    rax,[rip+0x10099bd]        # 1116a78 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x107af08>
  10d0bb:	83 38 01             	cmp    DWORD PTR [rax],0x1
  10d0be:	0f 8e 2d ff ff ff    	jle    10cff1 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x71481>
  10d0c4:	48 8d 3d 95 99 00 01 	lea    rdi,[rip+0x1009995]        # 1116a60 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x107aef0>
  10d0cb:	e8 f0 46 08 00       	call   1917c0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xf5c50>
  10d0d0:	bf ba 00 00 00       	mov    edi,0xba
  10d0d5:	31 c0                	xor    eax,eax
  10d0d7:	f3 0f 11 45 cc       	movss  DWORD PTR [rbp-0x34],xmm0
  10d0dc:	e8 cf 25 f1 ff       	call   1f6b0 <syscall@plt>
  10d0e1:	f3 0f 10 45 cc       	movss  xmm0,DWORD PTR [rbp-0x34]
  10d0e6:	41 54                	push   r12
  10d0e8:	4c 8d 0d 81 3a 0c 00 	lea    r9,[rip+0xc3a81]        # 1d0b70 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x135000>
  10d0ef:	f3 0f 59 05 51 b4 08 	mulss  xmm0,DWORD PTR [rip+0x8b451]        # 198548 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfc9d8>
  10d0f6:	00 
  10d0f7:	68 85 0c 00 00       	push   0xc85
  10d0fc:	48 89 c2             	mov    rdx,rax
  10d0ff:	41 b8 85 0c 00 00    	mov    r8d,0xc85
  10d105:	f3 0f 5a c0          	cvtss2sd xmm0,xmm0
  10d109:	e9 4b ff ff ff       	jmp    10d059 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x714e9>
  10d10e:	66 90                	xchg   ax,ax
  10d110:	8b 80 60 52 02 00    	mov    eax,DWORD PTR [rax+0x25260]
  10d116:	45 31 e4             	xor    r12d,r12d
  10d119:	41 89 06             	mov    DWORD PTR [r14],eax
  10d11c:	e9 d0 fe ff ff       	jmp    10cff1 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x71481>
  10d121:	66 2e 0f 1f 84 00 00 	cs nop WORD PTR [rax+rax*1+0x0]
  10d128:	00 00 00 
  10d12b:	0f 1f 44 00 00       	nop    DWORD PTR [rax+rax*1+0x0]
