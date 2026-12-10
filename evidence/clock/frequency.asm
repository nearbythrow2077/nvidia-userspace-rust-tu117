
/usr/lib/x86_64-linux-gnu/libnvidia-ml.so.595.99.02:     file format elf64-x86-64


Disassembly of section .text:

00000000001080b0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x6c540>:
  1080b0:	55                   	push   rbp
  1080b1:	31 c0                	xor    eax,eax
  1080b3:	48 89 e5             	mov    rbp,rsp
  1080b6:	41 57                	push   r15
  1080b8:	41 56                	push   r14
  1080ba:	4c 8d bd c0 f9 ff ff 	lea    r15,[rbp-0x640]
  1080c1:	49 89 ce             	mov    r14,rcx
  1080c4:	b9 c1 00 00 00       	mov    ecx,0xc1
  1080c9:	41 55                	push   r13
  1080cb:	41 54                	push   r12
  1080cd:	53                   	push   rbx
  1080ce:	48 89 fb             	mov    rbx,rdi
  1080d1:	4c 89 ff             	mov    rdi,r15
  1080d4:	48 81 ec 38 06 00 00 	sub    rsp,0x638
  1080db:	f3 48 ab             	rep stos QWORD PTR es:[rdi],rax
  1080de:	48 8b be d8 56 02 00 	mov    rdi,QWORD PTR [rsi+0x256d8]
  1080e5:	48 85 ff             	test   rdi,rdi
  1080e8:	0f 84 f2 00 00 00    	je     1081e0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x6c670>
  1080ee:	48 8b 87 70 01 00 00 	mov    rax,QWORD PTR [rdi+0x170]
  1080f5:	48 85 c0             	test   rax,rax
  1080f8:	0f 84 e2 00 00 00    	je     1081e0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x6c670>
  1080fe:	48 8b 40 18          	mov    rax,QWORD PTR [rax+0x18]
  108102:	48 85 c0             	test   rax,rax
  108105:	0f 84 d5 00 00 00    	je     1081e0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x6c670>
  10810b:	49 89 f5             	mov    r13,rsi
  10810e:	48 8d 8d bc f9 ff ff 	lea    rcx,[rbp-0x644]
  108115:	4c 8d 85 b8 f9 ff ff 	lea    r8,[rbp-0x648]
  10811c:	ff d0                	call   rax
  10811e:	41 89 c4             	mov    r12d,eax
  108121:	85 c0                	test   eax,eax
  108123:	0f 85 bd 00 00 00    	jne    1081e6 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x6c676>
  108129:	49 8b bd d8 56 02 00 	mov    rdi,QWORD PTR [r13+0x256d8]
  108130:	48 85 ff             	test   rdi,rdi
  108133:	0f 84 47 01 00 00    	je     108280 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x6c710>
  108139:	48 8b 47 50          	mov    rax,QWORD PTR [rdi+0x50]
  10813d:	48 85 c0             	test   rax,rax
  108140:	0f 84 3a 01 00 00    	je     108280 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x6c710>
  108146:	48 8b 00             	mov    rax,QWORD PTR [rax]
  108149:	48 85 c0             	test   rax,rax
  10814c:	0f 84 2e 01 00 00    	je     108280 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x6c710>
  108152:	48 8d 8d b4 f9 ff ff 	lea    rcx,[rbp-0x64c]
  108159:	ba 80 20 00 00       	mov    edx,0x2080
  10815e:	4c 89 ee             	mov    rsi,r13
  108161:	ff d0                	call   rax
  108163:	41 89 c4             	mov    r12d,eax
  108166:	85 c0                	test   eax,eax
  108168:	0f 85 18 01 00 00    	jne    108286 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x6c716>
  10816e:	48 83 ec 08          	sub    rsp,0x8
  108172:	48 8b 7b 10          	mov    rdi,QWORD PTR [rbx+0x10]
  108176:	b9 04 90 80 20       	mov    ecx,0x20809004
  10817b:	4d 89 f8             	mov    r8,r15
  10817e:	8b 85 bc f9 ff ff    	mov    eax,DWORD PTR [rbp-0x644]
  108184:	8b 95 b4 f9 ff ff    	mov    edx,DWORD PTR [rbp-0x64c]
  10818a:	41 b9 08 06 00 00    	mov    r9d,0x608
  108190:	c7 85 c4 f9 ff ff 01 	mov    DWORD PTR [rbp-0x63c],0x1
  108197:	00 00 00 
  10819a:	c7 85 d8 f9 ff ff 00 	mov    DWORD PTR [rbp-0x628],0x0
  1081a1:	00 00 00 
  1081a4:	89 85 cc f9 ff ff    	mov    DWORD PTR [rbp-0x634],eax
  1081aa:	48 8d 05 4f 86 17 00 	lea    rax,[rip+0x17864f]        # 280800 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x1e4c90>
  1081b1:	8b b0 8c 00 00 00    	mov    esi,DWORD PTR [rax+0x8c]
  1081b7:	6a 00                	push   0x0
  1081b9:	e8 c2 45 f9 ff       	call   9c780 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xc10>
  1081be:	59                   	pop    rcx
  1081bf:	5e                   	pop    rsi
  1081c0:	41 89 c4             	mov    r12d,eax
  1081c3:	83 f8 66             	cmp    eax,0x66
  1081c6:	0f 87 24 01 00 00    	ja     1082f0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x6c780>
  1081cc:	48 8d 0d 25 53 0c 00 	lea    rcx,[rip+0xc5325]        # 1cd4f8 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x131988>
  1081d3:	89 c2                	mov    edx,eax
  1081d5:	48 63 04 91          	movsxd rax,DWORD PTR [rcx+rdx*4]
  1081d9:	48 01 c8             	add    rax,rcx
  1081dc:	ff e0                	jmp    rax
  1081de:	66 90                	xchg   ax,ax
  1081e0:	41 bc 03 00 00 00    	mov    r12d,0x3
  1081e6:	48 8d 05 8b e8 00 01 	lea    rax,[rip+0x100e88b]        # 1116a78 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x107af08>
  1081ed:	83 38 01             	cmp    DWORD PTR [rax],0x1
  1081f0:	7f 16                	jg     108208 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x6c698>
  1081f2:	48 8d 65 d8          	lea    rsp,[rbp-0x28]
  1081f6:	44 89 e0             	mov    eax,r12d
  1081f9:	5b                   	pop    rbx
  1081fa:	41 5c                	pop    r12
  1081fc:	41 5d                	pop    r13
  1081fe:	41 5e                	pop    r14
  108200:	41 5f                	pop    r15
  108202:	5d                   	pop    rbp
  108203:	c3                   	ret
  108204:	0f 1f 40 00          	nop    DWORD PTR [rax+0x0]
  108208:	48 8d 3d 51 e8 00 01 	lea    rdi,[rip+0x100e851]        # 1116a60 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x107aef0>
  10820f:	e8 ac 95 08 00       	call   1917c0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xf5c50>
  108214:	bf ba 00 00 00       	mov    edi,0xba
  108219:	31 c0                	xor    eax,eax
  10821b:	f3 0f 11 85 ac f9 ff 	movss  DWORD PTR [rbp-0x654],xmm0
  108222:	ff 
  108223:	e8 88 74 f1 ff       	call   1f6b0 <syscall@plt>
  108228:	f3 0f 10 85 ac f9 ff 	movss  xmm0,DWORD PTR [rbp-0x654]
  10822f:	ff 
  108230:	41 54                	push   r12
  108232:	4c 8d 0d 37 7d 0c 00 	lea    r9,[rip+0xc7d37]        # 1cff70 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x134400>
  108239:	f3 0f 59 05 07 03 09 	mulss  xmm0,DWORD PTR [rip+0x90307]        # 198548 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfc9d8>
  108240:	00 
  108241:	68 3b 0c 00 00       	push   0xc3b
  108246:	48 89 c2             	mov    rdx,rax
  108249:	41 b8 3b 0c 00 00    	mov    r8d,0xc3b
  10824f:	f3 0f 5a c0          	cvtss2sd xmm0,xmm0
  108253:	48 8d 3d 06 04 09 00 	lea    rdi,[rip+0x90406]        # 198660 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfcaf0>
  10825a:	48 8d 0d 6f 28 0c 00 	lea    rcx,[rip+0xc286f]        # 1caad0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x12ef60>
  108261:	b8 01 00 00 00       	mov    eax,0x1
  108266:	48 8d 35 a2 da 0d 00 	lea    rsi,[rip+0xddaa2]        # 1e5d0f <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x14a19f>
  10826d:	e8 8e be 02 00       	call   134100 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x98590>
  108272:	5f                   	pop    rdi
  108273:	41 58                	pop    r8
  108275:	e9 78 ff ff ff       	jmp    1081f2 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x6c682>
  10827a:	66 0f 1f 44 00 00    	nop    WORD PTR [rax+rax*1+0x0]
  108280:	41 bc 03 00 00 00    	mov    r12d,0x3
  108286:	48 8d 05 eb e7 00 01 	lea    rax,[rip+0x100e7eb]        # 1116a78 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x107af08>
  10828d:	83 38 01             	cmp    DWORD PTR [rax],0x1
  108290:	0f 8e 5c ff ff ff    	jle    1081f2 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x6c682>
  108296:	48 8d 3d c3 e7 00 01 	lea    rdi,[rip+0x100e7c3]        # 1116a60 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x107aef0>
  10829d:	e8 1e 95 08 00       	call   1917c0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xf5c50>
  1082a2:	bf ba 00 00 00       	mov    edi,0xba
  1082a7:	31 c0                	xor    eax,eax
  1082a9:	f3 0f 11 85 ac f9 ff 	movss  DWORD PTR [rbp-0x654],xmm0
  1082b0:	ff 
  1082b1:	e8 fa 73 f1 ff       	call   1f6b0 <syscall@plt>
  1082b6:	f3 0f 10 85 ac f9 ff 	movss  xmm0,DWORD PTR [rbp-0x654]
  1082bd:	ff 
  1082be:	41 54                	push   r12
  1082c0:	4c 8d 0d a9 7c 0c 00 	lea    r9,[rip+0xc7ca9]        # 1cff70 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x134400>
  1082c7:	f3 0f 59 05 79 02 09 	mulss  xmm0,DWORD PTR [rip+0x90279]        # 198548 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfc9d8>
  1082ce:	00 
  1082cf:	68 3e 0c 00 00       	push   0xc3e
  1082d4:	48 89 c2             	mov    rdx,rax
  1082d7:	41 b8 3e 0c 00 00    	mov    r8d,0xc3e
  1082dd:	f3 0f 5a c0          	cvtss2sd xmm0,xmm0
  1082e1:	e9 6d ff ff ff       	jmp    108253 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x6c6e3>
  1082e6:	66 2e 0f 1f 84 00 00 	cs nop WORD PTR [rax+rax*1+0x0]
  1082ed:	00 00 00 
  1082f0:	41 bc e7 03 00 00    	mov    r12d,0x3e7
  1082f6:	e9 f7 fe ff ff       	jmp    1081f2 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x6c682>
  1082fb:	41 bc 02 00 00 00    	mov    r12d,0x2
  108301:	e9 ec fe ff ff       	jmp    1081f2 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x6c682>
  108306:	41 bc 13 00 00 00    	mov    r12d,0x13
  10830c:	e9 e1 fe ff ff       	jmp    1081f2 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x6c682>
  108311:	41 bc 0a 00 00 00    	mov    r12d,0xa
  108317:	e9 d6 fe ff ff       	jmp    1081f2 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x6c682>
  10831c:	41 bc 17 00 00 00    	mov    r12d,0x17
  108322:	e9 cb fe ff ff       	jmp    1081f2 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x6c682>
  108327:	48 8d 05 4a e7 00 01 	lea    rax,[rip+0x100e74a]        # 1116a78 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x107af08>
  10832e:	83 38 04             	cmp    DWORD PTR [rax],0x4
  108331:	7f 7f                	jg     1083b2 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x6c842>
  108333:	8b 85 b8 f9 ff ff    	mov    eax,DWORD PTR [rbp-0x648]
  108339:	8b 95 d0 f9 ff ff    	mov    edx,DWORD PTR [rbp-0x630]
  10833f:	48 b9 c3 f5 28 5c 8f 	movabs rcx,0x28f5c28f5c28f5c3
  108346:	c2 f5 28 
  108349:	48 0f af d0          	imul   rdx,rax
  10834d:	48 c1 ea 02          	shr    rdx,0x2
  108351:	48 89 d0             	mov    rax,rdx
  108354:	48 f7 e1             	mul    rcx
  108357:	48 c1 ea 02          	shr    rdx,0x2
  10835b:	89 d0                	mov    eax,edx
  10835d:	48 69 c0 d3 4d 62 10 	imul   rax,rax,0x10624dd3
  108364:	48 c1 e8 26          	shr    rax,0x26
  108368:	41 89 06             	mov    DWORD PTR [r14],eax
  10836b:	e9 82 fe ff ff       	jmp    1081f2 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x6c682>
  108370:	41 bc 11 00 00 00    	mov    r12d,0x11
  108376:	e9 77 fe ff ff       	jmp    1081f2 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x6c682>
  10837b:	41 bc 04 00 00 00    	mov    r12d,0x4
  108381:	e9 6c fe ff ff       	jmp    1081f2 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x6c682>
  108386:	41 bc 1b 00 00 00    	mov    r12d,0x1b
  10838c:	e9 61 fe ff ff       	jmp    1081f2 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x6c682>
  108391:	41 bc 14 00 00 00    	mov    r12d,0x14
  108397:	e9 56 fe ff ff       	jmp    1081f2 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x6c682>
  10839c:	41 bc 03 00 00 00    	mov    r12d,0x3
  1083a2:	e9 4b fe ff ff       	jmp    1081f2 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x6c682>
  1083a7:	41 bc 10 00 00 00    	mov    r12d,0x10
  1083ad:	e9 40 fe ff ff       	jmp    1081f2 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x6c682>
  1083b2:	48 8d 3d a7 e6 00 01 	lea    rdi,[rip+0x100e6a7]        # 1116a60 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x107aef0>
  1083b9:	44 8b ad d0 f9 ff ff 	mov    r13d,DWORD PTR [rbp-0x630]
  1083c0:	44 8b bd d4 f9 ff ff 	mov    r15d,DWORD PTR [rbp-0x62c]
  1083c7:	8b 9d dc f9 ff ff    	mov    ebx,DWORD PTR [rbp-0x624]
  1083cd:	e8 ee 93 08 00       	call   1917c0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xf5c50>
  1083d2:	bf ba 00 00 00       	mov    edi,0xba
  1083d7:	31 c0                	xor    eax,eax
  1083d9:	f3 0f 11 85 ac f9 ff 	movss  DWORD PTR [rbp-0x654],xmm0
  1083e0:	ff 
  1083e1:	e8 ca 72 f1 ff       	call   1f6b0 <syscall@plt>
  1083e6:	41 57                	push   r15
  1083e8:	41 89 d9             	mov    r9d,ebx
  1083eb:	41 b8 4a 0c 00 00    	mov    r8d,0xc4a
  1083f1:	f3 0f 10 85 ac f9 ff 	movss  xmm0,DWORD PTR [rbp-0x654]
  1083f8:	ff 
  1083f9:	41 55                	push   r13
  1083fb:	48 89 c2             	mov    rdx,rax
  1083fe:	48 8d 0d cb 26 0c 00 	lea    rcx,[rip+0xc26cb]        # 1caad0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x12ef60>
  108405:	f3 0f 59 05 3b 01 09 	mulss  xmm0,DWORD PTR [rip+0x9013b]        # 198548 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfc9d8>
  10840c:	00 
  10840d:	48 8d 35 7d ff 08 00 	lea    rsi,[rip+0x8ff7d]        # 198391 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfc821>
  108414:	b8 01 00 00 00       	mov    eax,0x1
  108419:	48 8d 3d e8 59 0a 00 	lea    rdi,[rip+0xa59e8]        # 1ade08 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x112298>
  108420:	f3 0f 5a c0          	cvtss2sd xmm0,xmm0
  108424:	e8 d7 bc 02 00       	call   134100 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x98590>
  108429:	58                   	pop    rax
  10842a:	5a                   	pop    rdx
  10842b:	e9 03 ff ff ff       	jmp    108333 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x6c7c3>
