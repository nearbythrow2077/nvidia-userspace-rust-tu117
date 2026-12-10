
/usr/lib/x86_64-linux-gnu/libnvidia-ml.so.595.99.02:     file format elf64-x86-64


Disassembly of section .text:

0000000000075bd0 <nvmlGpmSetStreamingEnabled@@Base+0x1e0>:
   75bd0:	55                   	push   rbp
   75bd1:	48 89 e5             	mov    rbp,rsp
   75bd4:	41 54                	push   r12
   75bd6:	53                   	push   rbx
   75bd7:	48 89 f3             	mov    rbx,rsi
   75bda:	48 83 ec 10          	sub    rsp,0x10
   75bde:	80 3f 01             	cmp    BYTE PTR [rdi],0x1
   75be1:	0f 84 91 00 00 00    	je     75c78 <nvmlGpmSetStreamingEnabled@@Base+0x288>
   75be7:	48 83 7f 20 00       	cmp    QWORD PTR [rdi+0x20],0x0
   75bec:	0f 84 86 00 00 00    	je     75c78 <nvmlGpmSetStreamingEnabled@@Base+0x288>
   75bf2:	8b 47 14             	mov    eax,DWORD PTR [rdi+0x14]
   75bf5:	41 bc 02 00 00 00    	mov    r12d,0x2
   75bfb:	85 c0                	test   eax,eax
   75bfd:	74 53                	je     75c52 <nvmlGpmSetStreamingEnabled@@Base+0x262>
   75bff:	44 8b 67 1c          	mov    r12d,DWORD PTR [rdi+0x1c]
   75c03:	45 85 e4             	test   r12d,r12d
   75c06:	75 58                	jne    75c60 <nvmlGpmSetStreamingEnabled@@Base+0x270>
   75c08:	8b 47 10             	mov    eax,DWORD PTR [rdi+0x10]
   75c0b:	85 c0                	test   eax,eax
   75c0d:	74 51                	je     75c60 <nvmlGpmSetStreamingEnabled@@Base+0x270>
   75c0f:	48 83 7f 20 00       	cmp    QWORD PTR [rdi+0x20],0x0
   75c14:	74 4a                	je     75c60 <nvmlGpmSetStreamingEnabled@@Base+0x270>
   75c16:	4c 8b 87 d8 56 02 00 	mov    r8,QWORD PTR [rdi+0x256d8]
   75c1d:	4d 85 c0             	test   r8,r8
   75c20:	74 6e                	je     75c90 <nvmlGpmSetStreamingEnabled@@Base+0x2a0>
   75c22:	49 8b 40 20          	mov    rax,QWORD PTR [r8+0x20]
   75c26:	48 85 c0             	test   rax,rax
   75c29:	74 65                	je     75c90 <nvmlGpmSetStreamingEnabled@@Base+0x2a0>
   75c2b:	48 8b 80 88 00 00 00 	mov    rax,QWORD PTR [rax+0x88]
   75c32:	48 85 c0             	test   rax,rax
   75c35:	74 59                	je     75c90 <nvmlGpmSetStreamingEnabled@@Base+0x2a0>
   75c37:	48 89 fe             	mov    rsi,rdi
   75c3a:	48 8d 55 ec          	lea    rdx,[rbp-0x14]
   75c3e:	4c 89 c7             	mov    rdi,r8
   75c41:	ff d0                	call   rax
   75c43:	85 c0                	test   eax,eax
   75c45:	74 61                	je     75ca8 <nvmlGpmSetStreamingEnabled@@Base+0x2b8>
   75c47:	83 f8 0f             	cmp    eax,0xf
   75c4a:	75 44                	jne    75c90 <nvmlGpmSetStreamingEnabled@@Base+0x2a0>
   75c4c:	41 bc 0f 00 00 00    	mov    r12d,0xf
   75c52:	48 83 c4 10          	add    rsp,0x10
   75c56:	44 89 e0             	mov    eax,r12d
   75c59:	5b                   	pop    rbx
   75c5a:	41 5c                	pop    r12
   75c5c:	5d                   	pop    rbp
   75c5d:	c3                   	ret
   75c5e:	66 90                	xchg   ax,ax
   75c60:	48 83 c4 10          	add    rsp,0x10
   75c64:	41 bc 02 00 00 00    	mov    r12d,0x2
   75c6a:	44 89 e0             	mov    eax,r12d
   75c6d:	5b                   	pop    rbx
   75c6e:	41 5c                	pop    r12
   75c70:	5d                   	pop    rbp
   75c71:	c3                   	ret
   75c72:	66 0f 1f 44 00 00    	nop    WORD PTR [rax+rax*1+0x0]
   75c78:	c7 03 01 00 00 00    	mov    DWORD PTR [rbx],0x1
   75c7e:	45 31 e4             	xor    r12d,r12d
   75c81:	48 83 c4 10          	add    rsp,0x10
   75c85:	44 89 e0             	mov    eax,r12d
   75c88:	5b                   	pop    rbx
   75c89:	41 5c                	pop    r12
   75c8b:	5d                   	pop    rbp
   75c8c:	c3                   	ret
   75c8d:	0f 1f 00             	nop    DWORD PTR [rax]
   75c90:	c7 03 00 00 00 00    	mov    DWORD PTR [rbx],0x0
   75c96:	48 83 c4 10          	add    rsp,0x10
   75c9a:	44 89 e0             	mov    eax,r12d
   75c9d:	5b                   	pop    rbx
   75c9e:	41 5c                	pop    r12
   75ca0:	5d                   	pop    rbp
   75ca1:	c3                   	ret
   75ca2:	66 0f 1f 44 00 00    	nop    WORD PTR [rax+rax*1+0x0]
   75ca8:	8b 45 ec             	mov    eax,DWORD PTR [rbp-0x14]
   75cab:	45 31 e4             	xor    r12d,r12d
   75cae:	89 03                	mov    DWORD PTR [rbx],eax
   75cb0:	eb a0                	jmp    75c52 <nvmlGpmSetStreamingEnabled@@Base+0x262>
   75cb2:	66 2e 0f 1f 84 00 00 	cs nop WORD PTR [rax+rax*1+0x0]
   75cb9:	00 00 00 
   75cbc:	0f 1f 40 00          	nop    DWORD PTR [rax+0x0]
   75cc0:	55                   	push   rbp
   75cc1:	48 89 e5             	mov    rbp,rsp
   75cc4:	41 57                	push   r15
   75cc6:	41 89 f7             	mov    r15d,esi
   75cc9:	41 56                	push   r14
   75ccb:	48 8d 75 dc          	lea    rsi,[rbp-0x24]
   75ccf:	49 89 d6             	mov    r14,rdx
   75cd2:	41 55                	push   r13
   75cd4:	49 89 fd             	mov    r13,rdi
   75cd7:	41 54                	push   r12
   75cd9:	48 83 ec 20          	sub    rsp,0x20
   75cdd:	e8 ee fe ff ff       	call   75bd0 <nvmlGpmSetStreamingEnabled@@Base+0x1e0>
   75ce2:	41 89 c4             	mov    r12d,eax
   75ce5:	83 f8 02             	cmp    eax,0x2
   75ce8:	74 0f                	je     75cf9 <nvmlGpmSetStreamingEnabled@@Base+0x309>
   75cea:	83 f8 0f             	cmp    eax,0xf
   75ced:	74 0a                	je     75cf9 <nvmlGpmSetStreamingEnabled@@Base+0x309>
   75cef:	85 c0                	test   eax,eax
   75cf1:	74 1d                	je     75d10 <nvmlGpmSetStreamingEnabled@@Base+0x320>
   75cf3:	41 bc e7 03 00 00    	mov    r12d,0x3e7
   75cf9:	48 83 c4 20          	add    rsp,0x20
   75cfd:	44 89 e0             	mov    eax,r12d
   75d00:	41 5c                	pop    r12
   75d02:	41 5d                	pop    r13
   75d04:	41 5e                	pop    r14
   75d06:	41 5f                	pop    r15
   75d08:	5d                   	pop    rbp
   75d09:	c3                   	ret
   75d0a:	66 0f 1f 44 00 00    	nop    WORD PTR [rax+rax*1+0x0]
   75d10:	8b 45 dc             	mov    eax,DWORD PTR [rbp-0x24]
   75d13:	85 c0                	test   eax,eax
   75d15:	74 51                	je     75d68 <nvmlGpmSetStreamingEnabled@@Base+0x378>
   75d17:	4d 85 f6             	test   r14,r14
   75d1a:	0f 84 d0 00 00 00    	je     75df0 <nvmlGpmSetStreamingEnabled@@Base+0x400>
   75d20:	49 8b bd d8 56 02 00 	mov    rdi,QWORD PTR [r13+0x256d8]
   75d27:	48 85 ff             	test   rdi,rdi
   75d2a:	0f 84 b0 00 00 00    	je     75de0 <nvmlGpmSetStreamingEnabled@@Base+0x3f0>
   75d30:	48 8b 87 70 01 00 00 	mov    rax,QWORD PTR [rdi+0x170]
   75d37:	48 85 c0             	test   rax,rax
   75d3a:	0f 84 a0 00 00 00    	je     75de0 <nvmlGpmSetStreamingEnabled@@Base+0x3f0>
   75d40:	48 8b 40 20          	mov    rax,QWORD PTR [rax+0x20]
   75d44:	48 85 c0             	test   rax,rax
   75d47:	0f 84 93 00 00 00    	je     75de0 <nvmlGpmSetStreamingEnabled@@Base+0x3f0>
   75d4d:	48 83 c4 20          	add    rsp,0x20
   75d51:	4c 89 f1             	mov    rcx,r14
   75d54:	44 89 fa             	mov    edx,r15d
   75d57:	4c 89 ee             	mov    rsi,r13
   75d5a:	41 5c                	pop    r12
   75d5c:	41 5d                	pop    r13
   75d5e:	41 5e                	pop    r14
   75d60:	41 5f                	pop    r15
   75d62:	5d                   	pop    rbp
   75d63:	ff e0                	jmp    rax
   75d65:	0f 1f 00             	nop    DWORD PTR [rax]
   75d68:	48 8d 05 09 0d 0a 01 	lea    rax,[rip+0x10a0d09]        # 1116a78 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x107af08>
   75d6f:	41 bc 03 00 00 00    	mov    r12d,0x3
   75d75:	83 38 03             	cmp    DWORD PTR [rax],0x3
   75d78:	0f 8e 7b ff ff ff    	jle    75cf9 <nvmlGpmSetStreamingEnabled@@Base+0x309>
   75d7e:	48 8d 3d db 0c 0a 01 	lea    rdi,[rip+0x10a0cdb]        # 1116a60 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x107aef0>
   75d85:	e8 36 ba 11 00       	call   1917c0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xf5c50>
   75d8a:	bf ba 00 00 00       	mov    edi,0xba
   75d8f:	31 c0                	xor    eax,eax
   75d91:	f3 0f 11 45 cc       	movss  DWORD PTR [rbp-0x34],xmm0
   75d96:	e8 15 99 fa ff       	call   1f6b0 <syscall@plt>
   75d9b:	f3 0f 10 45 cc       	movss  xmm0,DWORD PTR [rbp-0x34]
   75da0:	f3 0f 59 05 a0 27 12 	mulss  xmm0,DWORD PTR [rip+0x1227a0]        # 198548 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfc9d8>
   75da7:	00 
   75da8:	41 b8 f2 03 00 00    	mov    r8d,0x3f2
   75dae:	48 89 c2             	mov    rdx,rax
   75db1:	48 8d 0d 58 5c 12 00 	lea    rcx,[rip+0x125c58]        # 19ba10 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xffea0>
   75db8:	48 8d 35 03 26 12 00 	lea    rsi,[rip+0x122603]        # 1983c2 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfc852>
   75dbf:	b8 01 00 00 00       	mov    eax,0x1
   75dc4:	48 8d 3d 45 26 12 00 	lea    rdi,[rip+0x122645]        # 198410 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfc8a0>
   75dcb:	f3 0f 5a c0          	cvtss2sd xmm0,xmm0
   75dcf:	e8 2c e3 0b 00       	call   134100 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x98590>
   75dd4:	e9 20 ff ff ff       	jmp    75cf9 <nvmlGpmSetStreamingEnabled@@Base+0x309>
   75dd9:	0f 1f 80 00 00 00 00 	nop    DWORD PTR [rax+0x0]
   75de0:	41 bc 03 00 00 00    	mov    r12d,0x3
   75de6:	e9 0e ff ff ff       	jmp    75cf9 <nvmlGpmSetStreamingEnabled@@Base+0x309>
   75deb:	0f 1f 44 00 00       	nop    DWORD PTR [rax+rax*1+0x0]
   75df0:	41 bc 02 00 00 00    	mov    r12d,0x2
   75df6:	e9 fe fe ff ff       	jmp    75cf9 <nvmlGpmSetStreamingEnabled@@Base+0x309>
   75dfb:	0f 1f 44 00 00       	nop    DWORD PTR [rax+rax*1+0x0]
