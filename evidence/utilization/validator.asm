
/usr/lib/x86_64-linux-gnu/libnvidia-ml.so.595.99.02:     file format elf64-x86-64


Disassembly of section .text:

000000000007d370 <nvmlDeviceSetTemperatureThreshold@@Base+0x1d0>:
   7d370:	55                   	push   rbp
   7d371:	48 89 e5             	mov    rbp,rsp
   7d374:	41 56                	push   r14
   7d376:	49 89 f6             	mov    r14,rsi
   7d379:	41 55                	push   r13
   7d37b:	48 8d 75 dc          	lea    rsi,[rbp-0x24]
   7d37f:	49 89 fd             	mov    r13,rdi
   7d382:	41 54                	push   r12
   7d384:	48 83 ec 28          	sub    rsp,0x28
   7d388:	e8 43 88 ff ff       	call   75bd0 <nvmlGpmSetStreamingEnabled@@Base+0x1e0>
   7d38d:	41 89 c4             	mov    r12d,eax
   7d390:	83 f8 02             	cmp    eax,0x2
   7d393:	74 0f                	je     7d3a4 <nvmlDeviceSetTemperatureThreshold@@Base+0x204>
   7d395:	83 f8 0f             	cmp    eax,0xf
   7d398:	74 0a                	je     7d3a4 <nvmlDeviceSetTemperatureThreshold@@Base+0x204>
   7d39a:	85 c0                	test   eax,eax
   7d39c:	74 1a                	je     7d3b8 <nvmlDeviceSetTemperatureThreshold@@Base+0x218>
   7d39e:	41 bc e7 03 00 00    	mov    r12d,0x3e7
   7d3a4:	48 83 c4 28          	add    rsp,0x28
   7d3a8:	44 89 e0             	mov    eax,r12d
   7d3ab:	41 5c                	pop    r12
   7d3ad:	41 5d                	pop    r13
   7d3af:	41 5e                	pop    r14
   7d3b1:	5d                   	pop    rbp
   7d3b2:	c3                   	ret
   7d3b3:	0f 1f 44 00 00       	nop    DWORD PTR [rax+rax*1+0x0]
   7d3b8:	8b 45 dc             	mov    eax,DWORD PTR [rbp-0x24]
   7d3bb:	85 c0                	test   eax,eax
   7d3bd:	74 51                	je     7d410 <nvmlDeviceSetTemperatureThreshold@@Base+0x270>
   7d3bf:	4d 85 f6             	test   r14,r14
   7d3c2:	0f 84 c8 00 00 00    	je     7d490 <nvmlDeviceSetTemperatureThreshold@@Base+0x2f0>
   7d3c8:	49 8b bd d8 56 02 00 	mov    rdi,QWORD PTR [r13+0x256d8]
   7d3cf:	48 85 ff             	test   rdi,rdi
   7d3d2:	0f 84 a8 00 00 00    	je     7d480 <nvmlDeviceSetTemperatureThreshold@@Base+0x2e0>
   7d3d8:	48 8b 87 28 01 00 00 	mov    rax,QWORD PTR [rdi+0x128]
   7d3df:	48 85 c0             	test   rax,rax
   7d3e2:	0f 84 98 00 00 00    	je     7d480 <nvmlDeviceSetTemperatureThreshold@@Base+0x2e0>
   7d3e8:	48 8b 00             	mov    rax,QWORD PTR [rax]
   7d3eb:	48 85 c0             	test   rax,rax
   7d3ee:	0f 84 8c 00 00 00    	je     7d480 <nvmlDeviceSetTemperatureThreshold@@Base+0x2e0>
   7d3f4:	48 83 c4 28          	add    rsp,0x28
   7d3f8:	4c 89 f2             	mov    rdx,r14
   7d3fb:	4c 89 ee             	mov    rsi,r13
   7d3fe:	41 5c                	pop    r12
   7d400:	41 5d                	pop    r13
   7d402:	41 5e                	pop    r14
   7d404:	5d                   	pop    rbp
   7d405:	ff e0                	jmp    rax
   7d407:	66 0f 1f 84 00 00 00 	nop    WORD PTR [rax+rax*1+0x0]
   7d40e:	00 00 
   7d410:	48 8d 05 61 96 09 01 	lea    rax,[rip+0x1099661]        # 1116a78 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x107af08>
   7d417:	41 bc 03 00 00 00    	mov    r12d,0x3
   7d41d:	83 38 03             	cmp    DWORD PTR [rax],0x3
   7d420:	7e 82                	jle    7d3a4 <nvmlDeviceSetTemperatureThreshold@@Base+0x204>
   7d422:	48 8d 3d 37 96 09 01 	lea    rdi,[rip+0x1099637]        # 1116a60 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x107aef0>
   7d429:	e8 92 43 11 00       	call   1917c0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xf5c50>
   7d42e:	bf ba 00 00 00       	mov    edi,0xba
   7d433:	31 c0                	xor    eax,eax
   7d435:	f3 0f 11 45 cc       	movss  DWORD PTR [rbp-0x34],xmm0
   7d43a:	e8 71 22 fa ff       	call   1f6b0 <syscall@plt>
   7d43f:	f3 0f 10 45 cc       	movss  xmm0,DWORD PTR [rbp-0x34]
   7d444:	f3 0f 59 05 fc b0 11 	mulss  xmm0,DWORD PTR [rip+0x11b0fc]        # 198548 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfc9d8>
   7d44b:	00 
   7d44c:	41 b8 97 11 00 00    	mov    r8d,0x1197
   7d452:	48 89 c2             	mov    rdx,rax
   7d455:	48 8d 0d b4 e5 11 00 	lea    rcx,[rip+0x11e5b4]        # 19ba10 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xffea0>
   7d45c:	48 8d 35 5f af 11 00 	lea    rsi,[rip+0x11af5f]        # 1983c2 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfc852>
   7d463:	b8 01 00 00 00       	mov    eax,0x1
   7d468:	48 8d 3d a1 af 11 00 	lea    rdi,[rip+0x11afa1]        # 198410 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfc8a0>
   7d46f:	f3 0f 5a c0          	cvtss2sd xmm0,xmm0
   7d473:	e8 88 6c 0b 00       	call   134100 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x98590>
   7d478:	e9 27 ff ff ff       	jmp    7d3a4 <nvmlDeviceSetTemperatureThreshold@@Base+0x204>
   7d47d:	0f 1f 00             	nop    DWORD PTR [rax]
   7d480:	41 bc 03 00 00 00    	mov    r12d,0x3
   7d486:	e9 19 ff ff ff       	jmp    7d3a4 <nvmlDeviceSetTemperatureThreshold@@Base+0x204>
   7d48b:	0f 1f 44 00 00       	nop    DWORD PTR [rax+rax*1+0x0]
   7d490:	41 bc 02 00 00 00    	mov    r12d,0x2
   7d496:	e9 09 ff ff ff       	jmp    7d3a4 <nvmlDeviceSetTemperatureThreshold@@Base+0x204>
   7d49b:	0f 1f 44 00 00       	nop    DWORD PTR [rax+rax*1+0x0]
