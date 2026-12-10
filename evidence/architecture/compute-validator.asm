
/usr/lib/x86_64-linux-gnu/libnvidia-ml.so.595.99.02:     file format elf64-x86-64


Disassembly of section .text:

0000000000039e50 <nvmlDeviceSetComputeMode@@Base+0x1e0>:
   39e50:	55                   	push   %rbp
   39e51:	48 89 e5             	mov    %rsp,%rbp
   39e54:	41 56                	push   %r14
   39e56:	41 55                	push   %r13
   39e58:	41 54                	push   %r12
   39e5a:	53                   	push   %rbx
   39e5b:	48 83 ec 10          	sub    $0x10,%rsp
   39e5f:	48 85 ff             	test   %rdi,%rdi
   39e62:	0f 84 d8 00 00 00    	je     39f40 <nvmlDeviceSetComputeMode@@Base+0x2d0>
   39e68:	80 3f 01             	cmpb   $0x1,(%rdi)
   39e6b:	48 89 fb             	mov    %rdi,%rbx
   39e6e:	49 89 f5             	mov    %rsi,%r13
   39e71:	49 89 d4             	mov    %rdx,%r12
   39e74:	74 32                	je     39ea8 <nvmlDeviceSetComputeMode@@Base+0x238>
   39e76:	8b 47 14             	mov    0x14(%rdi),%eax
   39e79:	41 be 02 00 00 00    	mov    $0x2,%r14d
   39e7f:	85 c0                	test   %eax,%eax
   39e81:	0f 84 a3 00 00 00    	je     39f2a <nvmlDeviceSetComputeMode@@Base+0x2ba>
   39e87:	8b 77 1c             	mov    0x1c(%rdi),%esi
   39e8a:	85 f6                	test   %esi,%esi
   39e8c:	0f 85 98 00 00 00    	jne    39f2a <nvmlDeviceSetComputeMode@@Base+0x2ba>
   39e92:	8b 4f 10             	mov    0x10(%rdi),%ecx
   39e95:	85 c9                	test   %ecx,%ecx
   39e97:	0f 84 8d 00 00 00    	je     39f2a <nvmlDeviceSetComputeMode@@Base+0x2ba>
   39e9d:	48 83 7f 20 00       	cmpq   $0x0,0x20(%rdi)
   39ea2:	0f 84 82 00 00 00    	je     39f2a <nvmlDeviceSetComputeMode@@Base+0x2ba>
   39ea8:	4d 85 e4             	test   %r12,%r12
   39eab:	0f 84 8f 00 00 00    	je     39f40 <nvmlDeviceSetComputeMode@@Base+0x2d0>
   39eb1:	4d 85 ed             	test   %r13,%r13
   39eb4:	0f 84 86 00 00 00    	je     39f40 <nvmlDeviceSetComputeMode@@Base+0x2d0>
   39eba:	8b 83 1c 07 00 00    	mov    0x71c(%rbx),%eax
   39ec0:	85 c0                	test   %eax,%eax
   39ec2:	75 39                	jne    39efd <nvmlDeviceSetComputeMode@@Base+0x28d>
   39ec4:	4c 8d b3 20 07 00 00 	lea    0x720(%rbx),%r14
   39ecb:	0f 1f 44 00 00       	nopl   0x0(%rax,%rax,1)
   39ed0:	31 d2                	xor    %edx,%edx
   39ed2:	be 01 00 00 00       	mov    $0x1,%esi
   39ed7:	4c 89 f7             	mov    %r14,%rdi
   39eda:	e8 51 79 15 00       	call   191830 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xf5cc0>
   39edf:	85 c0                	test   %eax,%eax
   39ee1:	75 ed                	jne    39ed0 <nvmlDeviceSetComputeMode@@Base+0x260>
   39ee3:	8b 83 1c 07 00 00    	mov    0x71c(%rbx),%eax
   39ee9:	85 c0                	test   %eax,%eax
   39eeb:	74 73                	je     39f60 <nvmlDeviceSetComputeMode@@Base+0x2f0>
   39eed:	31 f6                	xor    %esi,%esi
   39eef:	4c 89 f7             	mov    %r14,%rdi
   39ef2:	8b 83 20 07 00 00    	mov    0x720(%rbx),%eax
   39ef8:	e8 43 79 15 00       	call   191840 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xf5cd0>
   39efd:	44 8b b3 24 07 00 00 	mov    0x724(%rbx),%r14d
   39f04:	45 85 f6             	test   %r14d,%r14d
   39f07:	0f 85 a3 00 00 00    	jne    39fb0 <nvmlDeviceSetComputeMode@@Base+0x340>
   39f0d:	8b 83 14 07 00 00    	mov    0x714(%rbx),%eax
   39f13:	83 f8 ff             	cmp    $0xffffffff,%eax
   39f16:	0f 84 14 01 00 00    	je     3a030 <nvmlDeviceSetComputeMode@@Base+0x3c0>
   39f1c:	41 89 45 00          	mov    %eax,0x0(%r13)
   39f20:	8b 83 18 07 00 00    	mov    0x718(%rbx),%eax
   39f26:	41 89 04 24          	mov    %eax,(%r12)
   39f2a:	48 8d 65 e0          	lea    -0x20(%rbp),%rsp
   39f2e:	44 89 f0             	mov    %r14d,%eax
   39f31:	5b                   	pop    %rbx
   39f32:	41 5c                	pop    %r12
   39f34:	41 5d                	pop    %r13
   39f36:	41 5e                	pop    %r14
   39f38:	5d                   	pop    %rbp
   39f39:	c3                   	ret
   39f3a:	66 0f 1f 44 00 00    	nopw   0x0(%rax,%rax,1)
   39f40:	48 8d 65 e0          	lea    -0x20(%rbp),%rsp
   39f44:	41 be 02 00 00 00    	mov    $0x2,%r14d
   39f4a:	5b                   	pop    %rbx
   39f4b:	44 89 f0             	mov    %r14d,%eax
   39f4e:	41 5c                	pop    %r12
   39f50:	41 5d                	pop    %r13
   39f52:	41 5e                	pop    %r14
   39f54:	5d                   	pop    %rbp
   39f55:	c3                   	ret
   39f56:	66 2e 0f 1f 84 00 00 	cs nopw 0x0(%rax,%rax,1)
   39f5d:	00 00 00 
   39f60:	48 8b bb d8 56 02 00 	mov    0x256d8(%rbx),%rdi
   39f67:	b8 03 00 00 00       	mov    $0x3,%eax
   39f6c:	48 85 ff             	test   %rdi,%rdi
   39f6f:	74 21                	je     39f92 <nvmlDeviceSetComputeMode@@Base+0x322>
   39f71:	48 8b 57 20          	mov    0x20(%rdi),%rdx
   39f75:	48 85 d2             	test   %rdx,%rdx
   39f78:	74 18                	je     39f92 <nvmlDeviceSetComputeMode@@Base+0x322>
   39f7a:	48 8b 8a 98 00 00 00 	mov    0x98(%rdx),%rcx
   39f81:	48 85 c9             	test   %rcx,%rcx
   39f84:	74 0c                	je     39f92 <nvmlDeviceSetComputeMode@@Base+0x322>
   39f86:	48 8d 93 08 07 00 00 	lea    0x708(%rbx),%rdx
   39f8d:	48 89 de             	mov    %rbx,%rsi
   39f90:	ff d1                	call   *%rcx
   39f92:	89 83 24 07 00 00    	mov    %eax,0x724(%rbx)
   39f98:	c7 83 1c 07 00 00 01 	movl   $0x1,0x71c(%rbx)
   39f9f:	00 00 00 
   39fa2:	e9 46 ff ff ff       	jmp    39eed <nvmlDeviceSetComputeMode@@Base+0x27d>
   39fa7:	66 0f 1f 84 00 00 00 	nopw   0x0(%rax,%rax,1)
   39fae:	00 00 
   39fb0:	48 8d 05 c1 ca 0d 01 	lea    0x10dcac1(%rip),%rax        # 1116a78 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x107af08>
   39fb7:	83 38 01             	cmpl   $0x1,(%rax)
   39fba:	0f 8e 6a ff ff ff    	jle    39f2a <nvmlDeviceSetComputeMode@@Base+0x2ba>
   39fc0:	48 8d 3d 99 ca 0d 01 	lea    0x10dca99(%rip),%rdi        # 1116a60 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x107aef0>
   39fc7:	e8 f4 77 15 00       	call   1917c0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xf5c50>
   39fcc:	bf ba 00 00 00       	mov    $0xba,%edi
   39fd1:	31 c0                	xor    %eax,%eax
   39fd3:	f3 0f 11 45 dc       	movss  %xmm0,-0x24(%rbp)
   39fd8:	e8 d3 56 fe ff       	call   1f6b0 <syscall@plt>
   39fdd:	f3 0f 10 45 dc       	movss  -0x24(%rbp),%xmm0
   39fe2:	41 56                	push   %r14
   39fe4:	4c 8d 0d 55 da 16 00 	lea    0x16da55(%rip),%r9        # 1a7a40 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x10bed0>
   39feb:	f3 0f 59 05 55 e5 15 	mulss  0x15e555(%rip),%xmm0        # 198548 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfc9d8>
   39ff2:	00 
   39ff3:	68 57 04 00 00       	push   $0x457
   39ff8:	48 89 c2             	mov    %rax,%rdx
   39ffb:	41 b8 57 04 00 00    	mov    $0x457,%r8d
   3a001:	48 8d 0d 08 1a 16 00 	lea    0x161a08(%rip),%rcx        # 19ba10 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xffea0>
   3a008:	48 8d 35 00 bd 1a 00 	lea    0x1abd00(%rip),%rsi        # 1e5d0f <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x14a19f>
   3a00f:	b8 01 00 00 00       	mov    $0x1,%eax
   3a014:	48 8d 3d 45 e6 15 00 	lea    0x15e645(%rip),%rdi        # 198660 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfcaf0>
   3a01b:	f3 0f 5a c0          	cvtss2sd %xmm0,%xmm0
   3a01f:	e8 dc a0 0f 00       	call   134100 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x98590>
   3a024:	58                   	pop    %rax
   3a025:	5a                   	pop    %rdx
   3a026:	e9 ff fe ff ff       	jmp    39f2a <nvmlDeviceSetComputeMode@@Base+0x2ba>
   3a02b:	0f 1f 44 00 00       	nopl   0x0(%rax,%rax,1)
   3a030:	41 be 03 00 00 00    	mov    $0x3,%r14d
   3a036:	e9 ef fe ff ff       	jmp    39f2a <nvmlDeviceSetComputeMode@@Base+0x2ba>
   3a03b:	0f 1f 44 00 00       	nopl   0x0(%rax,%rax,1)
