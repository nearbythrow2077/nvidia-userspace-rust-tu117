
/usr/lib/x86_64-linux-gnu/libnvidia-ml.so.595.99.02:     file format elf64-x86-64


Disassembly of section .text:

000000000013c100 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xa0590>:
  13c100:	55                   	push   rbp
  13c101:	48 89 e5             	mov    rbp,rsp
  13c104:	41 57                	push   r15
  13c106:	41 56                	push   r14
  13c108:	4c 8d 7d c0          	lea    r15,[rbp-0x40]
  13c10c:	49 89 ce             	mov    r14,rcx
  13c10f:	41 55                	push   r13
  13c111:	41 89 fd             	mov    r13d,edi
  13c114:	41 54                	push   r12
  13c116:	4d 89 c4             	mov    r12,r8
  13c119:	53                   	push   rbx
  13c11a:	48 89 d3             	mov    rbx,rdx
  13c11d:	48 83 ec 28          	sub    rsp,0x28
  13c121:	89 75 bc             	mov    DWORD PTR [rbp-0x44],esi
  13c124:	0f 1f 40 00          	nop    DWORD PTR [rax+0x0]
  13c128:	48 81 fb 00 10 00 00 	cmp    rbx,0x1000
  13c12f:	77 3f                	ja     13c170 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xa0600>
  13c131:	31 c0                	xor    eax,eax
  13c133:	4c 89 e2             	mov    rdx,r12
  13c136:	4c 89 f6             	mov    rsi,r14
  13c139:	44 89 ef             	mov    edi,r13d
  13c13c:	e8 8f 33 ee ff       	call   1f4d0 <ioctl@plt>
  13c141:	85 c0                	test   eax,eax
  13c143:	79 4e                	jns    13c193 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xa0623>
  13c145:	e8 86 2f ee ff       	call   1f0d0 <__errno_location@plt>
  13c14a:	8b 00                	mov    eax,DWORD PTR [rax]
  13c14c:	83 f8 04             	cmp    eax,0x4
  13c14f:	74 d7                	je     13c128 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xa05b8>
  13c151:	83 f8 0b             	cmp    eax,0xb
  13c154:	74 d2                	je     13c128 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xa05b8>
  13c156:	48 83 c4 28          	add    rsp,0x28
  13c15a:	b8 ff ff ff ff       	mov    eax,0xffffffff
  13c15f:	5b                   	pop    rbx
  13c160:	41 5c                	pop    r12
  13c162:	41 5d                	pop    r13
  13c164:	41 5e                	pop    r14
  13c166:	41 5f                	pop    r15
  13c168:	5d                   	pop    rbp
  13c169:	c3                   	ret
  13c16a:	66 0f 1f 44 00 00    	nop    WORD PTR [rax+rax*1+0x0]
  13c170:	8b 45 bc             	mov    eax,DWORD PTR [rbp-0x44]
  13c173:	4c 89 fa             	mov    rdx,r15
  13c176:	be d3 46 10 c0       	mov    esi,0xc01046d3
  13c17b:	44 89 ef             	mov    edi,r13d
  13c17e:	4c 89 65 c8          	mov    QWORD PTR [rbp-0x38],r12
  13c182:	89 45 c0             	mov    DWORD PTR [rbp-0x40],eax
  13c185:	31 c0                	xor    eax,eax
  13c187:	89 5d c4             	mov    DWORD PTR [rbp-0x3c],ebx
  13c18a:	e8 41 33 ee ff       	call   1f4d0 <ioctl@plt>
  13c18f:	85 c0                	test   eax,eax
  13c191:	78 b2                	js     13c145 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xa05d5>
  13c193:	48 83 c4 28          	add    rsp,0x28
  13c197:	b8 01 00 00 00       	mov    eax,0x1
  13c19c:	5b                   	pop    rbx
  13c19d:	41 5c                	pop    r12
  13c19f:	41 5d                	pop    r13
  13c1a1:	41 5e                	pop    r14
  13c1a3:	41 5f                	pop    r15
  13c1a5:	5d                   	pop    rbp
  13c1a6:	c3                   	ret
