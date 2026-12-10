
/usr/lib/x86_64-linux-gnu/libnvidia-ml.so.595.99.02:     file format elf64-x86-64


Disassembly of section .init:

Disassembly of section .plt:

Disassembly of section .plt.got:

Disassembly of section .text:

000000000003a040 <nvmlDeviceGetCudaComputeCapability@@Base>:
   3a040:	55                   	push   %rbp
   3a041:	48 89 e5             	mov    %rsp,%rbp
   3a044:	41 57                	push   %r15
   3a046:	49 89 d7             	mov    %rdx,%r15
   3a049:	41 56                	push   %r14
   3a04b:	49 89 f6             	mov    %rsi,%r14
   3a04e:	41 55                	push   %r13
   3a050:	49 89 fd             	mov    %rdi,%r13
   3a053:	41 54                	push   %r12
   3a055:	53                   	push   %rbx
   3a056:	48 83 ec 18          	sub    $0x18,%rsp
   3a05a:	48 8d 1d 17 ca 0d 01 	lea    0x10dca17(%rip),%rbx        # 1116a78 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x107af08>
   3a061:	83 3b 04             	cmpl   $0x4,(%rbx)
   3a064:	0f 8f be 00 00 00    	jg     3a128 <nvmlDeviceGetCudaComputeCapability@@Base+0xe8>
   3a06a:	e8 31 5e fe ff       	call   1fea0 <socket@plt+0x1e0>
   3a06f:	41 89 c4             	mov    %eax,%r12d
   3a072:	85 c0                	test   %eax,%eax
   3a074:	74 22                	je     3a098 <nvmlDeviceGetCudaComputeCapability@@Base+0x58>
   3a076:	83 3b 04             	cmpl   $0x4,(%rbx)
   3a079:	0f 8f 21 01 00 00    	jg     3a1a0 <nvmlDeviceGetCudaComputeCapability@@Base+0x160>
   3a07f:	48 8d 65 d8          	lea    -0x28(%rbp),%rsp
   3a083:	44 89 e0             	mov    %r12d,%eax
   3a086:	5b                   	pop    %rbx
   3a087:	41 5c                	pop    %r12
   3a089:	41 5d                	pop    %r13
   3a08b:	41 5e                	pop    %r14
   3a08d:	41 5f                	pop    %r15
   3a08f:	5d                   	pop    %rbp
   3a090:	c3                   	ret
   3a091:	0f 1f 80 00 00 00 00 	nopl   0x0(%rax)
   3a098:	4c 89 fa             	mov    %r15,%rdx
   3a09b:	4c 89 f6             	mov    %r14,%rsi
   3a09e:	4c 89 ef             	mov    %r13,%rdi
   3a0a1:	e8 aa fd ff ff       	call   39e50 <nvmlDeviceSetComputeMode@@Base+0x1e0>
   3a0a6:	41 89 c4             	mov    %eax,%r12d
   3a0a9:	e8 72 5e fe ff       	call   1ff20 <socket@plt+0x260>
   3a0ae:	83 3b 04             	cmpl   $0x4,(%rbx)
   3a0b1:	7e cc                	jle    3a07f <nvmlDeviceGetCudaComputeCapability@@Base+0x3f>
   3a0b3:	44 89 e7             	mov    %r12d,%edi
   3a0b6:	e8 e5 59 fe ff       	call   1faa0 <nvmlErrorString@plt>
   3a0bb:	48 8d 3d 9e c9 0d 01 	lea    0x10dc99e(%rip),%rdi        # 1116a60 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x107aef0>
   3a0c2:	48 89 c3             	mov    %rax,%rbx
   3a0c5:	e8 f6 76 15 00       	call   1917c0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xf5c50>
   3a0ca:	bf ba 00 00 00       	mov    $0xba,%edi
   3a0cf:	31 c0                	xor    %eax,%eax
   3a0d1:	f3 0f 11 45 cc       	movss  %xmm0,-0x34(%rbp)
   3a0d6:	e8 d5 55 fe ff       	call   1f6b0 <syscall@plt>
   3a0db:	f3 0f 10 45 cc       	movss  -0x34(%rbp),%xmm0
   3a0e0:	48 83 ec 08          	sub    $0x8,%rsp
   3a0e4:	45 89 e1             	mov    %r12d,%r9d
   3a0e7:	f3 0f 59 05 59 e4 15 	mulss  0x15e459(%rip),%xmm0        # 198548 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfc9d8>
   3a0ee:	00 
   3a0ef:	53                   	push   %rbx
   3a0f0:	48 89 c2             	mov    %rax,%rdx
   3a0f3:	41 b8 19 00 00 00    	mov    $0x19,%r8d
   3a0f9:	48 8d 0d 76 19 16 00 	lea    0x161976(%rip),%rcx        # 19ba76 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfff06>
   3a100:	48 8d 35 8a e2 15 00 	lea    0x15e28a(%rip),%rsi        # 198391 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfc821>
   3a107:	b8 01 00 00 00       	mov    $0x1,%eax
   3a10c:	48 8d 3d 9d e3 15 00 	lea    0x15e39d(%rip),%rdi        # 1984b0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfc940>
   3a113:	f3 0f 5a c0          	cvtss2sd %xmm0,%xmm0
   3a117:	e8 e4 9f 0f 00       	call   134100 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x98590>
   3a11c:	58                   	pop    %rax
   3a11d:	5a                   	pop    %rdx
   3a11e:	e9 5c ff ff ff       	jmp    3a07f <nvmlDeviceGetCudaComputeCapability@@Base+0x3f>
   3a123:	0f 1f 44 00 00       	nopl   0x0(%rax,%rax,1)
   3a128:	48 8d 3d 31 c9 0d 01 	lea    0x10dc931(%rip),%rdi        # 1116a60 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x107aef0>
   3a12f:	e8 8c 76 15 00       	call   1917c0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xf5c50>
   3a134:	bf ba 00 00 00       	mov    $0xba,%edi
   3a139:	31 c0                	xor    %eax,%eax
   3a13b:	f3 0f 11 45 cc       	movss  %xmm0,-0x34(%rbp)
   3a140:	e8 6b 55 fe ff       	call   1f6b0 <syscall@plt>
   3a145:	f3 0f 10 45 cc       	movss  -0x34(%rbp),%xmm0
   3a14a:	41 57                	push   %r15
   3a14c:	4c 8d 0d 45 1a 16 00 	lea    0x161a45(%rip),%r9        # 19bb98 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x100028>
   3a153:	f3 0f 59 05 ed e3 15 	mulss  0x15e3ed(%rip),%xmm0        # 198548 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfc9d8>
   3a15a:	00 
   3a15b:	48 89 c2             	mov    %rax,%rdx
   3a15e:	41 56                	push   %r14
   3a160:	48 8d 05 99 1a 16 00 	lea    0x161a99(%rip),%rax        # 19bc00 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x100090>
   3a167:	41 55                	push   %r13
   3a169:	41 b8 19 00 00 00    	mov    $0x19,%r8d
   3a16f:	48 8d 0d 00 19 16 00 	lea    0x161900(%rip),%rcx        # 19ba76 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfff06>
   3a176:	48 8d 35 14 e2 15 00 	lea    0x15e214(%rip),%rsi        # 198391 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfc821>
   3a17d:	50                   	push   %rax
   3a17e:	48 8d 3d 3b 1a 16 00 	lea    0x161a3b(%rip),%rdi        # 19bbc0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x100050>
   3a185:	b8 01 00 00 00       	mov    $0x1,%eax
   3a18a:	f3 0f 5a c0          	cvtss2sd %xmm0,%xmm0
   3a18e:	e8 6d 9f 0f 00       	call   134100 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x98590>
   3a193:	48 83 c4 20          	add    $0x20,%rsp
   3a197:	e9 ce fe ff ff       	jmp    3a06a <nvmlDeviceGetCudaComputeCapability@@Base+0x2a>
   3a19c:	0f 1f 40 00          	nopl   0x0(%rax)
   3a1a0:	89 c7                	mov    %eax,%edi
   3a1a2:	e8 f9 58 fe ff       	call   1faa0 <nvmlErrorString@plt>
   3a1a7:	48 8d 3d b2 c8 0d 01 	lea    0x10dc8b2(%rip),%rdi        # 1116a60 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x107aef0>
   3a1ae:	48 89 c3             	mov    %rax,%rbx
   3a1b1:	e8 0a 76 15 00       	call   1917c0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xf5c50>
   3a1b6:	bf ba 00 00 00       	mov    $0xba,%edi
   3a1bb:	31 c0                	xor    %eax,%eax
   3a1bd:	f3 0f 11 45 cc       	movss  %xmm0,-0x34(%rbp)
   3a1c2:	e8 e9 54 fe ff       	call   1f6b0 <syscall@plt>
   3a1c7:	f3 0f 10 45 cc       	movss  -0x34(%rbp),%xmm0
   3a1cc:	48 83 ec 08          	sub    $0x8,%rsp
   3a1d0:	48 8d 0d 9f 18 16 00 	lea    0x16189f(%rip),%rcx        # 19ba76 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfff06>
   3a1d7:	f3 0f 59 05 69 e3 15 	mulss  0x15e369(%rip),%xmm0        # 198548 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfc9d8>
   3a1de:	00 
   3a1df:	53                   	push   %rbx
   3a1e0:	48 89 c2             	mov    %rax,%rdx
   3a1e3:	45 89 e1             	mov    %r12d,%r9d
   3a1e6:	48 8d 35 a4 e1 15 00 	lea    0x15e1a4(%rip),%rsi        # 198391 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfc821>
   3a1ed:	41 b8 19 00 00 00    	mov    $0x19,%r8d
   3a1f3:	b8 01 00 00 00       	mov    $0x1,%eax
   3a1f8:	48 8d 3d f1 18 16 00 	lea    0x1618f1(%rip),%rdi        # 19baf0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfff80>
   3a1ff:	f3 0f 5a c0          	cvtss2sd %xmm0,%xmm0
   3a203:	e8 f8 9e 0f 00       	call   134100 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x98590>
   3a208:	59                   	pop    %rcx
   3a209:	5e                   	pop    %rsi
   3a20a:	e9 70 fe ff ff       	jmp    3a07f <nvmlDeviceGetCudaComputeCapability@@Base+0x3f>

Disassembly of section .fini:
