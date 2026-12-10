
/usr/lib/x86_64-linux-gnu/libnvidia-ml.so.595.99.02:     file format elf64-x86-64


Disassembly of section .init:

Disassembly of section .plt:

Disassembly of section .plt.got:

Disassembly of section .text:

0000000000092af0 <nvmlDeviceGetArchitecture@@Base>:
   92af0:	55                   	push   %rbp
   92af1:	48 89 e5             	mov    %rsp,%rbp
   92af4:	41 56                	push   %r14
   92af6:	49 89 f6             	mov    %rsi,%r14
   92af9:	41 55                	push   %r13
   92afb:	49 89 fd             	mov    %rdi,%r13
   92afe:	41 54                	push   %r12
   92b00:	53                   	push   %rbx
   92b01:	48 83 ec 10          	sub    $0x10,%rsp
   92b05:	48 8d 1d 6c 3f 08 01 	lea    0x1083f6c(%rip),%rbx        # 1116a78 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x107af08>
   92b0c:	83 3b 04             	cmpl   $0x4,(%rbx)
   92b0f:	0f 8f c3 00 00 00    	jg     92bd8 <nvmlDeviceGetArchitecture@@Base+0xe8>
   92b15:	e8 86 d3 f8 ff       	call   1fea0 <socket@plt+0x1e0>
   92b1a:	41 89 c4             	mov    %eax,%r12d
   92b1d:	85 c0                	test   %eax,%eax
   92b1f:	74 1f                	je     92b40 <nvmlDeviceGetArchitecture@@Base+0x50>
   92b21:	83 3b 04             	cmpl   $0x4,(%rbx)
   92b24:	0f 8f 26 01 00 00    	jg     92c50 <nvmlDeviceGetArchitecture@@Base+0x160>
   92b2a:	48 8d 65 e0          	lea    -0x20(%rbp),%rsp
   92b2e:	44 89 e0             	mov    %r12d,%eax
   92b31:	5b                   	pop    %rbx
   92b32:	41 5c                	pop    %r12
   92b34:	41 5d                	pop    %r13
   92b36:	41 5e                	pop    %r14
   92b38:	5d                   	pop    %rbp
   92b39:	c3                   	ret
   92b3a:	66 0f 1f 44 00 00    	nopw   0x0(%rax,%rax,1)
   92b40:	4c 89 f6             	mov    %r14,%rsi
   92b43:	4c 89 ef             	mov    %r13,%rdi
   92b46:	e8 f5 fd ff ff       	call   92940 <nvmlDeviceGetHandleBySerial@@Base+0x1e0>
   92b4b:	41 89 c4             	mov    %eax,%r12d
   92b4e:	e8 cd d3 f8 ff       	call   1ff20 <socket@plt+0x260>
   92b53:	83 3b 04             	cmpl   $0x4,(%rbx)
   92b56:	7e d2                	jle    92b2a <nvmlDeviceGetArchitecture@@Base+0x3a>
   92b58:	44 89 e7             	mov    %r12d,%edi
   92b5b:	e8 40 cf f8 ff       	call   1faa0 <nvmlErrorString@plt>
   92b60:	48 8d 3d f9 3e 08 01 	lea    0x1083ef9(%rip),%rdi        # 1116a60 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x107aef0>
   92b67:	48 89 c3             	mov    %rax,%rbx
   92b6a:	e8 51 ec 0f 00       	call   1917c0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xf5c50>
   92b6f:	bf ba 00 00 00       	mov    $0xba,%edi
   92b74:	31 c0                	xor    %eax,%eax
   92b76:	f3 0f 11 45 dc       	movss  %xmm0,-0x24(%rbp)
   92b7b:	e8 30 cb f8 ff       	call   1f6b0 <syscall@plt>
   92b80:	f3 0f 10 45 dc       	movss  -0x24(%rbp),%xmm0
   92b85:	48 83 ec 08          	sub    $0x8,%rsp
   92b89:	45 89 e1             	mov    %r12d,%r9d
   92b8c:	f3 0f 59 05 b4 59 10 	mulss  0x1059b4(%rip),%xmm0        # 198548 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfc9d8>
   92b93:	00 
   92b94:	53                   	push   %rbx
   92b95:	48 89 c2             	mov    %rax,%rdx
   92b98:	41 b8 b1 0a 00 00    	mov    $0xab1,%r8d
   92b9e:	48 8d 0d d1 8e 10 00 	lea    0x108ed1(%rip),%rcx        # 19ba76 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfff06>
   92ba5:	48 8d 35 e5 57 10 00 	lea    0x1057e5(%rip),%rsi        # 198391 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfc821>
   92bac:	b8 01 00 00 00       	mov    $0x1,%eax
   92bb1:	48 8d 3d f8 58 10 00 	lea    0x1058f8(%rip),%rdi        # 1984b0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfc940>
   92bb8:	f3 0f 5a c0          	cvtss2sd %xmm0,%xmm0
   92bbc:	e8 3f 15 0a 00       	call   134100 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x98590>
   92bc1:	58                   	pop    %rax
   92bc2:	5a                   	pop    %rdx
   92bc3:	48 8d 65 e0          	lea    -0x20(%rbp),%rsp
   92bc7:	44 89 e0             	mov    %r12d,%eax
   92bca:	5b                   	pop    %rbx
   92bcb:	41 5c                	pop    %r12
   92bcd:	41 5d                	pop    %r13
   92bcf:	41 5e                	pop    %r14
   92bd1:	5d                   	pop    %rbp
   92bd2:	c3                   	ret
   92bd3:	0f 1f 44 00 00       	nopl   0x0(%rax,%rax,1)
   92bd8:	48 8d 3d 81 3e 08 01 	lea    0x1083e81(%rip),%rdi        # 1116a60 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x107aef0>
   92bdf:	e8 dc eb 0f 00       	call   1917c0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xf5c50>
   92be4:	bf ba 00 00 00       	mov    $0xba,%edi
   92be9:	31 c0                	xor    %eax,%eax
   92beb:	f3 0f 11 45 dc       	movss  %xmm0,-0x24(%rbp)
   92bf0:	e8 bb ca f8 ff       	call   1f6b0 <syscall@plt>
   92bf5:	f3 0f 10 45 dc       	movss  -0x24(%rbp),%xmm0
   92bfa:	48 83 ec 08          	sub    $0x8,%rsp
   92bfe:	4c 8d 0d 1e 33 11 00 	lea    0x11331e(%rip),%r9        # 1a5f23 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x10a3b3>
   92c05:	f3 0f 59 05 3b 59 10 	mulss  0x10593b(%rip),%xmm0        # 198548 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfc9d8>
   92c0c:	00 
   92c0d:	48 89 c2             	mov    %rax,%rdx
   92c10:	41 56                	push   %r14
   92c12:	48 8d 05 27 33 11 00 	lea    0x113327(%rip),%rax        # 1a5f40 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x10a3d0>
   92c19:	41 55                	push   %r13
   92c1b:	41 b8 b1 0a 00 00    	mov    $0xab1,%r8d
   92c21:	48 8d 0d 4e 8e 10 00 	lea    0x108e4e(%rip),%rcx        # 19ba76 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfff06>
   92c28:	48 8d 35 62 57 10 00 	lea    0x105762(%rip),%rsi        # 198391 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfc821>
   92c2f:	50                   	push   %rax
   92c30:	48 8d 3d 51 8e 10 00 	lea    0x108e51(%rip),%rdi        # 19ba88 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfff18>
   92c37:	b8 01 00 00 00       	mov    $0x1,%eax
   92c3c:	f3 0f 5a c0          	cvtss2sd %xmm0,%xmm0
   92c40:	e8 bb 14 0a 00       	call   134100 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x98590>
   92c45:	48 83 c4 20          	add    $0x20,%rsp
   92c49:	e9 c7 fe ff ff       	jmp    92b15 <nvmlDeviceGetArchitecture@@Base+0x25>
   92c4e:	66 90                	xchg   %ax,%ax
   92c50:	89 c7                	mov    %eax,%edi
   92c52:	e8 49 ce f8 ff       	call   1faa0 <nvmlErrorString@plt>
   92c57:	48 8d 3d 02 3e 08 01 	lea    0x1083e02(%rip),%rdi        # 1116a60 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x107aef0>
   92c5e:	48 89 c3             	mov    %rax,%rbx
   92c61:	e8 5a eb 0f 00       	call   1917c0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xf5c50>
   92c66:	bf ba 00 00 00       	mov    $0xba,%edi
   92c6b:	31 c0                	xor    %eax,%eax
   92c6d:	f3 0f 11 45 dc       	movss  %xmm0,-0x24(%rbp)
   92c72:	e8 39 ca f8 ff       	call   1f6b0 <syscall@plt>
   92c77:	f3 0f 10 45 dc       	movss  -0x24(%rbp),%xmm0
   92c7c:	48 83 ec 08          	sub    $0x8,%rsp
   92c80:	45 89 e1             	mov    %r12d,%r9d
   92c83:	f3 0f 59 05 bd 58 10 	mulss  0x1058bd(%rip),%xmm0        # 198548 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfc9d8>
   92c8a:	00 
   92c8b:	53                   	push   %rbx
   92c8c:	48 89 c2             	mov    %rax,%rdx
   92c8f:	48 8d 0d e0 8d 10 00 	lea    0x108de0(%rip),%rcx        # 19ba76 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfff06>
   92c96:	48 8d 35 f4 56 10 00 	lea    0x1056f4(%rip),%rsi        # 198391 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfc821>
   92c9d:	41 b8 b1 0a 00 00    	mov    $0xab1,%r8d
   92ca3:	b8 01 00 00 00       	mov    $0x1,%eax
   92ca8:	48 8d 3d 41 8e 10 00 	lea    0x108e41(%rip),%rdi        # 19baf0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfff80>
   92caf:	f3 0f 5a c0          	cvtss2sd %xmm0,%xmm0
   92cb3:	e8 48 14 0a 00       	call   134100 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x98590>
   92cb8:	59                   	pop    %rcx
   92cb9:	5e                   	pop    %rsi
   92cba:	48 8d 65 e0          	lea    -0x20(%rbp),%rsp
   92cbe:	44 89 e0             	mov    %r12d,%eax
   92cc1:	5b                   	pop    %rbx
   92cc2:	41 5c                	pop    %r12
   92cc4:	41 5d                	pop    %r13
   92cc6:	41 5e                	pop    %r14
   92cc8:	5d                   	pop    %rbp
   92cc9:	c3                   	ret

Disassembly of section .fini:
