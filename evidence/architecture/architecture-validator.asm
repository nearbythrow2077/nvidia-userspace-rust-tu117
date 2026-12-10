
/usr/lib/x86_64-linux-gnu/libnvidia-ml.so.595.99.02:     file format elf64-x86-64


Disassembly of section .text:

0000000000092940 <nvmlDeviceGetHandleBySerial@@Base+0x1e0>:
   92940:	55                   	push   %rbp
   92941:	48 89 e5             	mov    %rsp,%rbp
   92944:	41 55                	push   %r13
   92946:	41 54                	push   %r12
   92948:	53                   	push   %rbx
   92949:	48 83 ec 18          	sub    $0x18,%rsp
   9294d:	48 85 ff             	test   %rdi,%rdi
   92950:	0f 84 02 01 00 00    	je     92a58 <nvmlDeviceGetHandleBySerial@@Base+0x2f8>
   92956:	80 3f 01             	cmpb   $0x1,(%rdi)
   92959:	48 89 fb             	mov    %rdi,%rbx
   9295c:	49 89 f4             	mov    %rsi,%r12
   9295f:	74 32                	je     92993 <nvmlDeviceGetHandleBySerial@@Base+0x233>
   92961:	8b 47 14             	mov    0x14(%rdi),%eax
   92964:	41 bd 02 00 00 00    	mov    $0x2,%r13d
   9296a:	85 c0                	test   %eax,%eax
   9296c:	0f 84 d4 00 00 00    	je     92a46 <nvmlDeviceGetHandleBySerial@@Base+0x2e6>
   92972:	8b 77 1c             	mov    0x1c(%rdi),%esi
   92975:	85 f6                	test   %esi,%esi
   92977:	0f 85 c9 00 00 00    	jne    92a46 <nvmlDeviceGetHandleBySerial@@Base+0x2e6>
   9297d:	8b 4f 10             	mov    0x10(%rdi),%ecx
   92980:	85 c9                	test   %ecx,%ecx
   92982:	0f 84 be 00 00 00    	je     92a46 <nvmlDeviceGetHandleBySerial@@Base+0x2e6>
   92988:	48 83 7f 20 00       	cmpq   $0x0,0x20(%rdi)
   9298d:	0f 84 b3 00 00 00    	je     92a46 <nvmlDeviceGetHandleBySerial@@Base+0x2e6>
   92993:	4d 85 e4             	test   %r12,%r12
   92996:	0f 84 bc 00 00 00    	je     92a58 <nvmlDeviceGetHandleBySerial@@Base+0x2f8>
   9299c:	8b 83 1c 07 00 00    	mov    0x71c(%rbx),%eax
   929a2:	85 c0                	test   %eax,%eax
   929a4:	75 79                	jne    92a1f <nvmlDeviceGetHandleBySerial@@Base+0x2bf>
   929a6:	4c 8d ab 20 07 00 00 	lea    0x720(%rbx),%r13
   929ad:	0f 1f 00             	nopl   (%rax)
   929b0:	31 d2                	xor    %edx,%edx
   929b2:	be 01 00 00 00       	mov    $0x1,%esi
   929b7:	4c 89 ef             	mov    %r13,%rdi
   929ba:	e8 71 ee 0f 00       	call   191830 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xf5cc0>
   929bf:	85 c0                	test   %eax,%eax
   929c1:	75 ed                	jne    929b0 <nvmlDeviceGetHandleBySerial@@Base+0x250>
   929c3:	8b 83 1c 07 00 00    	mov    0x71c(%rbx),%eax
   929c9:	85 c0                	test   %eax,%eax
   929cb:	75 42                	jne    92a0f <nvmlDeviceGetHandleBySerial@@Base+0x2af>
   929cd:	48 8b bb d8 56 02 00 	mov    0x256d8(%rbx),%rdi
   929d4:	b8 03 00 00 00       	mov    $0x3,%eax
   929d9:	48 85 ff             	test   %rdi,%rdi
   929dc:	74 21                	je     929ff <nvmlDeviceGetHandleBySerial@@Base+0x29f>
   929de:	48 8b 57 20          	mov    0x20(%rdi),%rdx
   929e2:	48 85 d2             	test   %rdx,%rdx
   929e5:	74 18                	je     929ff <nvmlDeviceGetHandleBySerial@@Base+0x29f>
   929e7:	48 8b 8a 98 00 00 00 	mov    0x98(%rdx),%rcx
   929ee:	48 85 c9             	test   %rcx,%rcx
   929f1:	74 0c                	je     929ff <nvmlDeviceGetHandleBySerial@@Base+0x29f>
   929f3:	48 8d 93 08 07 00 00 	lea    0x708(%rbx),%rdx
   929fa:	48 89 de             	mov    %rbx,%rsi
   929fd:	ff d1                	call   *%rcx
   929ff:	89 83 24 07 00 00    	mov    %eax,0x724(%rbx)
   92a05:	c7 83 1c 07 00 00 01 	movl   $0x1,0x71c(%rbx)
   92a0c:	00 00 00 
   92a0f:	31 f6                	xor    %esi,%esi
   92a11:	4c 89 ef             	mov    %r13,%rdi
   92a14:	8b 83 20 07 00 00    	mov    0x720(%rbx),%eax
   92a1a:	e8 21 ee 0f 00       	call   191840 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xf5cd0>
   92a1f:	44 8b ab 24 07 00 00 	mov    0x724(%rbx),%r13d
   92a26:	45 85 ed             	test   %r13d,%r13d
   92a29:	75 45                	jne    92a70 <nvmlDeviceGetHandleBySerial@@Base+0x310>
   92a2b:	8b 83 08 07 00 00    	mov    0x708(%rbx),%eax
   92a31:	8d 50 fb             	lea    -0x5(%rax),%edx
   92a34:	83 e8 03             	sub    $0x3,%eax
   92a37:	83 fa 09             	cmp    $0x9,%edx
   92a3a:	ba ff ff ff ff       	mov    $0xffffffff,%edx
   92a3f:	0f 43 c2             	cmovae %edx,%eax
   92a42:	41 89 04 24          	mov    %eax,(%r12)
   92a46:	48 8d 65 e8          	lea    -0x18(%rbp),%rsp
   92a4a:	44 89 e8             	mov    %r13d,%eax
   92a4d:	5b                   	pop    %rbx
   92a4e:	41 5c                	pop    %r12
   92a50:	41 5d                	pop    %r13
   92a52:	5d                   	pop    %rbp
   92a53:	c3                   	ret
   92a54:	0f 1f 40 00          	nopl   0x0(%rax)
   92a58:	48 8d 65 e8          	lea    -0x18(%rbp),%rsp
   92a5c:	41 bd 02 00 00 00    	mov    $0x2,%r13d
   92a62:	5b                   	pop    %rbx
   92a63:	44 89 e8             	mov    %r13d,%eax
   92a66:	41 5c                	pop    %r12
   92a68:	41 5d                	pop    %r13
   92a6a:	5d                   	pop    %rbp
   92a6b:	c3                   	ret
   92a6c:	0f 1f 40 00          	nopl   0x0(%rax)
   92a70:	48 8d 05 01 40 08 01 	lea    0x1084001(%rip),%rax        # 1116a78 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x107af08>
   92a77:	83 38 01             	cmpl   $0x1,(%rax)
   92a7a:	7e ca                	jle    92a46 <nvmlDeviceGetHandleBySerial@@Base+0x2e6>
   92a7c:	48 8d 3d dd 3f 08 01 	lea    0x1083fdd(%rip),%rdi        # 1116a60 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x107aef0>
   92a83:	e8 38 ed 0f 00       	call   1917c0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xf5c50>
   92a88:	bf ba 00 00 00       	mov    $0xba,%edi
   92a8d:	31 c0                	xor    %eax,%eax
   92a8f:	f3 0f 11 45 dc       	movss  %xmm0,-0x24(%rbp)
   92a94:	e8 17 cc f8 ff       	call   1f6b0 <syscall@plt>
   92a99:	f3 0f 10 45 dc       	movss  -0x24(%rbp),%xmm0
   92a9e:	41 55                	push   %r13
   92aa0:	4c 8d 0d 29 43 11 00 	lea    0x114329(%rip),%r9        # 1a6dd0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x10b260>
   92aa7:	f3 0f 59 05 99 5a 10 	mulss  0x105a99(%rip),%xmm0        # 198548 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfc9d8>
   92aae:	00 
   92aaf:	68 19 3a 00 00       	push   $0x3a19
   92ab4:	48 89 c2             	mov    %rax,%rdx
   92ab7:	41 b8 19 3a 00 00    	mov    $0x3a19,%r8d
   92abd:	48 8d 0d 4c 8f 10 00 	lea    0x108f4c(%rip),%rcx        # 19ba10 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xffea0>
   92ac4:	48 8d 35 44 32 15 00 	lea    0x153244(%rip),%rsi        # 1e5d0f <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x14a19f>
   92acb:	b8 01 00 00 00       	mov    $0x1,%eax
   92ad0:	48 8d 3d 89 5b 10 00 	lea    0x105b89(%rip),%rdi        # 198660 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfcaf0>
   92ad7:	f3 0f 5a c0          	cvtss2sd %xmm0,%xmm0
   92adb:	e8 20 16 0a 00       	call   134100 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x98590>
   92ae0:	58                   	pop    %rax
   92ae1:	5a                   	pop    %rdx
   92ae2:	e9 5f ff ff ff       	jmp    92a46 <nvmlDeviceGetHandleBySerial@@Base+0x2e6>
   92ae7:	66 0f 1f 84 00 00 00 	nopw   0x0(%rax,%rax,1)
   92aee:	00 00 
