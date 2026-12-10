
/usr/lib/x86_64-linux-gnu/libnvidia-ml.so.595.99.02:     file format elf64-x86-64


Disassembly of section .text:

000000000013d7e0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xa1c70>:
  13d7e0:	55                   	push   rbp
  13d7e1:	48 89 e5             	mov    rbp,rsp
  13d7e4:	41 57                	push   r15
  13d7e6:	41 89 ff             	mov    r15d,edi
  13d7e9:	31 ff                	xor    edi,edi
  13d7eb:	41 56                	push   r14
  13d7ed:	41 89 f6             	mov    r14d,esi
  13d7f0:	41 55                	push   r13
  13d7f2:	49 89 d5             	mov    r13,rdx
  13d7f5:	41 54                	push   r12
  13d7f7:	49 89 cc             	mov    r12,rcx
  13d7fa:	53                   	push   rbx
  13d7fb:	4c 89 c3             	mov    rbx,r8
  13d7fe:	48 83 ec 38          	sub    rsp,0x38
  13d802:	4c 89 4d b8          	mov    QWORD PTR [rbp-0x48],r9
  13d806:	e8 15 1f ee ff       	call   1f720 <time@plt>
  13d80b:	66 0f ef c0          	pxor   xmm0,xmm0
  13d80f:	48 89 45 b0          	mov    QWORD PTR [rbp-0x50],rax
  13d813:	48 8d 45 c0          	lea    rax,[rbp-0x40]
  13d817:	48 89 45 a8          	mov    QWORD PTR [rbp-0x58],rax
  13d81b:	0f 11 45 c0          	movups XMMWORD PTR [rbp-0x40],xmm0
  13d81f:	eb 22                	jmp    13d843 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xa1cd3>
  13d821:	0f 1f 80 00 00 00 00 	nop    DWORD PTR [rax+0x0]
  13d828:	48 c7 45 c8 00 e1 f5 	mov    QWORD PTR [rbp-0x38],0x5f5e100
  13d82f:	05 
  13d830:	48 c7 45 c0 00 00 00 	mov    QWORD PTR [rbp-0x40],0x0
  13d837:	00 
  13d838:	48 8b 7d a8          	mov    rdi,QWORD PTR [rbp-0x58]
  13d83c:	31 f6                	xor    esi,esi
  13d83e:	e8 cd 1b ee ff       	call   1f410 <nanosleep@plt>
  13d843:	49 89 d8             	mov    r8,rbx
  13d846:	4c 89 e1             	mov    rcx,r12
  13d849:	4c 89 ea             	mov    rdx,r13
  13d84c:	44 89 f6             	mov    esi,r14d
  13d84f:	44 89 ff             	mov    edi,r15d
  13d852:	e8 89 e7 ff ff       	call   13bfe0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xa0470>
  13d857:	85 c0                	test   eax,eax
  13d859:	78 55                	js     13d8b0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xa1d40>
  13d85b:	48 8b 45 b8          	mov    rax,QWORD PTR [rbp-0x48]
  13d85f:	83 38 03             	cmp    DWORD PTR [rax],0x3
  13d862:	75 64                	jne    13d8c8 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xa1d58>
  13d864:	31 ff                	xor    edi,edi
  13d866:	e8 b5 1e ee ff       	call   1f720 <time@plt>
  13d86b:	48 2b 45 b0          	sub    rax,QWORD PTR [rbp-0x50]
  13d86f:	48 83 f8 03          	cmp    rax,0x3
  13d873:	7e b3                	jle    13d828 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xa1cb8>
  13d875:	48 83 f8 3b          	cmp    rax,0x3b
  13d879:	7f 15                	jg     13d890 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xa1d20>
  13d87b:	48 c7 45 c8 00 00 00 	mov    QWORD PTR [rbp-0x38],0x0
  13d882:	00 
  13d883:	48 c7 45 c0 01 00 00 	mov    QWORD PTR [rbp-0x40],0x1
  13d88a:	00 
  13d88b:	eb ab                	jmp    13d838 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xa1cc8>
  13d88d:	0f 1f 00             	nop    DWORD PTR [rax]
  13d890:	48 3d 7f 51 01 00    	cmp    rax,0x1517f
  13d896:	7f 41                	jg     13d8d9 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xa1d69>
  13d898:	48 c7 45 c8 00 00 00 	mov    QWORD PTR [rbp-0x38],0x0
  13d89f:	00 
  13d8a0:	48 c7 45 c0 0a 00 00 	mov    QWORD PTR [rbp-0x40],0xa
  13d8a7:	00 
  13d8a8:	eb 8e                	jmp    13d838 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xa1cc8>
  13d8aa:	66 0f 1f 44 00 00    	nop    WORD PTR [rax+rax*1+0x0]
  13d8b0:	48 83 c4 38          	add    rsp,0x38
  13d8b4:	b8 59 00 00 00       	mov    eax,0x59
  13d8b9:	5b                   	pop    rbx
  13d8ba:	41 5c                	pop    r12
  13d8bc:	41 5d                	pop    r13
  13d8be:	41 5e                	pop    r14
  13d8c0:	41 5f                	pop    r15
  13d8c2:	5d                   	pop    rbp
  13d8c3:	c3                   	ret
  13d8c4:	0f 1f 40 00          	nop    DWORD PTR [rax+0x0]
  13d8c8:	48 83 c4 38          	add    rsp,0x38
  13d8cc:	31 c0                	xor    eax,eax
  13d8ce:	5b                   	pop    rbx
  13d8cf:	41 5c                	pop    r12
  13d8d1:	41 5d                	pop    r13
  13d8d3:	41 5e                	pop    r14
  13d8d5:	41 5f                	pop    r15
  13d8d7:	5d                   	pop    rbp
  13d8d8:	c3                   	ret
  13d8d9:	48 83 c4 38          	add    rsp,0x38
  13d8dd:	b8 65 00 00 00       	mov    eax,0x65
  13d8e2:	5b                   	pop    rbx
  13d8e3:	41 5c                	pop    r12
  13d8e5:	41 5d                	pop    r13
  13d8e7:	41 5e                	pop    r14
  13d8e9:	41 5f                	pop    r15
  13d8eb:	5d                   	pop    rbp
  13d8ec:	c3                   	ret
