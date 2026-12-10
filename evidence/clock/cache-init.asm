
/usr/lib/x86_64-linux-gnu/libnvidia-ml.so.595.99.02:     file format elf64-x86-64


Disassembly of section .text:

000000000010d260 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x716f0>:
  10d260:	48 89 de             	mov    rsi,rbx
  10d263:	4c 89 f7             	mov    rdi,r14
  10d266:	e8 25 fc ff ff       	call   10ce90 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x71320>
  10d26b:	c7 83 bc 52 02 00 01 	mov    DWORD PTR [rbx+0x252bc],0x1
  10d272:	00 00 00 
  10d275:	89 83 c4 52 02 00    	mov    DWORD PTR [rbx+0x252c4],eax
  10d27b:	e9 01 ff ff ff       	jmp    10d181 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x71611>
  10d280:	4b 8d 04 64          	lea    rax,[r12+r12*2]
  10d284:	44 8b a4 c3 70 52 02 	mov    r12d,DWORD PTR [rbx+rax*8+0x25270]
  10d28b:	00 
  10d28c:	48 8d 65 e0          	lea    rsp,[rbp-0x20]
  10d290:	5b                   	pop    rbx
  10d291:	44 89 e0             	mov    eax,r12d
  10d294:	41 5c                	pop    r12
  10d296:	41 5d                	pop    r13
  10d298:	41 5e                	pop    r14
  10d29a:	5d                   	pop    rbp
  10d29b:	c3                   	ret
  10d29c:	0f 1f 40 00          	nop    DWORD PTR [rax+0x0]
  10d2a0:	55                   	push   rbp
  10d2a1:	48 89 e5             	mov    rbp,rsp
  10d2a4:	41 57                	push   r15
  10d2a6:	41 56                	push   r14
  10d2a8:	49 89 ce             	mov    r14,rcx
  10d2ab:	41 55                	push   r13
  10d2ad:	49 89 fd             	mov    r13,rdi
  10d2b0:	41 54                	push   r12
  10d2b2:	41 89 d4             	mov    r12d,edx
  10d2b5:	53                   	push   rbx
  10d2b6:	48 89 f3             	mov    rbx,rsi
  10d2b9:	48 83 ec 18          	sub    rsp,0x18
  10d2bd:	4c 89 45 c8          	mov    QWORD PTR [rbp-0x38],r8
  10d2c1:	48 85 f6             	test   rsi,rsi
  10d2c4:	74 08                	je     10d2ce <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x7175e>
  10d2c6:	80 3e 01             	cmp    BYTE PTR [rsi],0x1
  10d2c9:	74 03                	je     10d2ce <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x7175e>
  10d2cb:	8b 46 14             	mov    eax,DWORD PTR [rsi+0x14]
  10d2ce:	48 8d 05 a3 97 00 01 	lea    rax,[rip+0x10097a3]        # 1116a78 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x107af08>
  10d2d5:	83 38 04             	cmp    DWORD PTR [rax],0x4
  10d2d8:	0f 8f 02 01 00 00    	jg     10d3e0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x71870>
  10d2de:	8b 83 bc 52 02 00    	mov    eax,DWORD PTR [rbx+0x252bc]
  10d2e4:	85 c0                	test   eax,eax
  10d2e6:	75 39                	jne    10d321 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x717b1>
  10d2e8:	4c 8d bb c0 52 02 00 	lea    r15,[rbx+0x252c0]
  10d2ef:	90                   	nop
  10d2f0:	31 d2                	xor    edx,edx
  10d2f2:	be 01 00 00 00       	mov    esi,0x1
  10d2f7:	4c 89 ff             	mov    rdi,r15
  10d2fa:	e8 31 45 08 00       	call   191830 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xf5cc0>
  10d2ff:	85 c0                	test   eax,eax
  10d301:	75 ed                	jne    10d2f0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x71780>
  10d303:	8b 83 bc 52 02 00    	mov    eax,DWORD PTR [rbx+0x252bc]
  10d309:	85 c0                	test   eax,eax
  10d30b:	0f 84 2f 01 00 00    	je     10d440 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x718d0>
  10d311:	31 f6                	xor    esi,esi
  10d313:	4c 89 ff             	mov    rdi,r15
  10d316:	8b 83 c0 52 02 00    	mov    eax,DWORD PTR [rbx+0x252c0]
  10d31c:	e8 1f 45 08 00       	call   191840 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xf5cd0>
  10d321:	44 8b ab c4 52 02 00 	mov    r13d,DWORD PTR [rbx+0x252c4]
  10d328:	48 8d 83 5c 52 02 00 	lea    rax,[rbx+0x2525c]
  10d32f:	45 85 ed             	test   r13d,r13d
  10d332:	75 34                	jne    10d368 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x717f8>
  10d334:	44 39 20             	cmp    DWORD PTR [rax],r12d
  10d337:	0f 84 23 01 00 00    	je     10d460 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x718f0>
  10d33d:	41 83 c5 01          	add    r13d,0x1
  10d341:	48 83 c0 18          	add    rax,0x18
  10d345:	41 83 fd 04          	cmp    r13d,0x4
  10d349:	75 e9                	jne    10d334 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x717c4>
  10d34b:	41 bd 02 00 00 00    	mov    r13d,0x2
  10d351:	48 8d 65 d8          	lea    rsp,[rbp-0x28]
  10d355:	44 89 e8             	mov    eax,r13d
  10d358:	5b                   	pop    rbx
  10d359:	41 5c                	pop    r12
  10d35b:	41 5d                	pop    r13
  10d35d:	41 5e                	pop    r14
  10d35f:	41 5f                	pop    r15
  10d361:	5d                   	pop    rbp
  10d362:	c3                   	ret
  10d363:	0f 1f 44 00 00       	nop    DWORD PTR [rax+rax*1+0x0]
  10d368:	48 8d 05 09 97 00 01 	lea    rax,[rip+0x1009709]        # 1116a78 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x107af08>
  10d36f:	83 38 01             	cmp    DWORD PTR [rax],0x1
  10d372:	7e dd                	jle    10d351 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x717e1>
  10d374:	48 8d 3d e5 96 00 01 	lea    rdi,[rip+0x10096e5]        # 1116a60 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x107aef0>
  10d37b:	e8 40 44 08 00       	call   1917c0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xf5c50>
  10d380:	bf ba 00 00 00       	mov    edi,0xba
  10d385:	31 c0                	xor    eax,eax
  10d387:	f3 0f 11 45 c8       	movss  DWORD PTR [rbp-0x38],xmm0
  10d38c:	e8 1f 23 f1 ff       	call   1f6b0 <syscall@plt>
  10d391:	f3 0f 10 45 c8       	movss  xmm0,DWORD PTR [rbp-0x38]
  10d396:	41 55                	push   r13
  10d398:	48 8d 0d 31 d7 0b 00 	lea    rcx,[rip+0xbd731]        # 1caad0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x12ef60>
  10d39f:	f3 0f 59 05 a1 b1 08 	mulss  xmm0,DWORD PTR [rip+0x8b1a1]        # 198548 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfc9d8>
  10d3a6:	00 
  10d3a7:	68 13 0c 00 00       	push   0xc13
  10d3ac:	48 89 c2             	mov    rdx,rax
  10d3af:	48 8d 35 59 89 0d 00 	lea    rsi,[rip+0xd8959]        # 1e5d0f <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x14a19f>
  10d3b6:	4c 8d 0d 83 2b 0c 00 	lea    r9,[rip+0xc2b83]        # 1cff40 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x1343d0>
  10d3bd:	41 b8 13 0c 00 00    	mov    r8d,0xc13
  10d3c3:	b8 01 00 00 00       	mov    eax,0x1
  10d3c8:	48 8d 3d 91 b2 08 00 	lea    rdi,[rip+0x8b291]        # 198660 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfcaf0>
  10d3cf:	f3 0f 5a c0          	cvtss2sd xmm0,xmm0
  10d3d3:	e8 28 6d 02 00       	call   134100 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x98590>
  10d3d8:	59                   	pop    rcx
  10d3d9:	5e                   	pop    rsi
  10d3da:	e9 72 ff ff ff       	jmp    10d351 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x717e1>
  10d3df:	90                   	nop
  10d3e0:	48 8d 3d 79 96 00 01 	lea    rdi,[rip+0x1009679]        # 1116a60 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x107aef0>
  10d3e7:	e8 d4 43 08 00       	call   1917c0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xf5c50>
  10d3ec:	bf ba 00 00 00       	mov    edi,0xba
  10d3f1:	31 c0                	xor    eax,eax
  10d3f3:	f3 0f 11 45 c4       	movss  DWORD PTR [rbp-0x3c],xmm0
  10d3f8:	e8 b3 22 f1 ff       	call   1f6b0 <syscall@plt>
  10d3fd:	f3 0f 10 45 c4       	movss  xmm0,DWORD PTR [rbp-0x3c]
  10d402:	45 89 e1             	mov    r9d,r12d
  10d405:	41 b8 0e 0c 00 00    	mov    r8d,0xc0e
  10d40b:	f3 0f 59 05 35 b1 08 	mulss  xmm0,DWORD PTR [rip+0x8b135]        # 198548 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfc9d8>
  10d412:	00 
  10d413:	48 89 c2             	mov    rdx,rax
  10d416:	48 8d 0d b3 d6 0b 00 	lea    rcx,[rip+0xbd6b3]        # 1caad0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x12ef60>
  10d41d:	b8 01 00 00 00       	mov    eax,0x1
  10d422:	48 8d 35 68 af 08 00 	lea    rsi,[rip+0x8af68]        # 198391 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfc821>
  10d429:	48 8d 3d 90 b4 08 00 	lea    rdi,[rip+0x8b490]        # 1988c0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfcd50>
  10d430:	f3 0f 5a c0          	cvtss2sd xmm0,xmm0
  10d434:	e8 c7 6c 02 00       	call   134100 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x98590>
  10d439:	e9 a0 fe ff ff       	jmp    10d2de <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x7176e>
  10d43e:	66 90                	xchg   ax,ax
  10d440:	48 89 de             	mov    rsi,rbx
  10d443:	4c 89 ef             	mov    rdi,r13
  10d446:	e8 45 fa ff ff       	call   10ce90 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x71320>
  10d44b:	c7 83 bc 52 02 00 01 	mov    DWORD PTR [rbx+0x252bc],0x1
  10d452:	00 00 00 
  10d455:	89 83 c4 52 02 00    	mov    DWORD PTR [rbx+0x252c4],eax
  10d45b:	e9 b1 fe ff ff       	jmp    10d311 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x717a1>
  10d460:	4b 8d 44 6d 00       	lea    rax,[r13+r13*2+0x0]
  10d465:	48 8d 04 c3          	lea    rax,[rbx+rax*8]
  10d469:	44 8b a8 70 52 02 00 	mov    r13d,DWORD PTR [rax+0x25270]
  10d470:	45 85 ed             	test   r13d,r13d
  10d473:	0f 85 d8 fe ff ff    	jne    10d351 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x717e1>
  10d479:	8b 90 64 52 02 00    	mov    edx,DWORD PTR [rax+0x25264]
  10d47f:	41 89 16             	mov    DWORD PTR [r14],edx
  10d482:	8b 98 6c 52 02 00    	mov    ebx,DWORD PTR [rax+0x2526c]
  10d488:	48 8b 45 c8          	mov    rax,QWORD PTR [rbp-0x38]
  10d48c:	89 18                	mov    DWORD PTR [rax],ebx
  10d48e:	48 8d 05 e3 95 00 01 	lea    rax,[rip+0x10095e3]        # 1116a78 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x107af08>
  10d495:	83 38 04             	cmp    DWORD PTR [rax],0x4
  10d498:	0f 8e b3 fe ff ff    	jle    10d351 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x717e1>
  10d49e:	48 8d 3d bb 95 00 01 	lea    rdi,[rip+0x10095bb]        # 1116a60 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x107aef0>
  10d4a5:	45 8b 26             	mov    r12d,DWORD PTR [r14]
  10d4a8:	e8 13 43 08 00       	call   1917c0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xf5c50>
  10d4ad:	bf ba 00 00 00       	mov    edi,0xba
  10d4b2:	31 c0                	xor    eax,eax
  10d4b4:	f3 0f 11 45 c8       	movss  DWORD PTR [rbp-0x38],xmm0
  10d4b9:	e8 f2 21 f1 ff       	call   1f6b0 <syscall@plt>
  10d4be:	f3 0f 10 45 c8       	movss  xmm0,DWORD PTR [rbp-0x38]
  10d4c3:	48 83 ec 08          	sub    rsp,0x8
  10d4c7:	45 89 e1             	mov    r9d,r12d
  10d4ca:	f3 0f 59 05 76 b0 08 	mulss  xmm0,DWORD PTR [rip+0x8b076]        # 198548 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfc9d8>
  10d4d1:	00 
  10d4d2:	53                   	push   rbx
  10d4d3:	48 89 c2             	mov    rdx,rax
  10d4d6:	41 b8 22 0c 00 00    	mov    r8d,0xc22
  10d4dc:	48 8d 0d ed d5 0b 00 	lea    rcx,[rip+0xbd5ed]        # 1caad0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x12ef60>
  10d4e3:	48 8d 35 a7 ae 08 00 	lea    rsi,[rip+0x8aea7]        # 198391 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfc821>
  10d4ea:	b8 01 00 00 00       	mov    eax,0x1
  10d4ef:	48 8d 3d f2 bb 0b 00 	lea    rdi,[rip+0xbbbf2]        # 1c90e8 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x12d578>
  10d4f6:	f3 0f 5a c0          	cvtss2sd xmm0,xmm0
  10d4fa:	e8 01 6c 02 00       	call   134100 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x98590>
  10d4ff:	58                   	pop    rax
  10d500:	5a                   	pop    rdx
  10d501:	e9 4b fe ff ff       	jmp    10d351 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x717e1>
  10d506:	66 2e 0f 1f 84 00 00 	cs nop WORD PTR [rax+rax*1+0x0]
  10d50d:	00 00 00 
