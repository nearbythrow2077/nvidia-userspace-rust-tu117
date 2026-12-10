
/usr/lib/x86_64-linux-gnu/libnvidia-ml.so.595.99.02:     file format elf64-x86-64


Disassembly of section .text:

000000000014a170 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xae600>:
  14a170:	66 0f ef c0          	pxor   %xmm0,%xmm0
  14a174:	49 89 d0             	mov    %rdx,%r8
  14a177:	b9 c0 00 00 00       	mov    $0xc0,%ecx
  14a17c:	0f 11 02             	movups %xmm0,(%rdx)
  14a17f:	48 8d 05 62 39 09 00 	lea    0x93962(%rip),%rax        # 1ddae8 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x141f78>
  14a186:	0f 11 42 10          	movups %xmm0,0x10(%rdx)
  14a18a:	31 d2                	xor    %edx,%edx
  14a18c:	eb 16                	jmp    14a1a4 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xae634>
  14a18e:	66 90                	xchg   %ax,%ax
  14a190:	83 c2 01             	add    $0x1,%edx
  14a193:	48 83 c0 18          	add    $0x18,%rax
  14a197:	83 fa 4b             	cmp    $0x4b,%edx
  14a19a:	0f 84 88 00 00 00    	je     14a228 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xae6b8>
  14a1a0:	48 8b 48 f8          	mov    -0x8(%rax),%rcx
  14a1a4:	48 39 cf             	cmp    %rcx,%rdi
  14a1a7:	75 e7                	jne    14a190 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xae620>
  14a1a9:	48 3b 30             	cmp    (%rax),%rsi
  14a1ac:	75 e2                	jne    14a190 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xae620>
  14a1ae:	48 8d 14 52          	lea    (%rdx,%rdx,2),%rdx
  14a1b2:	48 8d 05 27 39 09 00 	lea    0x93927(%rip),%rax        # 1ddae0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x141f70>
  14a1b9:	b9 0b 00 00 00       	mov    $0xb,%ecx
  14a1be:	48 8d 04 d0          	lea    (%rax,%rdx,8),%rax
  14a1c2:	48 8d 15 cb 34 09 00 	lea    0x934cb(%rip),%rdx        # 1dd694 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x141b24>
  14a1c9:	44 8b 48 14          	mov    0x14(%rax),%r9d
  14a1cd:	48 8b 40 10          	mov    0x10(%rax),%rax
  14a1d1:	49 89 00             	mov    %rax,(%r8)
  14a1d4:	31 c0                	xor    %eax,%eax
  14a1d6:	41 39 c9             	cmp    %ecx,%r9d
  14a1d9:	74 13                	je     14a1ee <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xae67e>
  14a1db:	83 c0 01             	add    $0x1,%eax
  14a1de:	83 f8 38             	cmp    $0x38,%eax
  14a1e1:	74 4b                	je     14a22e <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xae6be>
  14a1e3:	8b 0a                	mov    (%rdx),%ecx
  14a1e5:	48 83 c2 14          	add    $0x14,%rdx
  14a1e9:	41 39 c9             	cmp    %ecx,%r9d
  14a1ec:	75 ed                	jne    14a1db <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xae66b>
  14a1ee:	48 8d 14 80          	lea    (%rax,%rax,4),%rdx
  14a1f2:	48 8d 05 87 34 09 00 	lea    0x93487(%rip),%rax        # 1dd680 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x141b10>
  14a1f9:	48 8d 04 90          	lea    (%rax,%rdx,4),%rax
  14a1fd:	49 8d 70 0c          	lea    0xc(%r8),%rsi
  14a201:	48 8b 50 04          	mov    0x4(%rax),%rdx
  14a205:	49 8d 78 08          	lea    0x8(%r8),%rdi
  14a209:	8b 48 04             	mov    0x4(%rax),%ecx
  14a20c:	49 89 50 10          	mov    %rdx,0x10(%r8)
  14a210:	48 8b 50 0c          	mov    0xc(%rax),%rdx
  14a214:	49 89 50 18          	mov    %rdx,0x18(%r8)
  14a218:	44 8b 40 08          	mov    0x8(%rax),%r8d
  14a21c:	44 89 ca             	mov    %r9d,%edx
  14a21f:	e9 ac fe ff ff       	jmp    14a0d0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xae560>
  14a224:	0f 1f 40 00          	nopl   0x0(%rax)
  14a228:	b8 56 00 00 00       	mov    $0x56,%eax
  14a22d:	c3                   	ret
  14a22e:	b8 ff ff 00 00       	mov    $0xffff,%eax
  14a233:	c3                   	ret
  14a234:	66 2e 0f 1f 84 00 00 	cs nopw 0x0(%rax,%rax,1)
  14a23b:	00 00 00 
  14a23e:	66 90                	xchg   %ax,%ax
  14a240:	55                   	push   %rbp
  14a241:	b9 00 02 00 00       	mov    $0x200,%ecx
  14a246:	48 89 e5             	mov    %rsp,%rbp
  14a249:	41 57                	push   %r15
  14a24b:	41 56                	push   %r14
  14a24d:	48 8d 95 d0 fd ff ff 	lea    -0x230(%rbp),%rdx
  14a254:	49 89 f6             	mov    %rsi,%r14
  14a257:	41 55                	push   %r13
  14a259:	41 89 fd             	mov    %edi,%r13d
  14a25c:	41 54                	push   %r12
  14a25e:	4c 8d a5 80 fc ff ff 	lea    -0x380(%rbp),%r12
  14a265:	53                   	push   %rbx
  14a266:	4c 89 e7             	mov    %r12,%rdi
  14a269:	48 81 ec 88 03 00 00 	sub    $0x388,%rsp
  14a270:	4c 8d 3d 29 ff 0d 00 	lea    0xdff29(%rip),%r15        # 22a1a0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x18e630>
  14a277:	49 8d 77 20          	lea    0x20(%r15),%rsi
  14a27b:	e8 a0 25 00 00       	call   14c820 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xb0cb0>
  14a280:	48 8d 35 59 ff 0d 00 	lea    0xdff59(%rip),%rsi        # 22a1e0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x18e670>
  14a287:	4c 89 e7             	mov    %r12,%rdi
  14a28a:	e8 e1 27 00 00       	call   14ca70 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xb0f00>
  14a28f:	85 c0                	test   %eax,%eax
  14a291:	0f 85 d9 01 00 00    	jne    14a470 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xae900>
  14a297:	48 8d 1d 62 ff 0d 00 	lea    0xdff62(%rip),%rbx        # 22a200 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x18e690>
  14a29e:	44 89 ea             	mov    %r13d,%edx
  14a2a1:	4c 89 e7             	mov    %r12,%rdi
  14a2a4:	48 89 de             	mov    %rbx,%rsi
  14a2a7:	e8 04 2f 00 00       	call   14d1b0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xb1640>
  14a2ac:	89 c1                	mov    %eax,%ecx
  14a2ae:	85 c0                	test   %eax,%eax
  14a2b0:	0f 85 02 02 00 00    	jne    14a4b8 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xae948>
  14a2b6:	ba 54 00 00 01       	mov    $0x1000054,%edx
  14a2bb:	48 8d 73 20          	lea    0x20(%rbx),%rsi
  14a2bf:	4c 89 e7             	mov    %r12,%rdi
  14a2c2:	e8 e9 2e 00 00       	call   14d1b0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xb1640>
  14a2c7:	41 89 c0             	mov    %eax,%r8d
  14a2ca:	85 c0                	test   %eax,%eax
  14a2cc:	0f 85 14 02 00 00    	jne    14a4e6 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xae976>
  14a2d2:	48 8d b3 80 00 00 00 	lea    0x80(%rbx),%rsi
  14a2d9:	4c 89 e7             	mov    %r12,%rdi
  14a2dc:	e8 8f 27 00 00       	call   14ca70 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xb0f00>
  14a2e1:	89 c1                	mov    %eax,%ecx
  14a2e3:	85 c0                	test   %eax,%eax
  14a2e5:	0f 85 4e 02 00 00    	jne    14a539 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xae9c9>
  14a2eb:	48 8d 35 8e 49 09 00 	lea    0x9498e(%rip),%rsi        # 1dec80 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x143110>
  14a2f2:	b9 54 00 00 00       	mov    $0x54,%ecx
  14a2f7:	4c 89 f2             	mov    %r14,%rdx
  14a2fa:	4c 89 e7             	mov    %r12,%rdi
  14a2fd:	e8                   	.byte 0xe8
  14a2fe:	ce                   	(bad)
  14a2ff:	2e                   	cs
