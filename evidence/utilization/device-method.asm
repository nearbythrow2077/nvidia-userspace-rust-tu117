
/usr/lib/x86_64-linux-gnu/libnvidia-ml.so.595.99.02:     file format elf64-x86-64


Disassembly of section .text:

00000000000bcfe0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x21470>:
   bcfe0:	55                   	push   rbp
   bcfe1:	48 89 e5             	mov    rbp,rsp
   bcfe4:	41 55                	push   r13
   bcfe6:	49 89 d5             	mov    r13,rdx
   bcfe9:	41 54                	push   r12
   bcfeb:	49 89 f4             	mov    r12,rsi
   bcfee:	53                   	push   rbx
   bcfef:	48 83 ec 28          	sub    rsp,0x28
   bcff3:	80 3e 01             	cmp    BYTE PTR [rsi],0x1
   bcff6:	0f 84 34 01 00 00    	je     bd130 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x215c0>
   bcffc:	48 8d 05 65 26 17 00 	lea    rax,[rip+0x172665]        # 22f668 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x193af8>
   bd003:	48 89 fb             	mov    rbx,rdi
   bd006:	8b 30                	mov    esi,DWORD PTR [rax]
   bd008:	85 f6                	test   esi,esi
   bd00a:	74 7c                	je     bd088 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x21518>
   bd00c:	48 8d 75 dc          	lea    rsi,[rbp-0x24]
   bd010:	ba 0a 00 00 00       	mov    edx,0xa
   bd015:	4c 89 e7             	mov    rdi,r12
   bd018:	c7 45 dc 00 00 00 00 	mov    DWORD PTR [rbp-0x24],0x0
   bd01f:	e8 3c db ff ff       	call   bab60 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x1eff0>
   bd024:	85 c0                	test   eax,eax
   bd026:	75 60                	jne    bd088 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x21518>
   bd028:	8b 4d dc             	mov    ecx,DWORD PTR [rbp-0x24]
   bd02b:	85 c9                	test   ecx,ecx
   bd02d:	74 59                	je     bd088 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x21518>
   bd02f:	41 80 3c 24 01       	cmp    BYTE PTR [r12],0x1
   bd034:	74 08                	je     bd03e <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x214ce>
   bd036:	49 83 7c 24 20 00    	cmp    QWORD PTR [r12+0x20],0x0
   bd03c:	74 4a                	je     bd088 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x21518>
   bd03e:	49 8b bc 24 d8 56 02 	mov    rdi,QWORD PTR [r12+0x256d8]
   bd045:	00 
   bd046:	c6 45 db 00          	mov    BYTE PTR [rbp-0x25],0x0
   bd04a:	48 85 ff             	test   rdi,rdi
   bd04d:	0f 84 2d 01 00 00    	je     bd180 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x21610>
   bd053:	48 8b 47 38          	mov    rax,QWORD PTR [rdi+0x38]
   bd057:	48 85 c0             	test   rax,rax
   bd05a:	0f 84 20 01 00 00    	je     bd180 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x21610>
   bd060:	48 8b 80 80 00 00 00 	mov    rax,QWORD PTR [rax+0x80]
   bd067:	48 85 c0             	test   rax,rax
   bd06a:	0f 84 10 01 00 00    	je     bd180 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x21610>
   bd070:	48 8d 55 db          	lea    rdx,[rbp-0x25]
   bd074:	4c 89 e6             	mov    rsi,r12
   bd077:	ff d0                	call   rax
   bd079:	80 7d db 00          	cmp    BYTE PTR [rbp-0x25],0x0
   bd07d:	0f 84 f1 00 00 00    	je     bd174 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x21604>
   bd083:	0f 1f 44 00 00       	nop    DWORD PTR [rax+rax*1+0x0]
   bd088:	48 8b 7b 10          	mov    rdi,QWORD PTR [rbx+0x10]
   bd08c:	4c 89 e6             	mov    rsi,r12
   bd08f:	4c 89 ea             	mov    rdx,r13
   bd092:	e8 99 f9 ff ff       	call   bca30 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x20ec0>
   bd097:	41 89 c4             	mov    r12d,eax
   bd09a:	85 c0                	test   eax,eax
   bd09c:	75 12                	jne    bd0b0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x21540>
   bd09e:	45 31 e4             	xor    r12d,r12d
   bd0a1:	48 8d 65 e8          	lea    rsp,[rbp-0x18]
   bd0a5:	44 89 e0             	mov    eax,r12d
   bd0a8:	5b                   	pop    rbx
   bd0a9:	41 5c                	pop    r12
   bd0ab:	41 5d                	pop    r13
   bd0ad:	5d                   	pop    rbp
   bd0ae:	c3                   	ret
   bd0af:	90                   	nop
   bd0b0:	48 8d 05 c1 99 05 01 	lea    rax,[rip+0x10599c1]        # 1116a78 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x107af08>
   bd0b7:	83 38 01             	cmp    DWORD PTR [rax],0x1
   bd0ba:	7e e5                	jle    bd0a1 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x21531>
   bd0bc:	48 8d 3d 9d 99 05 01 	lea    rdi,[rip+0x105999d]        # 1116a60 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x107aef0>
   bd0c3:	e8 f8 46 0d 00       	call   1917c0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xf5c50>
   bd0c8:	bf ba 00 00 00       	mov    edi,0xba
   bd0cd:	31 c0                	xor    eax,eax
   bd0cf:	f3 0f 11 45 cc       	movss  DWORD PTR [rbp-0x34],xmm0
   bd0d4:	e8 d7 25 f6 ff       	call   1f6b0 <syscall@plt>
   bd0d9:	f3 0f 10 45 cc       	movss  xmm0,DWORD PTR [rbp-0x34]
   bd0de:	41 54                	push   r12
   bd0e0:	4c 8d 0d 99 88 0f 00 	lea    r9,[rip+0xf8899]        # 1b5980 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x119e10>
   bd0e7:	f3 0f 59 05 59 b4 0d 	mulss  xmm0,DWORD PTR [rip+0xdb459]        # 198548 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfc9d8>
   bd0ee:	00 
   bd0ef:	68 ae 00 00 00       	push   0xae
   bd0f4:	48 89 c2             	mov    rdx,rax
   bd0f7:	41 b8 ae 00 00 00    	mov    r8d,0xae
   bd0fd:	48 8d 0d cc 7f 0f 00 	lea    rcx,[rip+0xf7fcc]        # 1b50d0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x119560>
   bd104:	48 8d 35 04 8c 12 00 	lea    rsi,[rip+0x128c04]        # 1e5d0f <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x14a19f>
   bd10b:	b8 01 00 00 00       	mov    eax,0x1
   bd110:	48 8d 3d 49 b5 0d 00 	lea    rdi,[rip+0xdb549]        # 198660 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfcaf0>
   bd117:	f3 0f 5a c0          	cvtss2sd xmm0,xmm0
   bd11b:	e8 e0 6f 07 00       	call   134100 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x98590>
   bd120:	58                   	pop    rax
   bd121:	5a                   	pop    rdx
   bd122:	48 8d 65 e8          	lea    rsp,[rbp-0x18]
   bd126:	44 89 e0             	mov    eax,r12d
   bd129:	5b                   	pop    rbx
   bd12a:	41 5c                	pop    r12
   bd12c:	41 5d                	pop    r13
   bd12e:	5d                   	pop    rbp
   bd12f:	c3                   	ret
   bd130:	48 8b be d8 56 02 00 	mov    rdi,QWORD PTR [rsi+0x256d8]
   bd137:	48 85 ff             	test   rdi,rdi
   bd13a:	74 24                	je     bd160 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x215f0>
   bd13c:	48 8b 87 88 01 00 00 	mov    rax,QWORD PTR [rdi+0x188]
   bd143:	48 85 c0             	test   rax,rax
   bd146:	74 18                	je     bd160 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x215f0>
   bd148:	48 8b 40 28          	mov    rax,QWORD PTR [rax+0x28]
   bd14c:	48 85 c0             	test   rax,rax
   bd14f:	74 0f                	je     bd160 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x215f0>
   bd151:	48 8d 65 e8          	lea    rsp,[rbp-0x18]
   bd155:	5b                   	pop    rbx
   bd156:	41 5c                	pop    r12
   bd158:	41 5d                	pop    r13
   bd15a:	5d                   	pop    rbp
   bd15b:	ff e0                	jmp    rax
   bd15d:	0f 1f 00             	nop    DWORD PTR [rax]
   bd160:	48 8d 65 e8          	lea    rsp,[rbp-0x18]
   bd164:	41 bc 03 00 00 00    	mov    r12d,0x3
   bd16a:	5b                   	pop    rbx
   bd16b:	44 89 e0             	mov    eax,r12d
   bd16e:	41 5c                	pop    r12
   bd170:	41 5d                	pop    r13
   bd172:	5d                   	pop    rbp
   bd173:	c3                   	ret
   bd174:	49 8b bc 24 d8 56 02 	mov    rdi,QWORD PTR [r12+0x256d8]
   bd17b:	00 
   bd17c:	0f 1f 40 00          	nop    DWORD PTR [rax+0x0]
   bd180:	c6 45 db 00          	mov    BYTE PTR [rbp-0x25],0x0
   bd184:	48 85 ff             	test   rdi,rdi
   bd187:	0f 84 fb fe ff ff    	je     bd088 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x21518>
   bd18d:	48 8b 47 38          	mov    rax,QWORD PTR [rdi+0x38]
   bd191:	48 85 c0             	test   rax,rax
   bd194:	74 2a                	je     bd1c0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x21650>
   bd196:	48 8b 80 88 00 00 00 	mov    rax,QWORD PTR [rax+0x88]
   bd19d:	48 85 c0             	test   rax,rax
   bd1a0:	74 1e                	je     bd1c0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x21650>
   bd1a2:	48 8d 55 db          	lea    rdx,[rbp-0x25]
   bd1a6:	4c 89 e6             	mov    rsi,r12
   bd1a9:	ff d0                	call   rax
   bd1ab:	80 7d db 00          	cmp    BYTE PTR [rbp-0x25],0x0
   bd1af:	0f 85 d3 fe ff ff    	jne    bd088 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x21518>
   bd1b5:	49 8b bc 24 d8 56 02 	mov    rdi,QWORD PTR [r12+0x256d8]
   bd1bc:	00 
   bd1bd:	0f 1f 00             	nop    DWORD PTR [rax]
   bd1c0:	48 85 ff             	test   rdi,rdi
   bd1c3:	0f 84 bf fe ff ff    	je     bd088 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x21518>
   bd1c9:	48 8b 87 20 01 00 00 	mov    rax,QWORD PTR [rdi+0x120]
   bd1d0:	48 85 c0             	test   rax,rax
   bd1d3:	0f 84 af fe ff ff    	je     bd088 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x21518>
   bd1d9:	48 8b 40 10          	mov    rax,QWORD PTR [rax+0x10]
   bd1dd:	48 85 c0             	test   rax,rax
   bd1e0:	0f 84 a2 fe ff ff    	je     bd088 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x21518>
   bd1e6:	4c 89 ea             	mov    rdx,r13
   bd1e9:	4c 89 e6             	mov    rsi,r12
   bd1ec:	ff d0                	call   rax
   bd1ee:	85 c0                	test   eax,eax
   bd1f0:	0f 85 92 fe ff ff    	jne    bd088 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x21518>
   bd1f6:	e9 a3 fe ff ff       	jmp    bd09e <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x2152e>
   bd1fb:	0f 1f 44 00 00       	nop    DWORD PTR [rax+rax*1+0x0]
   bd200:	55                   	push   rbp
   bd201:	48 89 e5             	mov    rbp,rsp
   bd204:	41 57                	push   r15
   bd206:	49 89 ff             	mov    r15,rdi
   bd209:	41 56                	push   r14
   bd20b:	49 89 d6             	mov    r14,rdx
   bd20e:	41 55                	push   r13
   bd210:	41 54                	push   r12
   bd212:	49 89 f4             	mov    r12,rsi
   bd215:	53                   	push   rbx
   bd216:	4c 89 c3             	mov    rbx,r8
   bd219:	48 83 ec 28          	sub    rsp,0x28
   bd21d:	48 8d 05 44 24 17 00 	lea    rax,[rip+0x172444]        # 22f668 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x193af8>
   bd224:	48 89 4d b0          	mov    QWORD PTR [rbp-0x50],rcx
   bd228:	44 8b 10             	mov    r10d,DWORD PTR [rax]
   bd22b:	45 85 d2             	test   r10d,r10d
   bd22e:	0f 84 84 00 00 00    	je     bd2b8 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x21748>
   bd234:	48 8d 75 cc          	lea    rsi,[rbp-0x34]
   bd238:	ba 0a 00 00 00       	mov    edx,0xa
   bd23d:	4c 89 e7             	mov    rdi,r12
   bd240:	c7 45 cc 00 00 00 00 	mov    DWORD PTR [rbp-0x34],0x0
   bd247:	e8 14 d9 ff ff       	call   bab60 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x1eff0>
   bd24c:	85 c0                	test   eax,eax
   bd24e:	75 68                	jne    bd2b8 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x21748>
   bd250:	44 8b 4d cc          	mov    r9d,DWORD PTR [rbp-0x34]
   bd254:	45 85 c9             	test   r9d,r9d
   bd257:	74 5f                	je     bd2b8 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x21748>
   bd259:	4d 85 e4             	test   r12,r12
   bd25c:	74 0f                	je     bd26d <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x216fd>
   bd25e:	41 80 3c 24 01       	cmp    BYTE PTR [r12],0x1
   bd263:	74 08                	je     bd26d <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x216fd>
   bd265:	49 83 7c 24 20 00    	cmp    QWORD PTR [r12+0x20],0x0
   bd26b:	74 4b                	je     bd2b8 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x21748>
   bd26d:	49 8b bc 24 d8 56 02 	mov    rdi,QWORD PTR [r12+0x256d8]
   bd274:	00 
   bd275:	c6 45 cb 00          	mov    BYTE PTR [rbp-0x35],0x0
   bd279:	48 85 ff             	test   rdi,rdi
   bd27c:	0f 84 86 01 00 00    	je     bd408 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x21898>
   bd282:	48 8b 47 38          	mov    rax,QWORD PTR [rdi+0x38]
   bd286:	48 85 c0             	test   rax,rax
   bd289:	0f 84 79 01 00 00    	je     bd408 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x21898>
   bd28f:	48 8b 80 80 00 00 00 	mov    rax,QWORD PTR [rax+0x80]
   bd296:	48 85 c0             	test   rax,rax
   bd299:	0f 84 69 01 00 00    	je     bd408 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x21898>
   bd29f:	48 8d 55 cb          	lea    rdx,[rbp-0x35]
   bd2a3:	4c 89 e6             	mov    rsi,r12
   bd2a6:	ff d0                	call   rax
   bd2a8:	80 7d cb 00          	cmp    BYTE PTR [rbp-0x35],0x0
   bd2ac:	0f 84 49 01 00 00    	je     bd3fb <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x2188b>
   bd2b2:	66 0f 1f 44 00 00    	nop    WORD PTR [rax+rax*1+0x0]
   bd2b8:	49 8b bc 24 d8 56 02 	mov    rdi,QWORD PTR [r12+0x256d8]
   bd2bf:	00 
   bd2c0:	4d 8b 57 10          	mov    r10,QWORD PTR [r15+0x10]
   bd2c4:	48 85 ff             	test   rdi,rdi
   bd2c7:	0f 84 13 01 00 00    	je     bd3e0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x21870>
   bd2cd:	48 8b 47 50          	mov    rax,QWORD PTR [rdi+0x50]
   bd2d1:	4c 89 55 b8          	mov    QWORD PTR [rbp-0x48],r10
   bd2d5:	48 85 c0             	test   rax,rax
   bd2d8:	0f 84 02 01 00 00    	je     bd3e0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x21870>
   bd2de:	48 8b 00             	mov    rax,QWORD PTR [rax]
   bd2e1:	48 85 c0             	test   rax,rax
   bd2e4:	0f 84 f6 00 00 00    	je     bd3e0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x21870>
   bd2ea:	48 8d 4d cc          	lea    rcx,[rbp-0x34]
   bd2ee:	ba 80 20 00 00       	mov    edx,0x2080
   bd2f3:	4c 89 e6             	mov    rsi,r12
   bd2f6:	ff d0                	call   rax
   bd2f8:	4c 8b 55 b8          	mov    r10,QWORD PTR [rbp-0x48]
   bd2fc:	85 c0                	test   eax,eax
   bd2fe:	41 89 c5             	mov    r13d,eax
   bd301:	0f 84 89 00 00 00    	je     bd390 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x21820>
   bd307:	48 8d 05 6a 97 05 01 	lea    rax,[rip+0x105976a]        # 1116a78 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x107af08>
   bd30e:	83 38 01             	cmp    DWORD PTR [rax],0x1
   bd311:	7f 15                	jg     bd328 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x217b8>
   bd313:	48 8d 65 d8          	lea    rsp,[rbp-0x28]
   bd317:	44 89 e8             	mov    eax,r13d
   bd31a:	5b                   	pop    rbx
   bd31b:	41 5c                	pop    r12
   bd31d:	41 5d                	pop    r13
   bd31f:	41 5e                	pop    r14
   bd321:	41 5f                	pop    r15
   bd323:	5d                   	pop    rbp
   bd324:	c3                   	ret
   bd325:	0f 1f 00             	nop    DWORD PTR [rax]
   bd328:	48 8d 3d 31 97 05 01 	lea    rdi,[rip+0x1059731]        # 1116a60 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x107aef0>
   bd32f:	e8 8c 44 0d 00       	call   1917c0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xf5c50>
   bd334:	bf ba 00 00 00       	mov    edi,0xba
   bd339:	31 c0                	xor    eax,eax
   bd33b:	f3 0f 11 45 b8       	movss  DWORD PTR [rbp-0x48],xmm0
   bd340:	e8 6b 23 f6 ff       	call   1f6b0 <syscall@plt>
   bd345:	f3 0f 10 45 b8       	movss  xmm0,DWORD PTR [rbp-0x48]
   bd34a:	41 55                	push   r13
   bd34c:	41 b8 1a 00 00 00    	mov    r8d,0x1a
   bd352:	f3 0f 59 05 ee b1 0d 	mulss  xmm0,DWORD PTR [rip+0xdb1ee]        # 198548 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfc9d8>
   bd359:	00 
   bd35a:	6a 1a                	push   0x1a
   bd35c:	48 89 c2             	mov    rdx,rax
   bd35f:	48 8d 3d fa b2 0d 00 	lea    rdi,[rip+0xdb2fa]        # 198660 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfcaf0>
   bd366:	4c 8d 0d 73 87 0f 00 	lea    r9,[rip+0xf8773]        # 1b5ae0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x119f70>
   bd36d:	48 8d 0d 5c 7d 0f 00 	lea    rcx,[rip+0xf7d5c]        # 1b50d0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x119560>
   bd374:	b8 01 00 00 00       	mov    eax,0x1
   bd379:	48 8d 35 8f 89 12 00 	lea    rsi,[rip+0x12898f]        # 1e5d0f <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x14a19f>
   bd380:	f3 0f 5a c0          	cvtss2sd xmm0,xmm0
   bd384:	e8 77 6d 07 00       	call   134100 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x98590>
   bd389:	5f                   	pop    rdi
   bd38a:	41 58                	pop    r8
   bd38c:	eb 85                	jmp    bd313 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x217a3>
   bd38e:	66 90                	xchg   ax,ax
   bd390:	48 8d 05 69 34 1c 00 	lea    rax,[rip+0x1c3469]        # 280800 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x1e4c90>
   bd397:	8b 55 cc             	mov    edx,DWORD PTR [rbp-0x34]
   bd39a:	49 89 d8             	mov    r8,rbx
   bd39d:	4c 89 d7             	mov    rdi,r10
   bd3a0:	48 83 ec 08          	sub    rsp,0x8
   bd3a4:	b9 87 20 80 20       	mov    ecx,0x20802087
   bd3a9:	41 b9 0c 00 00 00    	mov    r9d,0xc
   bd3af:	8b b0 8c 00 00 00    	mov    esi,DWORD PTR [rax+0x8c]
   bd3b5:	6a 00                	push   0x0
   bd3b7:	e8 c4 f3 fd ff       	call   9c780 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xc10>
   bd3bc:	59                   	pop    rcx
   bd3bd:	5e                   	pop    rsi
   bd3be:	41 89 c5             	mov    r13d,eax
   bd3c1:	83 f8 66             	cmp    eax,0x66
   bd3c4:	0f 87 ce 00 00 00    	ja     bd498 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x21928>
   bd3ca:	48 8d 0d eb 83 0f 00 	lea    rcx,[rip+0xf83eb]        # 1b57bc <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x119c4c>
   bd3d1:	89 c2                	mov    edx,eax
   bd3d3:	48 63 04 91          	movsxd rax,DWORD PTR [rcx+rdx*4]
   bd3d7:	48 01 c8             	add    rax,rcx
   bd3da:	ff e0                	jmp    rax
   bd3dc:	0f 1f 40 00          	nop    DWORD PTR [rax+0x0]
   bd3e0:	48 8d 05 91 96 05 01 	lea    rax,[rip+0x1059691]        # 1116a78 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x107af08>
   bd3e7:	41 bd 03 00 00 00    	mov    r13d,0x3
   bd3ed:	83 38 01             	cmp    DWORD PTR [rax],0x1
   bd3f0:	0f 8e 1d ff ff ff    	jle    bd313 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x217a3>
   bd3f6:	e9 2d ff ff ff       	jmp    bd328 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x217b8>
   bd3fb:	49 8b bc 24 d8 56 02 	mov    rdi,QWORD PTR [r12+0x256d8]
   bd402:	00 
   bd403:	0f 1f 44 00 00       	nop    DWORD PTR [rax+rax*1+0x0]
   bd408:	c6 45 cb 00          	mov    BYTE PTR [rbp-0x35],0x0
   bd40c:	48 85 ff             	test   rdi,rdi
   bd40f:	74 cf                	je     bd3e0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x21870>
   bd411:	48 8b 47 38          	mov    rax,QWORD PTR [rdi+0x38]
   bd415:	48 85 c0             	test   rax,rax
   bd418:	74 2e                	je     bd448 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x218d8>
   bd41a:	48 8b 80 88 00 00 00 	mov    rax,QWORD PTR [rax+0x88]
   bd421:	48 85 c0             	test   rax,rax
   bd424:	74 22                	je     bd448 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x218d8>
   bd426:	48 8d 55 cb          	lea    rdx,[rbp-0x35]
   bd42a:	4c 89 e6             	mov    rsi,r12
   bd42d:	ff d0                	call   rax
   bd42f:	80 7d cb 00          	cmp    BYTE PTR [rbp-0x35],0x0
   bd433:	0f 85 7f fe ff ff    	jne    bd2b8 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x21748>
   bd439:	49 8b bc 24 d8 56 02 	mov    rdi,QWORD PTR [r12+0x256d8]
   bd440:	00 
   bd441:	0f 1f 80 00 00 00 00 	nop    DWORD PTR [rax+0x0]
   bd448:	48 85 ff             	test   rdi,rdi
   bd44b:	74 93                	je     bd3e0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x21870>
   bd44d:	48 8b 87 20 01 00 00 	mov    rax,QWORD PTR [rdi+0x120]
   bd454:	48 85 c0             	test   rax,rax
   bd457:	74 2f                	je     bd488 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x21918>
   bd459:	48 8b 40 70          	mov    rax,QWORD PTR [rax+0x70]
   bd45d:	48 85 c0             	test   rax,rax
   bd460:	74 26                	je     bd488 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x21918>
   bd462:	0f b6 13             	movzx  edx,BYTE PTR [rbx]
   bd465:	4c 8b 45 b0          	mov    r8,QWORD PTR [rbp-0x50]
   bd469:	4c 89 f1             	mov    rcx,r14
   bd46c:	4c 89 e6             	mov    rsi,r12
   bd46f:	ff d0                	call   rax
   bd471:	41 89 c5             	mov    r13d,eax
   bd474:	85 c0                	test   eax,eax
   bd476:	0f 85 3c fe ff ff    	jne    bd2b8 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x21748>
   bd47c:	e9 92 fe ff ff       	jmp    bd313 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x217a3>
   bd481:	0f 1f 80 00 00 00 00 	nop    DWORD PTR [rax+0x0]
   bd488:	4d 8b 57 10          	mov    r10,QWORD PTR [r15+0x10]
   bd48c:	e9 3c fe ff ff       	jmp    bd2cd <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x2175d>
   bd491:	0f 1f 80 00 00 00 00 	nop    DWORD PTR [rax+0x0]
   bd498:	41 bd e7 03 00 00    	mov    r13d,0x3e7
   bd49e:	e9 70 fe ff ff       	jmp    bd313 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x217a3>
   bd4a3:	41 bd 02 00 00 00    	mov    r13d,0x2
   bd4a9:	e9 65 fe ff ff       	jmp    bd313 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x217a3>
   bd4ae:	41 bd 13 00 00 00    	mov    r13d,0x13
   bd4b4:	e9 5a fe ff ff       	jmp    bd313 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x217a3>
   bd4b9:	41 bd 0a 00 00 00    	mov    r13d,0xa
   bd4bf:	e9 4f fe ff ff       	jmp    bd313 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x217a3>
   bd4c4:	8b 43 04             	mov    eax,DWORD PTR [rbx+0x4]
   bd4c7:	41 89 06             	mov    DWORD PTR [r14],eax
   bd4ca:	48 8b 45 b0          	mov    rax,QWORD PTR [rbp-0x50]
   bd4ce:	44 8b 63 08          	mov    r12d,DWORD PTR [rbx+0x8]
   bd4d2:	44 89 20             	mov    DWORD PTR [rax],r12d
   bd4d5:	45 8b 36             	mov    r14d,DWORD PTR [r14]
   bd4d8:	45 85 e4             	test   r12d,r12d
   bd4db:	74 0a                	je     bd4e7 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x21977>
   bd4dd:	41 83 fe 64          	cmp    r14d,0x64
   bd4e1:	0f 86 2c fe ff ff    	jbe    bd313 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x217a3>
   bd4e7:	48 8d 05 8a 95 05 01 	lea    rax,[rip+0x105958a]        # 1116a78 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x107af08>
   bd4ee:	41 bd e7 03 00 00    	mov    r13d,0x3e7
   bd4f4:	83 38 01             	cmp    DWORD PTR [rax],0x1
   bd4f7:	0f 8e 16 fe ff ff    	jle    bd313 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x217a3>
   bd4fd:	48 8d 3d 5c 95 05 01 	lea    rdi,[rip+0x105955c]        # 1116a60 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x107aef0>
   bd504:	8b 1b                	mov    ebx,DWORD PTR [rbx]
   bd506:	e8 b5 42 0d 00       	call   1917c0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xf5c50>
   bd50b:	bf ba 00 00 00       	mov    edi,0xba
   bd510:	31 c0                	xor    eax,eax
   bd512:	f3 0f 11 45 b8       	movss  DWORD PTR [rbp-0x48],xmm0
   bd517:	e8 94 21 f6 ff       	call   1f6b0 <syscall@plt>
   bd51c:	f3 0f 10 45 b8       	movss  xmm0,DWORD PTR [rbp-0x48]
   bd521:	41 54                	push   r12
   bd523:	41 89 d9             	mov    r9d,ebx
   bd526:	f3 0f 59 05 1a b0 0d 	mulss  xmm0,DWORD PTR [rip+0xdb01a]        # 198548 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfc9d8>
   bd52d:	00 
   bd52e:	41 56                	push   r14
   bd530:	48 89 c2             	mov    rdx,rax
   bd533:	41 b8 24 00 00 00    	mov    r8d,0x24
   bd539:	48 8d 0d 90 7b 0f 00 	lea    rcx,[rip+0xf7b90]        # 1b50d0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x119560>
   bd540:	48 8d 35 c8 87 12 00 	lea    rsi,[rip+0x1287c8]        # 1e5d0f <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x14a19f>
   bd547:	b8 01 00 00 00       	mov    eax,0x1
   bd54c:	48 8d 3d 3d 82 0f 00 	lea    rdi,[rip+0xf823d]        # 1b5790 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x119c20>
   bd553:	f3 0f 5a c0          	cvtss2sd xmm0,xmm0
   bd557:	e8 a4 6b 07 00       	call   134100 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x98590>
   bd55c:	58                   	pop    rax
   bd55d:	5a                   	pop    rdx
   bd55e:	e9 b0 fd ff ff       	jmp    bd313 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x217a3>
   bd563:	41 bd 04 00 00 00    	mov    r13d,0x4
   bd569:	e9 a5 fd ff ff       	jmp    bd313 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x217a3>
   bd56e:	41 bd 17 00 00 00    	mov    r13d,0x17
   bd574:	e9 9a fd ff ff       	jmp    bd313 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x217a3>
   bd579:	41 bd 11 00 00 00    	mov    r13d,0x11
   bd57f:	e9 8f fd ff ff       	jmp    bd313 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x217a3>
   bd584:	41 bd 1b 00 00 00    	mov    r13d,0x1b
   bd58a:	e9 84 fd ff ff       	jmp    bd313 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x217a3>
   bd58f:	41 bd 14 00 00 00    	mov    r13d,0x14
   bd595:	e9 79 fd ff ff       	jmp    bd313 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x217a3>
   bd59a:	41 bd 03 00 00 00    	mov    r13d,0x3
   bd5a0:	e9 6e fd ff ff       	jmp    bd313 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x217a3>
   bd5a5:	41 bd 10 00 00 00    	mov    r13d,0x10
   bd5ab:	e9 63 fd ff ff       	jmp    bd313 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x217a3>
   bd5b0:	55                   	push   rbp
   bd5b1:	48 89 e5             	mov    rbp,rsp
   bd5b4:	48 83 ec 10          	sub    rsp,0x10
   bd5b8:	4c 8d 45 f4          	lea    r8,[rbp-0xc]
   bd5bc:	48 c7 45 f8 00 00 00 	mov    QWORD PTR [rbp-0x8],0x0
   bd5c3:	00 
   bd5c4:	c7 45 f4 01 00 00 00 	mov    DWORD PTR [rbp-0xc],0x1
   bd5cb:	e8 30 fc ff ff       	call   bd200 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x21690>
   bd5d0:	c9                   	leave
   bd5d1:	c3                   	ret
   bd5d2:	66 2e 0f 1f 84 00 00 	cs nop WORD PTR [rax+rax*1+0x0]
   bd5d9:	00 00 00 
   bd5dc:	0f 1f 40 00          	nop    DWORD PTR [rax+0x0]
   bd5e0:	55                   	push   rbp
   bd5e1:	48 89 e5             	mov    rbp,rsp
   bd5e4:	48 83 ec 10          	sub    rsp,0x10
   bd5e8:	4c 8d 45 f4          	lea    r8,[rbp-0xc]
   bd5ec:	48 c7 45 f8 00 00 00 	mov    QWORD PTR [rbp-0x8],0x0
   bd5f3:	00 
   bd5f4:	c7 45 f4 02 00 00 00 	mov    DWORD PTR [rbp-0xc],0x2
   bd5fb:	e8 00 fc ff ff       	call   bd200 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x21690>
