
/usr/lib/x86_64-linux-gnu/libnvidia-ml.so.595.99.02:     file format elf64-x86-64


Disassembly of section .text:

000000000010c900 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x70d90>:
  10c900:	55                   	push   rbp
  10c901:	b9 41 00 00 00       	mov    ecx,0x41
  10c906:	31 c0                	xor    eax,eax
  10c908:	48 89 e5             	mov    rbp,rsp
  10c90b:	41 57                	push   r15
  10c90d:	41 56                	push   r14
  10c90f:	4c 8d b5 c0 fd ff ff 	lea    r14,[rbp-0x240]
  10c916:	41 55                	push   r13
  10c918:	49 89 fd             	mov    r13,rdi
  10c91b:	4c 89 f7             	mov    rdi,r14
  10c91e:	41 54                	push   r12
  10c920:	49 89 f4             	mov    r12,rsi
  10c923:	53                   	push   rbx
  10c924:	48 89 d3             	mov    rbx,rdx
  10c927:	48 81 ec 38 02 00 00 	sub    rsp,0x238
  10c92e:	f3 48 ab             	rep stos QWORD PTR es:[rdi],rax
  10c931:	48 85 f6             	test   rsi,rsi
  10c934:	74 08                	je     10c93e <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x70dce>
  10c936:	80 3e 01             	cmp    BYTE PTR [rsi],0x1
  10c939:	74 03                	je     10c93e <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x70dce>
  10c93b:	8b 46 14             	mov    eax,DWORD PTR [rsi+0x14]
  10c93e:	41 8b 84 24 50 52 02 	mov    eax,DWORD PTR [r12+0x25250]
  10c945:	00 
  10c946:	85 c0                	test   eax,eax
  10c948:	75 43                	jne    10c98d <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x70e1d>
  10c94a:	4d 8d bc 24 54 52 02 	lea    r15,[r12+0x25254]
  10c951:	00 
  10c952:	66 0f 1f 44 00 00    	nop    WORD PTR [rax+rax*1+0x0]
  10c958:	31 d2                	xor    edx,edx
  10c95a:	be 01 00 00 00       	mov    esi,0x1
  10c95f:	4c 89 ff             	mov    rdi,r15
  10c962:	e8 c9 4e 08 00       	call   191830 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xf5cc0>
  10c967:	85 c0                	test   eax,eax
  10c969:	75 ed                	jne    10c958 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x70de8>
  10c96b:	41 8b 84 24 50 52 02 	mov    eax,DWORD PTR [r12+0x25250]
  10c972:	00 
  10c973:	85 c0                	test   eax,eax
  10c975:	0f 84 85 01 00 00    	je     10cb00 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x70f90>
  10c97b:	31 f6                	xor    esi,esi
  10c97d:	4c 89 ff             	mov    rdi,r15
  10c980:	41 8b 84 24 54 52 02 	mov    eax,DWORD PTR [r12+0x25254]
  10c987:	00 
  10c988:	e8 b3 4e 08 00       	call   191840 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xf5cd0>
  10c98d:	45 8b bc 24 58 52 02 	mov    r15d,DWORD PTR [r12+0x25258]
  10c994:	00 
  10c995:	45 85 ff             	test   r15d,r15d
  10c998:	0f 85 12 01 00 00    	jne    10cab0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x70f40>
  10c99e:	8b 03                	mov    eax,DWORD PTR [rbx]
  10c9a0:	83 f8 02             	cmp    eax,0x2
  10c9a3:	0f 84 47 03 00 00    	je     10ccf0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x71180>
  10c9a9:	77 35                	ja     10c9e0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x70e70>
  10c9ab:	85 c0                	test   eax,eax
  10c9ad:	0f 84 25 01 00 00    	je     10cad8 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x70f68>
  10c9b3:	41 8b 84 24 4c 52 02 	mov    eax,DWORD PTR [r12+0x2524c]
  10c9ba:	00 
  10c9bb:	c7 85 c8 fd ff ff 02 	mov    DWORD PTR [rbp-0x238],0x2
  10c9c2:	00 00 00 
  10c9c5:	a8 02                	test   al,0x2
  10c9c7:	75 45                	jne    10ca0e <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x70e9e>
  10c9c9:	c7 85 c8 fd ff ff 01 	mov    DWORD PTR [rbp-0x238],0x1
  10c9d0:	00 00 00 
  10c9d3:	ba 01 00 00 00       	mov    edx,0x1
  10c9d8:	eb 26                	jmp    10ca00 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x70e90>
  10c9da:	66 0f 1f 44 00 00    	nop    WORD PTR [rax+rax*1+0x0]
  10c9e0:	83 f8 03             	cmp    eax,0x3
  10c9e3:	0f 85 0f 01 00 00    	jne    10caf8 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x70f88>
  10c9e9:	c7 85 c8 fd ff ff 08 	mov    DWORD PTR [rbp-0x238],0x8
  10c9f0:	00 00 00 
  10c9f3:	41 8b 84 24 4c 52 02 	mov    eax,DWORD PTR [r12+0x2524c]
  10c9fa:	00 
  10c9fb:	ba 08 00 00 00       	mov    edx,0x8
  10ca00:	41 bf 03 00 00 00    	mov    r15d,0x3
  10ca06:	85 d0                	test   eax,edx
  10ca08:	0f 84 b2 00 00 00    	je     10cac0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x70f50>
  10ca0e:	49 8b bc 24 d8 56 02 	mov    rdi,QWORD PTR [r12+0x256d8]
  10ca15:	00 
  10ca16:	c7 85 c4 fd ff ff 01 	mov    DWORD PTR [rbp-0x23c],0x1
  10ca1d:	00 00 00 
  10ca20:	48 85 ff             	test   rdi,rdi
  10ca23:	0f 84 5f 02 00 00    	je     10cc88 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x71118>
  10ca29:	48 8b 47 50          	mov    rax,QWORD PTR [rdi+0x50]
  10ca2d:	48 85 c0             	test   rax,rax
  10ca30:	0f 84 52 02 00 00    	je     10cc88 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x71118>
  10ca36:	48 8b 00             	mov    rax,QWORD PTR [rax]
  10ca39:	48 85 c0             	test   rax,rax
  10ca3c:	0f 84 46 02 00 00    	je     10cc88 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x71118>
  10ca42:	48 8d 8d b8 fd ff ff 	lea    rcx,[rbp-0x248]
  10ca49:	ba 80 20 00 00       	mov    edx,0x2080
  10ca4e:	4c 89 e6             	mov    rsi,r12
  10ca51:	ff d0                	call   rax
  10ca53:	41 89 c7             	mov    r15d,eax
  10ca56:	85 c0                	test   eax,eax
  10ca58:	0f 85 30 02 00 00    	jne    10cc8e <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x7111e>
  10ca5e:	48 83 ec 08          	sub    rsp,0x8
  10ca62:	49 8b 7d 10          	mov    rdi,QWORD PTR [r13+0x10]
  10ca66:	4d 89 f0             	mov    r8,r14
  10ca69:	b9 64 90 80 20       	mov    ecx,0x20809064
  10ca6e:	48 8d 05 8b 3d 17 00 	lea    rax,[rip+0x173d8b]        # 280800 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x1e4c90>
  10ca75:	8b 95 b8 fd ff ff    	mov    edx,DWORD PTR [rbp-0x248]
  10ca7b:	41 b9 08 02 00 00    	mov    r9d,0x208
  10ca81:	8b b0 8c 00 00 00    	mov    esi,DWORD PTR [rax+0x8c]
  10ca87:	6a 00                	push   0x0
  10ca89:	e8 f2 fc f8 ff       	call   9c780 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xc10>
  10ca8e:	41 89 c7             	mov    r15d,eax
  10ca91:	58                   	pop    rax
  10ca92:	5a                   	pop    rdx
  10ca93:	41 83 ff 66          	cmp    r15d,0x66
  10ca97:	0f 87 83 02 00 00    	ja     10cd20 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x711b0>
  10ca9d:	48 8d 15 c8 17 0c 00 	lea    rdx,[rip+0xc17c8]        # 1ce26c <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x1326fc>
  10caa4:	44 89 f8             	mov    eax,r15d
  10caa7:	48 63 04 82          	movsxd rax,DWORD PTR [rdx+rax*4]
  10caab:	48 01 d0             	add    rax,rdx
  10caae:	ff e0                	jmp    rax
  10cab0:	48 8d 05 c1 9f 00 01 	lea    rax,[rip+0x1009fc1]        # 1116a78 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x107af08>
  10cab7:	83 38 01             	cmp    DWORD PTR [rax],0x1
  10caba:	0f 8f 50 01 00 00    	jg     10cc10 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x710a0>
  10cac0:	48 8d 65 d8          	lea    rsp,[rbp-0x28]
  10cac4:	44 89 f8             	mov    eax,r15d
  10cac7:	5b                   	pop    rbx
  10cac8:	41 5c                	pop    r12
  10caca:	41 5d                	pop    r13
  10cacc:	41 5e                	pop    r14
  10cace:	41 5f                	pop    r15
  10cad0:	5d                   	pop    rbp
  10cad1:	c3                   	ret
  10cad2:	66 0f 1f 44 00 00    	nop    WORD PTR [rax+rax*1+0x0]
  10cad8:	c7 85 c8 fd ff ff 01 	mov    DWORD PTR [rbp-0x238],0x1
  10cadf:	00 00 00 
  10cae2:	41 8b 84 24 4c 52 02 	mov    eax,DWORD PTR [r12+0x2524c]
  10cae9:	00 
  10caea:	ba 01 00 00 00       	mov    edx,0x1
  10caef:	e9 0c ff ff ff       	jmp    10ca00 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x70e90>
  10caf4:	0f 1f 40 00          	nop    DWORD PTR [rax+0x0]
  10caf8:	41 bf 02 00 00 00    	mov    r15d,0x2
  10cafe:	eb c0                	jmp    10cac0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x70f50>
  10cb00:	48 c7 85 b8 fd ff ff 	mov    QWORD PTR [rbp-0x248],0x0
  10cb07:	00 00 00 00 
  10cb0b:	41 80 3c 24 01       	cmp    BYTE PTR [r12],0x1
  10cb10:	74 05                	je     10cb17 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x70fa7>
  10cb12:	41 8b 44 24 14       	mov    eax,DWORD PTR [r12+0x14]
  10cb17:	49 8b bc 24 d8 56 02 	mov    rdi,QWORD PTR [r12+0x256d8]
  10cb1e:	00 
  10cb1f:	48 85 ff             	test   rdi,rdi
  10cb22:	0f 84 e8 01 00 00    	je     10cd10 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x711a0>
  10cb28:	48 8b 47 50          	mov    rax,QWORD PTR [rdi+0x50]
  10cb2c:	48 85 c0             	test   rax,rax
  10cb2f:	0f 84 db 01 00 00    	je     10cd10 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x711a0>
  10cb35:	48 8b 00             	mov    rax,QWORD PTR [rax]
  10cb38:	48 85 c0             	test   rax,rax
  10cb3b:	0f 84 cf 01 00 00    	je     10cd10 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x711a0>
  10cb41:	48 8d 8d b4 fd ff ff 	lea    rcx,[rbp-0x24c]
  10cb48:	ba 80 20 00 00       	mov    edx,0x2080
  10cb4d:	4c 89 e6             	mov    rsi,r12
  10cb50:	ff d0                	call   rax
  10cb52:	41 89 c2             	mov    r10d,eax
  10cb55:	85 c0                	test   eax,eax
  10cb57:	0f 84 ce 01 00 00    	je     10cd2b <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x711bb>
  10cb5d:	48 8d 05 14 9f 00 01 	lea    rax,[rip+0x1009f14]        # 1116a78 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x107af08>
  10cb64:	83 38 01             	cmp    DWORD PTR [rax],0x1
  10cb67:	0f 8e 8a 00 00 00    	jle    10cbf7 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x71087>
  10cb6d:	48 8d 3d ec 9e 00 01 	lea    rdi,[rip+0x1009eec]        # 1116a60 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x107aef0>
  10cb74:	44 89 95 a8 fd ff ff 	mov    DWORD PTR [rbp-0x258],r10d
  10cb7b:	e8 40 4c 08 00       	call   1917c0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xf5c50>
  10cb80:	bf ba 00 00 00       	mov    edi,0xba
  10cb85:	31 c0                	xor    eax,eax
  10cb87:	f3 0f 11 85 ac fd ff 	movss  DWORD PTR [rbp-0x254],xmm0
  10cb8e:	ff 
  10cb8f:	e8 1c 2b f1 ff       	call   1f6b0 <syscall@plt>
  10cb94:	44 8b 95 a8 fd ff ff 	mov    r10d,DWORD PTR [rbp-0x258]
  10cb9b:	f3 0f 10 85 ac fd ff 	movss  xmm0,DWORD PTR [rbp-0x254]
  10cba2:	ff 
  10cba3:	4c 8d 0d 56 3f 0c 00 	lea    r9,[rip+0xc3f56]        # 1d0b00 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x134f90>
  10cbaa:	48 89 c2             	mov    rdx,rax
  10cbad:	41 b8 c0 00 00 00    	mov    r8d,0xc0
  10cbb3:	48 8d 0d 16 df 0b 00 	lea    rcx,[rip+0xbdf16]        # 1caad0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x12ef60>
  10cbba:	b8 01 00 00 00       	mov    eax,0x1
  10cbbf:	41 52                	push   r10
  10cbc1:	f3 0f 59 05 7f b9 08 	mulss  xmm0,DWORD PTR [rip+0x8b97f]        # 198548 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfc9d8>
  10cbc8:	00 
  10cbc9:	48 8d 35 3f 91 0d 00 	lea    rsi,[rip+0xd913f]        # 1e5d0f <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x14a19f>
  10cbd0:	48 8d 3d 89 ba 08 00 	lea    rdi,[rip+0x8ba89]        # 198660 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfcaf0>
  10cbd7:	68 c0 00 00 00       	push   0xc0
  10cbdc:	44 89 95 ac fd ff ff 	mov    DWORD PTR [rbp-0x254],r10d
  10cbe3:	f3 0f 5a c0          	cvtss2sd xmm0,xmm0
  10cbe7:	e8 14 75 02 00       	call   134100 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x98590>
  10cbec:	41 59                	pop    r9
  10cbee:	41 5a                	pop    r10
  10cbf0:	44 8b 95 ac fd ff ff 	mov    r10d,DWORD PTR [rbp-0x254]
  10cbf7:	45 89 94 24 58 52 02 	mov    DWORD PTR [r12+0x25258],r10d
  10cbfe:	00 
  10cbff:	41 c7 84 24 50 52 02 	mov    DWORD PTR [r12+0x25250],0x1
  10cc06:	00 01 00 00 00 
  10cc0b:	e9 6b fd ff ff       	jmp    10c97b <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x70e0b>
  10cc10:	48 8d 3d 49 9e 00 01 	lea    rdi,[rip+0x1009e49]        # 1116a60 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x107aef0>
  10cc17:	e8 a4 4b 08 00       	call   1917c0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xf5c50>
  10cc1c:	bf ba 00 00 00       	mov    edi,0xba
  10cc21:	31 c0                	xor    eax,eax
  10cc23:	f3 0f 11 85 ac fd ff 	movss  DWORD PTR [rbp-0x254],xmm0
  10cc2a:	ff 
  10cc2b:	e8 80 2a f1 ff       	call   1f6b0 <syscall@plt>
  10cc30:	f3 0f 10 85 ac fd ff 	movss  xmm0,DWORD PTR [rbp-0x254]
  10cc37:	ff 
  10cc38:	41 57                	push   r15
  10cc3a:	4c 8d 0d ff 3e 0c 00 	lea    r9,[rip+0xc3eff]        # 1d0b40 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x134fd0>
  10cc41:	f3 0f 59 05 ff b8 08 	mulss  xmm0,DWORD PTR [rip+0x8b8ff]        # 198548 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfc9d8>
  10cc48:	00 
  10cc49:	68 05 01 00 00       	push   0x105
  10cc4e:	48 89 c2             	mov    rdx,rax
  10cc51:	41 b8 05 01 00 00    	mov    r8d,0x105
  10cc57:	f3 0f 5a c0          	cvtss2sd xmm0,xmm0
  10cc5b:	48 8d 0d 6e de 0b 00 	lea    rcx,[rip+0xbde6e]        # 1caad0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x12ef60>
  10cc62:	48 8d 35 a6 90 0d 00 	lea    rsi,[rip+0xd90a6]        # 1e5d0f <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x14a19f>
  10cc69:	b8 01 00 00 00       	mov    eax,0x1
  10cc6e:	48 8d 3d eb b9 08 00 	lea    rdi,[rip+0x8b9eb]        # 198660 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfcaf0>
  10cc75:	e8 86 74 02 00       	call   134100 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x98590>
  10cc7a:	59                   	pop    rcx
  10cc7b:	5e                   	pop    rsi
  10cc7c:	e9 3f fe ff ff       	jmp    10cac0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x70f50>
  10cc81:	0f 1f 80 00 00 00 00 	nop    DWORD PTR [rax+0x0]
  10cc88:	41 bf 03 00 00 00    	mov    r15d,0x3
  10cc8e:	48 8d 05 e3 9d 00 01 	lea    rax,[rip+0x1009de3]        # 1116a78 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x107af08>
  10cc95:	83 38 01             	cmp    DWORD PTR [rax],0x1
  10cc98:	0f 8e 22 fe ff ff    	jle    10cac0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x70f50>
  10cc9e:	48 8d 3d bb 9d 00 01 	lea    rdi,[rip+0x1009dbb]        # 1116a60 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x107aef0>
  10cca5:	e8 16 4b 08 00       	call   1917c0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xf5c50>
  10ccaa:	bf ba 00 00 00       	mov    edi,0xba
  10ccaf:	31 c0                	xor    eax,eax
  10ccb1:	f3 0f 11 85 ac fd ff 	movss  DWORD PTR [rbp-0x254],xmm0
  10ccb8:	ff 
  10ccb9:	e8 f2 29 f1 ff       	call   1f6b0 <syscall@plt>
  10ccbe:	f3 0f 10 85 ac fd ff 	movss  xmm0,DWORD PTR [rbp-0x254]
  10ccc5:	ff 
  10ccc6:	41 57                	push   r15
  10ccc8:	4c 8d 0d 71 3e 0c 00 	lea    r9,[rip+0xc3e71]        # 1d0b40 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x134fd0>
  10cccf:	f3 0f 59 05 71 b8 08 	mulss  xmm0,DWORD PTR [rip+0x8b871]        # 198548 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfc9d8>
  10ccd6:	00 
  10ccd7:	68 33 01 00 00       	push   0x133
  10ccdc:	48 89 c2             	mov    rdx,rax
  10ccdf:	41 b8 33 01 00 00    	mov    r8d,0x133
  10cce5:	f3 0f 5a c0          	cvtss2sd xmm0,xmm0
  10cce9:	e9 6d ff ff ff       	jmp    10cc5b <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x710eb>
  10ccee:	66 90                	xchg   ax,ax
  10ccf0:	c7 85 c8 fd ff ff 04 	mov    DWORD PTR [rbp-0x238],0x4
  10ccf7:	00 00 00 
  10ccfa:	41 8b 84 24 4c 52 02 	mov    eax,DWORD PTR [r12+0x2524c]
  10cd01:	00 
  10cd02:	ba 04 00 00 00       	mov    edx,0x4
  10cd07:	e9 f4 fc ff ff       	jmp    10ca00 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x70e90>
  10cd0c:	0f 1f 40 00          	nop    DWORD PTR [rax+0x0]
  10cd10:	41 ba 03 00 00 00    	mov    r10d,0x3
  10cd16:	e9 42 fe ff ff       	jmp    10cb5d <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x70fed>
  10cd1b:	0f 1f 44 00 00       	nop    DWORD PTR [rax+rax*1+0x0]
  10cd20:	41 bf e7 03 00 00    	mov    r15d,0x3e7
  10cd26:	e9 95 fd ff ff       	jmp    10cac0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x70f50>
  10cd2b:	48 8d 05 ce 3a 17 00 	lea    rax,[rip+0x173ace]        # 280800 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x1e4c90>
  10cd32:	48 83 ec 08          	sub    rsp,0x8
  10cd36:	49 8b 7d 10          	mov    rdi,QWORD PTR [r13+0x10]
  10cd3a:	4c 8d 85 b8 fd ff ff 	lea    r8,[rbp-0x248]
  10cd41:	8b 95 b4 fd ff ff    	mov    edx,DWORD PTR [rbp-0x24c]
  10cd47:	41 b9 08 00 00 00    	mov    r9d,0x8
  10cd4d:	b9 09 90 80 20       	mov    ecx,0x20809009
  10cd52:	8b b0 8c 00 00 00    	mov    esi,DWORD PTR [rax+0x8c]
  10cd58:	6a 00                	push   0x0
  10cd5a:	e8 21 fa f8 ff       	call   9c780 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xc10>
  10cd5f:	5f                   	pop    rdi
  10cd60:	41 58                	pop    r8
  10cd62:	41 89 c2             	mov    r10d,eax
  10cd65:	83 f8 66             	cmp    eax,0x66
  10cd68:	77 12                	ja     10cd7c <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x7120c>
  10cd6a:	48 8d 15 97 16 0c 00 	lea    rdx,[rip+0xc1697]        # 1ce408 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x132898>
  10cd71:	89 c0                	mov    eax,eax
  10cd73:	48 63 04 82          	movsxd rax,DWORD PTR [rdx+rax*4]
  10cd77:	48 01 d0             	add    rax,rdx
  10cd7a:	ff e0                	jmp    rax
  10cd7c:	41 ba e7 03 00 00    	mov    r10d,0x3e7
  10cd82:	e9 70 fe ff ff       	jmp    10cbf7 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x71087>
  10cd87:	41 bf 13 00 00 00    	mov    r15d,0x13
  10cd8d:	e9 2e fd ff ff       	jmp    10cac0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x70f50>
  10cd92:	41 bf 0a 00 00 00    	mov    r15d,0xa
  10cd98:	e9 23 fd ff ff       	jmp    10cac0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x70f50>
  10cd9d:	41 ba 02 00 00 00    	mov    r10d,0x2
  10cda3:	e9 4f fe ff ff       	jmp    10cbf7 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x71087>
  10cda8:	41 bf 17 00 00 00    	mov    r15d,0x17
  10cdae:	e9 0d fd ff ff       	jmp    10cac0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x70f50>
  10cdb3:	48 8b 85 c8 fd ff ff 	mov    rax,QWORD PTR [rbp-0x238]
  10cdba:	48 89 43 04          	mov    QWORD PTR [rbx+0x4],rax
  10cdbe:	48 8b 85 d0 fd ff ff 	mov    rax,QWORD PTR [rbp-0x230]
  10cdc5:	48 89 43 0c          	mov    QWORD PTR [rbx+0xc],rax
  10cdc9:	e9 f2 fc ff ff       	jmp    10cac0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x70f50>
  10cdce:	41 bf 11 00 00 00    	mov    r15d,0x11
  10cdd4:	e9 e7 fc ff ff       	jmp    10cac0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x70f50>
  10cdd9:	41 bf 1b 00 00 00    	mov    r15d,0x1b
  10cddf:	e9 dc fc ff ff       	jmp    10cac0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x70f50>
  10cde4:	41 bf 14 00 00 00    	mov    r15d,0x14
  10cdea:	e9 d1 fc ff ff       	jmp    10cac0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x70f50>
  10cdef:	41 bf 04 00 00 00    	mov    r15d,0x4
  10cdf5:	e9 c6 fc ff ff       	jmp    10cac0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x70f50>
  10cdfa:	41 ba 13 00 00 00    	mov    r10d,0x13
  10ce00:	e9 f2 fd ff ff       	jmp    10cbf7 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x71087>
  10ce05:	41 ba 0a 00 00 00    	mov    r10d,0xa
  10ce0b:	e9 e7 fd ff ff       	jmp    10cbf7 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x71087>
  10ce10:	41 bf 03 00 00 00    	mov    r15d,0x3
  10ce16:	e9 a5 fc ff ff       	jmp    10cac0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x70f50>
  10ce1b:	41 bf 10 00 00 00    	mov    r15d,0x10
  10ce21:	e9 9a fc ff ff       	jmp    10cac0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x70f50>
  10ce26:	41 ba 17 00 00 00    	mov    r10d,0x17
  10ce2c:	e9 c6 fd ff ff       	jmp    10cbf7 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x71087>
  10ce31:	8b 85 bc fd ff ff    	mov    eax,DWORD PTR [rbp-0x244]
  10ce37:	41 89 84 24 4c 52 02 	mov    DWORD PTR [r12+0x2524c],eax
  10ce3e:	00 
  10ce3f:	e9 b3 fd ff ff       	jmp    10cbf7 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x71087>
  10ce44:	41 ba 11 00 00 00    	mov    r10d,0x11
  10ce4a:	e9 a8 fd ff ff       	jmp    10cbf7 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x71087>
  10ce4f:	41 ba 04 00 00 00    	mov    r10d,0x4
  10ce55:	e9 9d fd ff ff       	jmp    10cbf7 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x71087>
  10ce5a:	41 ba 1b 00 00 00    	mov    r10d,0x1b
  10ce60:	e9 92 fd ff ff       	jmp    10cbf7 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x71087>
  10ce65:	41 ba 14 00 00 00    	mov    r10d,0x14
  10ce6b:	e9 87 fd ff ff       	jmp    10cbf7 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x71087>
  10ce70:	41 ba 03 00 00 00    	mov    r10d,0x3
  10ce76:	e9 7c fd ff ff       	jmp    10cbf7 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x71087>
  10ce7b:	41 ba 10 00 00 00    	mov    r10d,0x10
  10ce81:	e9 71 fd ff ff       	jmp    10cbf7 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x71087>
  10ce86:	66 2e 0f 1f 84 00 00 	cs nop WORD PTR [rax+rax*1+0x0]
  10ce8d:	00 00 00 
