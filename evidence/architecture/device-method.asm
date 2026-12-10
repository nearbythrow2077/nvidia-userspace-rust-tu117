
/usr/lib/x86_64-linux-gnu/libnvidia-ml.so.595.99.02:     file format elf64-x86-64


Disassembly of section .text:

000000000009f330 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x37c0>:
   9f330:	55                   	push   %rbp
   9f331:	66 0f ef c0          	pxor   %xmm0,%xmm0
   9f335:	48 89 e5             	mov    %rsp,%rbp
   9f338:	41 57                	push   %r15
   9f33a:	41 56                	push   %r14
   9f33c:	41 55                	push   %r13
   9f33e:	41 54                	push   %r12
   9f340:	53                   	push   %rbx
   9f341:	48 83 ec 58          	sub    $0x58,%rsp
   9f345:	4c 8b 86 d8 56 02 00 	mov    0x256d8(%rsi),%r8
   9f34c:	0f 11 45 a0          	movups %xmm0,-0x60(%rbp)
   9f350:	4d 85 c0             	test   %r8,%r8
   9f353:	0f 84 17 01 00 00    	je     9f470 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x3900>
   9f359:	49 8b 40 50          	mov    0x50(%r8),%rax
   9f35d:	48 85 c0             	test   %rax,%rax
   9f360:	0f 84 0a 01 00 00    	je     9f470 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x3900>
   9f366:	48 8b 00             	mov    (%rax),%rax
   9f369:	48 85 c0             	test   %rax,%rax
   9f36c:	0f 84 fe 00 00 00    	je     9f470 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x3900>
   9f372:	4c 8b 6f 10          	mov    0x10(%rdi),%r13
   9f376:	48 89 d3             	mov    %rdx,%rbx
   9f379:	48 8d 4d 9c          	lea    -0x64(%rbp),%rcx
   9f37d:	ba 80 20 00 00       	mov    $0x2080,%edx
   9f382:	4c 89 c7             	mov    %r8,%rdi
   9f385:	ff d0                	call   *%rax
   9f387:	41 89 c4             	mov    %eax,%r12d
   9f38a:	85 c0                	test   %eax,%eax
   9f38c:	0f 84 8e 00 00 00    	je     9f420 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x38b0>
   9f392:	48 8d 05 df 76 07 01 	lea    0x10776df(%rip),%rax        # 1116a78 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x107af08>
   9f399:	83 38 01             	cmpl   $0x1,(%rax)
   9f39c:	7f 12                	jg     9f3b0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x3840>
   9f39e:	48 8d 65 d8          	lea    -0x28(%rbp),%rsp
   9f3a2:	44 89 e0             	mov    %r12d,%eax
   9f3a5:	5b                   	pop    %rbx
   9f3a6:	41 5c                	pop    %r12
   9f3a8:	41 5d                	pop    %r13
   9f3aa:	41 5e                	pop    %r14
   9f3ac:	41 5f                	pop    %r15
   9f3ae:	5d                   	pop    %rbp
   9f3af:	c3                   	ret
   9f3b0:	48 8d 3d a9 76 07 01 	lea    0x10776a9(%rip),%rdi        # 1116a60 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x107aef0>
   9f3b7:	e8 04 24 0f 00       	call   1917c0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xf5c50>
   9f3bc:	bf ba 00 00 00       	mov    $0xba,%edi
   9f3c1:	31 c0                	xor    %eax,%eax
   9f3c3:	f3 0f 11 45 8c       	movss  %xmm0,-0x74(%rbp)
   9f3c8:	e8 e3 02 f8 ff       	call   1f6b0 <syscall@plt>
   9f3cd:	f3 0f 10 45 8c       	movss  -0x74(%rbp),%xmm0
   9f3d2:	41 54                	push   %r12
   9f3d4:	4c 8d 0d 85 a7 10 00 	lea    0x10a785(%rip),%r9        # 1a9b60 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x10dff0>
   9f3db:	f3 0f 59 05 65 91 0f 	mulss  0xf9165(%rip),%xmm0        # 198548 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfc9d8>
   9f3e2:	00 
   9f3e3:	68 a7 04 00 00       	push   $0x4a7
   9f3e8:	48 89 c2             	mov    %rax,%rdx
   9f3eb:	41 b8 a7 04 00 00    	mov    $0x4a7,%r8d
   9f3f1:	48 8d 0d b6 88 10 00 	lea    0x1088b6(%rip),%rcx        # 1a7cae <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x10c13e>
   9f3f8:	48 8d 35 10 69 14 00 	lea    0x146910(%rip),%rsi        # 1e5d0f <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x14a19f>
   9f3ff:	b8 01 00 00 00       	mov    $0x1,%eax
   9f404:	48 8d 3d 55 92 0f 00 	lea    0xf9255(%rip),%rdi        # 198660 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfcaf0>
   9f40b:	f3 0f 5a c0          	cvtss2sd %xmm0,%xmm0
   9f40f:	e8 ec 4c 09 00       	call   134100 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x98590>
   9f414:	41 58                	pop    %r8
   9f416:	41 59                	pop    %r9
   9f418:	eb 84                	jmp    9f39e <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x382e>
   9f41a:	66 0f 1f 44 00 00    	nopw   0x0(%rax,%rax,1)
   9f420:	48 83 ec 08          	sub    $0x8,%rsp
   9f424:	8b 55 9c             	mov    -0x64(%rbp),%edx
   9f427:	4c 89 ef             	mov    %r13,%rdi
   9f42a:	41 b9 10 00 00 00    	mov    $0x10,%r9d
   9f430:	48 8d 05 c9 13 1e 00 	lea    0x1e13c9(%rip),%rax        # 280800 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x1e4c90>
   9f437:	4c 8d 45 a0          	lea    -0x60(%rbp),%r8
   9f43b:	b9 01 17 80 20       	mov    $0x20801701,%ecx
   9f440:	8b b0 8c 00 00 00    	mov    0x8c(%rax),%esi
   9f446:	6a 00                	push   $0x0
   9f448:	e8 33 d3 ff ff       	call   9c780 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xc10>
   9f44d:	5e                   	pop    %rsi
   9f44e:	5f                   	pop    %rdi
   9f44f:	41 89 c4             	mov    %eax,%r12d
   9f452:	83 f8 66             	cmp    $0x66,%eax
   9f455:	77 39                	ja     9f490 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x3920>
   9f457:	48 8d 0d 86 8f 10 00 	lea    0x108f86(%rip),%rcx        # 1a83e4 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x10c874>
   9f45e:	89 c2                	mov    %eax,%edx
   9f460:	48 63 04 91          	movslq (%rcx,%rdx,4),%rax
   9f464:	48 01 c8             	add    %rcx,%rax
   9f467:	ff e0                	jmp    *%rax
   9f469:	0f 1f 80 00 00 00 00 	nopl   0x0(%rax)
   9f470:	48 8d 05 01 76 07 01 	lea    0x1077601(%rip),%rax        # 1116a78 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x107af08>
   9f477:	41 bc 03 00 00 00    	mov    $0x3,%r12d
   9f47d:	83 38 01             	cmpl   $0x1,(%rax)
   9f480:	0f 8e 18 ff ff ff    	jle    9f39e <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x382e>
   9f486:	e9 25 ff ff ff       	jmp    9f3b0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x3840>
   9f48b:	0f 1f 44 00 00       	nopl   0x0(%rax,%rax,1)
   9f490:	41 bc e7 03 00 00    	mov    $0x3e7,%r12d
   9f496:	e9 03 ff ff ff       	jmp    9f39e <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x382e>
   9f49b:	41 bc 02 00 00 00    	mov    $0x2,%r12d
   9f4a1:	e9 f8 fe ff ff       	jmp    9f39e <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x382e>
   9f4a6:	41 bc 13 00 00 00    	mov    $0x13,%r12d
   9f4ac:	e9 ed fe ff ff       	jmp    9f39e <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x382e>
   9f4b1:	41 bc 0a 00 00 00    	mov    $0xa,%r12d
   9f4b7:	e9 e2 fe ff ff       	jmp    9f39e <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x382e>
   9f4bc:	41 bc 17 00 00 00    	mov    $0x17,%r12d
   9f4c2:	e9 d7 fe ff ff       	jmp    9f39e <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x382e>
   9f4c7:	4c 8d 3d aa 75 07 01 	lea    0x10775aa(%rip),%r15        # 1116a78 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x107af08>
   9f4ce:	44 8b 6d a0          	mov    -0x60(%rbp),%r13d
   9f4d2:	44 8b 75 a4          	mov    -0x5c(%rbp),%r14d
   9f4d6:	41 83 3f 04          	cmpl   $0x4,(%r15)
   9f4da:	44 89 6b 04          	mov    %r13d,0x4(%rbx)
   9f4de:	44 89 73 08          	mov    %r14d,0x8(%rbx)
   9f4e2:	0f 8f ea 01 00 00    	jg     9f6d2 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x3b62>
   9f4e8:	41 81 fd 70 01 00 00 	cmp    $0x170,%r13d
   9f4ef:	0f 84 47 02 00 00    	je     9f73c <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x3bcc>
   9f4f5:	0f 87 55 01 00 00    	ja     9f650 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x3ae0>
   9f4fb:	41 81 fd 30 01 00 00 	cmp    $0x130,%r13d
   9f502:	0f 84 3f 02 00 00    	je     9f747 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x3bd7>
   9f508:	0f 86 02 01 00 00    	jbe    9f610 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x3aa0>
   9f50e:	41 81 fd 60 01 00 00 	cmp    $0x160,%r13d
   9f515:	0f 84 42 02 00 00    	je     9f75d <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x3bed>
   9f51b:	0f 86 d0 00 00 00    	jbe    9f5f1 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x3a81>
   9f521:	41 8b 07             	mov    (%r15),%eax
   9f524:	85 c0                	test   %eax,%eax
   9f526:	7e 56                	jle    9f57e <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x3a0e>
   9f528:	48 8d 3d 31 75 07 01 	lea    0x1077531(%rip),%rdi        # 1116a60 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x107aef0>
   9f52f:	e8 8c 22 0f 00       	call   1917c0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xf5c50>
   9f534:	bf ba 00 00 00       	mov    $0xba,%edi
   9f539:	31 c0                	xor    %eax,%eax
   9f53b:	f3 0f 11 45 8c       	movss  %xmm0,-0x74(%rbp)
   9f540:	e8 6b 01 f8 ff       	call   1f6b0 <syscall@plt>
   9f545:	f3 0f 10 45 8c       	movss  -0x74(%rbp),%xmm0
   9f54a:	f3 0f 59 05 f6 8f 0f 	mulss  0xf8ff6(%rip),%xmm0        # 198548 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfc9d8>
   9f551:	00 
   9f552:	41 b8 ff 04 00 00    	mov    $0x4ff,%r8d
   9f558:	48 89 c2             	mov    %rax,%rdx
   9f55b:	48 8d 0d 4c 87 10 00 	lea    0x10874c(%rip),%rcx        # 1a7cae <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x10c13e>
   9f562:	48 8d 35 17 92 0f 00 	lea    0xf9217(%rip),%rsi        # 198780 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfcc10>
   9f569:	b8 01 00 00 00       	mov    $0x1,%eax
   9f56e:	48 8d 3d 9b 8e 0f 00 	lea    0xf8e9b(%rip),%rdi        # 198410 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfc8a0>
   9f575:	f3 0f 5a c0          	cvtss2sd %xmm0,%xmm0
   9f579:	e8 82 4b 09 00       	call   134100 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x98590>
   9f57e:	c7 03 ff ff ff ff    	movl   $0xffffffff,(%rbx)
   9f584:	0f 1f 40 00          	nopl   0x0(%rax)
   9f588:	8b 73 08             	mov    0x8(%rbx),%esi
   9f58b:	8b 7b 04             	mov    0x4(%rbx),%edi
   9f58e:	48 8d 55 b0          	lea    -0x50(%rbp),%rdx
   9f592:	e8 d9 ab 0a 00       	call   14a170 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xae600>
   9f597:	85 c0                	test   %eax,%eax
   9f599:	0f 85 26 01 00 00    	jne    9f6c5 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x3b55>
   9f59f:	48 8b 45 b8          	mov    -0x48(%rbp),%rax
   9f5a3:	45 31 e4             	xor    %r12d,%r12d
   9f5a6:	48 89 43 0c          	mov    %rax,0xc(%rbx)
   9f5aa:	e9 ef fd ff ff       	jmp    9f39e <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x382e>
   9f5af:	41 bc 11 00 00 00    	mov    $0x11,%r12d
   9f5b5:	e9 e4 fd ff ff       	jmp    9f39e <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x382e>
   9f5ba:	41 bc 04 00 00 00    	mov    $0x4,%r12d
   9f5c0:	e9 d9 fd ff ff       	jmp    9f39e <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x382e>
   9f5c5:	41 bc 1b 00 00 00    	mov    $0x1b,%r12d
   9f5cb:	e9 ce fd ff ff       	jmp    9f39e <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x382e>
   9f5d0:	41 bc 14 00 00 00    	mov    $0x14,%r12d
   9f5d6:	e9 c3 fd ff ff       	jmp    9f39e <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x382e>
   9f5db:	41 bc 03 00 00 00    	mov    $0x3,%r12d
   9f5e1:	e9 b8 fd ff ff       	jmp    9f39e <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x382e>
   9f5e6:	41 bc 10 00 00 00    	mov    $0x10,%r12d
   9f5ec:	e9 ad fd ff ff       	jmp    9f39e <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x382e>
   9f5f1:	41 83 e5 ef          	and    $0xffffffef,%r13d
   9f5f5:	41 81 fd 40 01 00 00 	cmp    $0x140,%r13d
   9f5fc:	0f 85 1f ff ff ff    	jne    9f521 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x39b1>
   9f602:	c7 03 08 00 00 00    	movl   $0x8,(%rbx)
   9f608:	e9 7b ff ff ff       	jmp    9f588 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x3a18>
   9f60d:	0f 1f 00             	nopl   (%rax)
   9f610:	41 81 fd 10 01 00 00 	cmp    $0x110,%r13d
   9f617:	74 0f                	je     9f628 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x3ab8>
   9f619:	76 1d                	jbe    9f638 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x3ac8>
   9f61b:	41 81 fd 20 01 00 00 	cmp    $0x120,%r13d
   9f622:	0f 85 f9 fe ff ff    	jne    9f521 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x39b1>
   9f628:	c7 03 06 00 00 00    	movl   $0x6,(%rbx)
   9f62e:	e9 55 ff ff ff       	jmp    9f588 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x3a18>
   9f633:	0f 1f 44 00 00       	nopl   0x0(%rax,%rax,1)
   9f638:	41 81 fd 00 01 00 00 	cmp    $0x100,%r13d
   9f63f:	75 47                	jne    9f688 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x3b18>
   9f641:	c7 03 05 00 00 00    	movl   $0x5,(%rbx)
   9f647:	e9 3c ff ff ff       	jmp    9f588 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x3a18>
   9f64c:	0f 1f 40 00          	nopl   0x0(%rax)
   9f650:	41 81 fd a0 01 00 00 	cmp    $0x1a0,%r13d
   9f657:	0f 84 f5 00 00 00    	je     9f752 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x3be2>
   9f65d:	76 41                	jbe    9f6a0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x3b30>
   9f65f:	41 81 fd b0 01 00 00 	cmp    $0x1b0,%r13d
   9f666:	0f 84 e6 00 00 00    	je     9f752 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x3be2>
   9f66c:	41 81 fd 23 00 00 e0 	cmp    $0xe0000023,%r13d
   9f673:	0f 85 a8 fe ff ff    	jne    9f521 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x39b1>
   9f679:	c7 03 0e 00 00 00    	movl   $0xe,(%rbx)
   9f67f:	e9 04 ff ff ff       	jmp    9f588 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x3a18>
   9f684:	0f 1f 40 00          	nopl   0x0(%rax)
   9f688:	41 83 e5 ef          	and    $0xffffffef,%r13d
   9f68c:	41 81 fd e0 00 00 00 	cmp    $0xe0,%r13d
   9f693:	74 ac                	je     9f641 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x3ad1>
   9f695:	e9 87 fe ff ff       	jmp    9f521 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x39b1>
   9f69a:	66 0f 1f 44 00 00    	nopw   0x0(%rax,%rax,1)
   9f6a0:	41 81 fd 80 01 00 00 	cmp    $0x180,%r13d
   9f6a7:	0f 84 bb 00 00 00    	je     9f768 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x3bf8>
   9f6ad:	41 81 fd 90 01 00 00 	cmp    $0x190,%r13d
   9f6b4:	0f 85 67 fe ff ff    	jne    9f521 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x39b1>
   9f6ba:	c7 03 0b 00 00 00    	movl   $0xb,(%rbx)
   9f6c0:	e9 c3 fe ff ff       	jmp    9f588 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x3a18>
   9f6c5:	48 c7 43 0c ff ff ff 	movq   $0xffffffffffffffff,0xc(%rbx)
   9f6cc:	ff 
   9f6cd:	e9 cc fc ff ff       	jmp    9f39e <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x382e>
   9f6d2:	48 8d 3d 87 73 07 01 	lea    0x1077387(%rip),%rdi        # 1116a60 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x107aef0>
   9f6d9:	e8 e2 20 0f 00       	call   1917c0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xf5c50>
   9f6de:	bf ba 00 00 00       	mov    $0xba,%edi
   9f6e3:	31 c0                	xor    %eax,%eax
   9f6e5:	f3 0f 11 45 8c       	movss  %xmm0,-0x74(%rbp)
   9f6ea:	e8 c1 ff f7 ff       	call   1f6b0 <syscall@plt>
   9f6ef:	f3 0f 10 45 8c       	movss  -0x74(%rbp),%xmm0
   9f6f4:	48 83 ec 08          	sub    $0x8,%rsp
   9f6f8:	45 89 e9             	mov    %r13d,%r9d
   9f6fb:	f3 0f 59 05 45 8e 0f 	mulss  0xf8e45(%rip),%xmm0        # 198548 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfc9d8>
   9f702:	00 
   9f703:	41 56                	push   %r14
   9f705:	48 89 c2             	mov    %rax,%rdx
   9f708:	48 8d 0d 9f 85 10 00 	lea    0x10859f(%rip),%rcx        # 1a7cae <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x10c13e>
   9f70f:	41 b8 af 04 00 00    	mov    $0x4af,%r8d
   9f715:	48 8d 35 75 8c 0f 00 	lea    0xf8c75(%rip),%rsi        # 198391 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfc821>
   9f71c:	b8 01 00 00 00       	mov    $0x1,%eax
   9f721:	48 8d 3d 98 b5 0f 00 	lea    0xfb598(%rip),%rdi        # 19acc0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xff150>
   9f728:	f3 0f 5a c0          	cvtss2sd %xmm0,%xmm0
   9f72c:	e8 cf 49 09 00       	call   134100 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x98590>
   9f731:	5a                   	pop    %rdx
   9f732:	44 8b 6d a0          	mov    -0x60(%rbp),%r13d
   9f736:	59                   	pop    %rcx
   9f737:	e9 ac fd ff ff       	jmp    9f4e8 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x3978>
   9f73c:	c7 03 0a 00 00 00    	movl   $0xa,(%rbx)
   9f742:	e9 41 fe ff ff       	jmp    9f588 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x3a18>
   9f747:	c7 03 07 00 00 00    	movl   $0x7,(%rbx)
   9f74d:	e9 36 fe ff ff       	jmp    9f588 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x3a18>
   9f752:	c7 03 0d 00 00 00    	movl   $0xd,(%rbx)
   9f758:	e9 2b fe ff ff       	jmp    9f588 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x3a18>
   9f75d:	c7 03 09 00 00 00    	movl   $0x9,(%rbx)
   9f763:	e9 20 fe ff ff       	jmp    9f588 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x3a18>
   9f768:	c7 03 0c 00 00 00    	movl   $0xc,(%rbx)
   9f76e:	e9 15 fe ff ff       	jmp    9f588 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x3a18>
   9f773:	66 2e 0f 1f 84 00 00 	cs nopw 0x0(%rax,%rax,1)
   9f77a:	00 00 00 
   9f77d:	0f 1f 00             	nopl   (%rax)
   9f780:	55                   	push   %rbp
   9f781:	41 89 f0             	mov    %esi,%r8d
   9f784:	41 89 d1             	mov    %edx,%r9d
   9f787:	49 89 ca             	mov    %rcx,%r10
   9f78a:	48 8d 35 ef 8d 10 00 	lea    0x108def(%rip),%rsi        # 1a8580 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x10ca10>
   9f791:	b9 6c 00 00 00       	mov    $0x6c,%ecx
   9f796:	31 d2                	xor    %edx,%edx
   9f798:	48 89 e5             	mov    %rsp,%rbp
   9f79b:	48 81 ec e8 02 00 00 	sub    $0x2e8,%rsp
   9f7a2:	48 8d bd a0 fc ff ff 	lea    -0x360(%rbp),%rdi
   9f7a9:	48 8d 85 a0 fc ff ff 	lea    -0x360(%rbp),%rax
   9f7b0:	f3 48 a5             	rep movsq %ds:(%rsi),%es:(%rdi)
   9f7b3:	eb 0f                	jmp    9f7c4 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x3c54>
   9f7b5:	0f 1f 00             	nopl   (%rax)
   9f7b8:	83 c2 01             	add    $0x1,%edx
   9f7bb:	48 83 c0 0c          	add    $0xc,%rax
   9f7bf:	83 fa 48             	cmp    $0x48,%edx
   9f7c2:	74 24                	je     9f7e8 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x3c78>
   9f7c4:	44 39 00             	cmp    %r8d,(%rax)
   9f7c7:	75 ef                	jne    9f7b8 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x3c48>
   9f7c9:	44 39 48 04          	cmp    %r9d,0x4(%rax)
   9f7cd:	75 e9                	jne    9f7b8 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x3c48>
   9f7cf:	48 63 d2             	movslq %edx,%rdx
   9f7d2:	48 8d 04 52          	lea    (%rdx,%rdx,2),%rax
   9f7d6:	8b 84 85 a8 fc ff ff 	mov    -0x358(%rbp,%rax,4),%eax
   9f7dd:	41 89 02             	mov    %eax,(%r10)
   9f7e0:	31 c0                	xor    %eax,%eax
   9f7e2:	c9                   	leave
   9f7e3:	c3                   	ret
   9f7e4:	0f 1f 40 00          	nopl   0x0(%rax)
   9f7e8:	41 c7 02 ff ff ff ff 	movl   $0xffffffff,(%r10)
   9f7ef:	31 c0                	xor    %eax,%eax
   9f7f1:	c9                   	leave
   9f7f2:	c3                   	ret
   9f7f3:	66 2e 0f 1f 84 00 00 	cs nopw 0x0(%rax,%rax,1)
   9f7fa:	00 00 00 
   9f7fd:	0f 1f 00             	nopl   (%rax)
   9f800:	55                   	push   %rbp
   9f801:	48 89 e5             	mov    %rsp,%rbp
   9f804:	41 55                	push   %r13
   9f806:	49 89 d5             	mov    %rdx,%r13
   9f809:	41 54                	push   %r12
   9f80b:	53                   	push   %rbx
   9f80c:	48 89 f3             	mov    %rsi,%rbx
   9f80f:	48 83 ec 18          	sub    $0x18,%rsp
   9f813:	8b 86 1c 07 00 00    	mov    0x71c(%rsi),%eax
   9f819:	85 c0                	test   %eax,%eax
   9f81b:	75 38                	jne    9f855 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x3ce5>
   9f81d:	4c 8d a6 20 07 00 00 	lea    0x720(%rsi),%r12
   9f824:	0f 1f 40 00          	nopl   0x0(%rax)
   9f828:	31 d2                	xor    %edx,%edx
   9f82a:	be 01 00 00 00       	mov    $0x1,%esi
   9f82f:	4c 89 e7             	mov    %r12,%rdi
   9f832:	e8 f9 1f 0f 00       	call   191830 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xf5cc0>
   9f837:	85 c0                	test   %eax,%eax
   9f839:	75 ed                	jne    9f828 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x3cb8>
   9f83b:	8b 83 1c 07 00 00    	mov    0x71c(%rbx),%eax
   9f841:	85 c0                	test   %eax,%eax
   9f843:	74 53                	je     9f898 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x3d28>
   9f845:	31 f6                	xor    %esi,%esi
   9f847:	4c 89 e7             	mov    %r12,%rdi
   9f84a:	8b 83 20 07 00 00    	mov    0x720(%rbx),%eax
   9f850:	e8 eb 1f 0f 00       	call   191840 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xf5cd0>
   9f855:	44 8b a3 24 07 00 00 	mov    0x724(%rbx),%r12d
   9f85c:	45 85 e4             	test   %r12d,%r12d
   9f85f:	75 7f                	jne    9f8e0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x3d70>
   9f861:	8b 83 0c 07 00 00    	mov    0x70c(%rbx),%eax
   9f867:	83 e0 ef             	and    $0xffffffef,%eax
   9f86a:	3d a0 01 00 00       	cmp    $0x1a0,%eax
   9f86f:	75 0d                	jne    9f87e <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x3d0e>
   9f871:	83 bb 10 07 00 00 0b 	cmpl   $0xb,0x710(%rbx)
   9f878:	0f 84 e2 00 00 00    	je     9f960 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x3df0>
   9f87e:	41 c6 45 00 00       	movb   $0x0,0x0(%r13)
   9f883:	48 8d 65 e8          	lea    -0x18(%rbp),%rsp
   9f887:	44 89 e0             	mov    %r12d,%eax
   9f88a:	5b                   	pop    %rbx
   9f88b:	41 5c                	pop    %r12
   9f88d:	41 5d                	pop    %r13
   9f88f:	5d                   	pop    %rbp
   9f890:	c3                   	ret
   9f891:	0f 1f 80 00 00 00 00 	nopl   0x0(%rax)
   9f898:	48 8b bb d8 56 02 00 	mov    0x256d8(%rbx),%rdi
   9f89f:	b8 03 00 00 00       	mov    $0x3,%eax
   9f8a4:	48 85 ff             	test   %rdi,%rdi
   9f8a7:	74 21                	je     9f8ca <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x3d5a>
   9f8a9:	48 8b 57 20          	mov    0x20(%rdi),%rdx
   9f8ad:	48 85 d2             	test   %rdx,%rdx
   9f8b0:	74 18                	je     9f8ca <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x3d5a>
   9f8b2:	48 8b 8a 98 00 00 00 	mov    0x98(%rdx),%rcx
   9f8b9:	48 85 c9             	test   %rcx,%rcx
   9f8bc:	74 0c                	je     9f8ca <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x3d5a>
   9f8be:	48 8d 93 08 07 00 00 	lea    0x708(%rbx),%rdx
   9f8c5:	48 89 de             	mov    %rbx,%rsi
   9f8c8:	ff d1                	call   *%rcx
   9f8ca:	89 83 24 07 00 00    	mov    %eax,0x724(%rbx)
   9f8d0:	c7 83 1c 07 00 00 01 	movl   $0x1,0x71c(%rbx)
   9f8d7:	00 00 00 
   9f8da:	e9 66 ff ff ff       	jmp    9f845 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x3cd5>
   9f8df:	90                   	nop
   9f8e0:	48 8d 05 91 71 07 01 	lea    0x1077191(%rip),%rax        # 1116a78 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x107af08>
   9f8e7:	83 38 01             	cmpl   $0x1,(%rax)
   9f8ea:	7e 97                	jle    9f883 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x3d13>
   9f8ec:	48 8d 3d 6d 71 07 01 	lea    0x107716d(%rip),%rdi        # 1116a60 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x107aef0>
   9f8f3:	e8 c8 1e 0f 00       	call   1917c0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xf5c50>
   9f8f8:	bf ba 00 00 00       	mov    $0xba,%edi
   9f8fd:	31 c0                	xor    %eax,%eax
   9f8ff:	f3                   	repz
