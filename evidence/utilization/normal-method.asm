
/usr/lib/x86_64-linux-gnu/libnvidia-ml.so.595.99.02:     file format elf64-x86-64


Disassembly of section .text:

00000000000bca30 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x20ec0>:
   bca30:	55                   	push   rbp
   bca31:	31 c0                	xor    eax,eax
   bca33:	b9 92 00 00 00       	mov    ecx,0x92
   bca38:	48 89 e5             	mov    rbp,rsp
   bca3b:	41 57                	push   r15
   bca3d:	41 56                	push   r14
   bca3f:	4c 8d bd 40 fb ff ff 	lea    r15,[rbp-0x4c0]
   bca46:	49 89 fe             	mov    r14,rdi
   bca49:	41 55                	push   r13
   bca4b:	4c 89 ff             	mov    rdi,r15
   bca4e:	49 89 d5             	mov    r13,rdx
   bca51:	41 54                	push   r12
   bca53:	53                   	push   rbx
   bca54:	48 89 f3             	mov    rbx,rsi
   bca57:	48 81 ec d8 04 00 00 	sub    rsp,0x4d8
   bca5e:	c7 85 34 fb ff ff 00 	mov    DWORD PTR [rbp-0x4cc],0x0
   bca65:	00 00 00 
   bca68:	f3 48 ab             	rep stos QWORD PTR es:[rdi],rax
   bca6b:	48 b8 00 00 00 00 02 	movabs rax,0x200000000
   bca72:	00 00 00 
   bca75:	48 89 85 38 fb ff ff 	mov    QWORD PTR [rbp-0x4c8],rax
   bca7c:	48 85 f6             	test   rsi,rsi
   bca7f:	74 08                	je     bca89 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x20f19>
   bca81:	80 3e 01             	cmp    BYTE PTR [rsi],0x1
   bca84:	74 03                	je     bca89 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x20f19>
   bca86:	8b 46 14             	mov    eax,DWORD PTR [rsi+0x14]
   bca89:	49 c7 45 00 00 00 00 	mov    QWORD PTR [r13+0x0],0x0
   bca90:	00 
   bca91:	48 8b bb d8 56 02 00 	mov    rdi,QWORD PTR [rbx+0x256d8]
   bca98:	48 85 ff             	test   rdi,rdi
   bca9b:	0f 84 87 02 00 00    	je     bcd28 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x211b8>
   bcaa1:	48 8b 47 50          	mov    rax,QWORD PTR [rdi+0x50]
   bcaa5:	48 85 c0             	test   rax,rax
   bcaa8:	0f 84 7a 02 00 00    	je     bcd28 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x211b8>
   bcaae:	48 8b 00             	mov    rax,QWORD PTR [rax]
   bcab1:	48 85 c0             	test   rax,rax
   bcab4:	0f 84 6e 02 00 00    	je     bcd28 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x211b8>
   bcaba:	48 8d 8d 30 fb ff ff 	lea    rcx,[rbp-0x4d0]
   bcac1:	ba 80 20 00 00       	mov    edx,0x2080
   bcac6:	48 89 de             	mov    rsi,rbx
   bcac9:	ff d0                	call   rax
   bcacb:	41 89 c4             	mov    r12d,eax
   bcace:	85 c0                	test   eax,eax
   bcad0:	0f 84 9a 00 00 00    	je     bcb70 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x21000>
   bcad6:	48 8d 05 9b 9f 05 01 	lea    rax,[rip+0x1059f9b]        # 1116a78 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x107af08>
   bcadd:	83 38 01             	cmp    DWORD PTR [rax],0x1
   bcae0:	7f 16                	jg     bcaf8 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x20f88>
   bcae2:	48 8d 65 d8          	lea    rsp,[rbp-0x28]
   bcae6:	44 89 e0             	mov    eax,r12d
   bcae9:	5b                   	pop    rbx
   bcaea:	41 5c                	pop    r12
   bcaec:	41 5d                	pop    r13
   bcaee:	41 5e                	pop    r14
   bcaf0:	41 5f                	pop    r15
   bcaf2:	5d                   	pop    rbp
   bcaf3:	c3                   	ret
   bcaf4:	0f 1f 40 00          	nop    DWORD PTR [rax+0x0]
   bcaf8:	48 8d 3d 61 9f 05 01 	lea    rdi,[rip+0x1059f61]        # 1116a60 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x107aef0>
   bcaff:	e8 bc 4c 0d 00       	call   1917c0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xf5c50>
   bcb04:	bf ba 00 00 00       	mov    edi,0xba
   bcb09:	31 c0                	xor    eax,eax
   bcb0b:	f3 0f 11 85 2c fb ff 	movss  DWORD PTR [rbp-0x4d4],xmm0
   bcb12:	ff 
   bcb13:	e8 98 2b f6 ff       	call   1f6b0 <syscall@plt>
   bcb18:	f3 0f 10 85 2c fb ff 	movss  xmm0,DWORD PTR [rbp-0x4d4]
   bcb1f:	ff 
   bcb20:	41 54                	push   r12
   bcb22:	4c 8d 0d 37 8e 0f 00 	lea    r9,[rip+0xf8e37]        # 1b5960 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x119df0>
   bcb29:	f3 0f 59 05 17 ba 0d 	mulss  xmm0,DWORD PTR [rip+0xdba17]        # 198548 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfc9d8>
   bcb30:	00 
   bcb31:	6a 5f                	push   0x5f
   bcb33:	48 89 c2             	mov    rdx,rax
   bcb36:	41 b8 5f 00 00 00    	mov    r8d,0x5f
   bcb3c:	48 8d 0d 8d 85 0f 00 	lea    rcx,[rip+0xf858d]        # 1b50d0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x119560>
   bcb43:	48 8d 35 c5 91 12 00 	lea    rsi,[rip+0x1291c5]        # 1e5d0f <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x14a19f>
   bcb4a:	b8 01 00 00 00       	mov    eax,0x1
   bcb4f:	48 8d 3d 0a bb 0d 00 	lea    rdi,[rip+0xdbb0a]        # 198660 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfcaf0>
   bcb56:	f3 0f 5a c0          	cvtss2sd xmm0,xmm0
   bcb5a:	e8 a1 75 07 00       	call   134100 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x98590>
   bcb5f:	41 5b                	pop    r11
   bcb61:	5b                   	pop    rbx
   bcb62:	e9 7b ff ff ff       	jmp    bcae2 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x20f72>
   bcb67:	66 0f 1f 84 00 00 00 	nop    WORD PTR [rax+rax*1+0x0]
   bcb6e:	00 00 
   bcb70:	31 c0                	xor    eax,eax
   bcb72:	4c 89 ff             	mov    rdi,r15
   bcb75:	b9 92 00 00 00       	mov    ecx,0x92
   bcb7a:	49 89 dc             	mov    r12,rbx
   bcb7d:	f3 48 ab             	rep stos QWORD PTR es:[rdi],rax
   bcb80:	48 8d 85 38 fb ff ff 	lea    rax,[rbp-0x4c8]
   bcb87:	c7 85 2c fb ff ff 00 	mov    DWORD PTR [rbp-0x4d4],0x0
   bcb8e:	00 00 00 
   bcb91:	4c 8d bd 40 fb ff ff 	lea    r15,[rbp-0x4c0]
   bcb98:	48 89 85 10 fb ff ff 	mov    QWORD PTR [rbp-0x4f0],rax
   bcb9f:	48 89 c3             	mov    rbx,rax
   bcba2:	4c 89 ad 20 fb ff ff 	mov    QWORD PTR [rbp-0x4e0],r13
   bcba9:	49 8b bc 24 d8 56 02 	mov    rdi,QWORD PTR [r12+0x256d8]
   bcbb0:	00 
   bcbb1:	48 85 ff             	test   rdi,rdi
   bcbb4:	0f 84 d6 00 00 00    	je     bcc90 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x21120>
   bcbba:	48 8b 87 70 01 00 00 	mov    rax,QWORD PTR [rdi+0x170]
   bcbc1:	48 85 c0             	test   rax,rax
   bcbc4:	0f 84 c6 00 00 00    	je     bcc90 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x21120>
   bcbca:	48 8b 40 18          	mov    rax,QWORD PTR [rax+0x18]
   bcbce:	48 85 c0             	test   rax,rax
   bcbd1:	0f 84 b9 00 00 00    	je     bcc90 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x21120>
   bcbd7:	8b 95 2c fb ff ff    	mov    edx,DWORD PTR [rbp-0x4d4]
   bcbdd:	4c 8d 85 34 fb ff ff 	lea    r8,[rbp-0x4cc]
   bcbe4:	4c 89 e6             	mov    rsi,r12
   bcbe7:	48 89 d1             	mov    rcx,rdx
   bcbea:	8b 94 95 38 fb ff ff 	mov    edx,DWORD PTR [rbp+rdx*4-0x4c8]
   bcbf1:	48 c1 e1 04          	shl    rcx,0x4
   bcbf5:	48 8d 8c 0d 44 fb ff 	lea    rcx,[rbp+rcx*1-0x4bc]
   bcbfc:	ff 
   bcbfd:	ff d0                	call   rax
   bcbff:	41 89 c5             	mov    r13d,eax
   bcc02:	85 c0                	test   eax,eax
   bcc04:	0f 85 8c 00 00 00    	jne    bcc96 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x21126>
   bcc0a:	83 85 2c fb ff ff 01 	add    DWORD PTR [rbp-0x4d4],0x1
   bcc11:	0f 1f 80 00 00 00 00 	nop    DWORD PTR [rax+0x0]
   bcc18:	48 83 c3 04          	add    rbx,0x4
   bcc1c:	49 39 df             	cmp    r15,rbx
   bcc1f:	75 88                	jne    bcba9 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x21039>
   bcc21:	8b 85 2c fb ff ff    	mov    eax,DWORD PTR [rbp-0x4d4]
   bcc27:	45 89 ec             	mov    r12d,r13d
   bcc2a:	4c 8b ad 20 fb ff ff 	mov    r13,QWORD PTR [rbp-0x4e0]
   bcc31:	85 c0                	test   eax,eax
   bcc33:	0f 84 a9 fe ff ff    	je     bcae2 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x20f72>
   bcc39:	89 85 40 fb ff ff    	mov    DWORD PTR [rbp-0x4c0],eax
   bcc3f:	48 83 ec 08          	sub    rsp,0x8
   bcc43:	4d 89 f8             	mov    r8,r15
   bcc46:	4c 89 f7             	mov    rdi,r14
   bcc49:	48 8d 05 b0 3b 1c 00 	lea    rax,[rip+0x1c3bb0]        # 280800 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x1e4c90>
   bcc50:	8b 95 30 fb ff ff    	mov    edx,DWORD PTR [rbp-0x4d0]
   bcc56:	41 b9 90 04 00 00    	mov    r9d,0x490
   bcc5c:	b9 97 a0 80 20       	mov    ecx,0x2080a097
   bcc61:	8b b0 8c 00 00 00    	mov    esi,DWORD PTR [rax+0x8c]
   bcc67:	6a 00                	push   0x0
   bcc69:	e8 12 fb fd ff       	call   9c780 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xc10>
   bcc6e:	5f                   	pop    rdi
   bcc6f:	41 58                	pop    r8
   bcc71:	41 89 c4             	mov    r12d,eax
   bcc74:	83 f8 66             	cmp    eax,0x66
   bcc77:	0f 87 cb 00 00 00    	ja     bcd48 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x211d8>
   bcc7d:	48 8d 0d 6c 89 0f 00 	lea    rcx,[rip+0xf896c]        # 1b55f0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x119a80>
   bcc84:	89 c2                	mov    edx,eax
   bcc86:	48 63 04 91          	movsxd rax,DWORD PTR [rcx+rdx*4]
   bcc8a:	48 01 c8             	add    rax,rcx
   bcc8d:	ff e0                	jmp    rax
   bcc8f:	90                   	nop
   bcc90:	41 bd 03 00 00 00    	mov    r13d,0x3
   bcc96:	48 8d 05 db 9d 05 01 	lea    rax,[rip+0x1059ddb]        # 1116a78 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x107af08>
   bcc9d:	83 38 01             	cmp    DWORD PTR [rax],0x1
   bcca0:	0f 8e 72 ff ff ff    	jle    bcc18 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x210a8>
   bcca6:	8b 0b                	mov    ecx,DWORD PTR [rbx]
   bcca8:	48 8d 3d b1 9d 05 01 	lea    rdi,[rip+0x1059db1]        # 1116a60 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x107aef0>
   bccaf:	89 8d 28 fb ff ff    	mov    DWORD PTR [rbp-0x4d8],ecx
   bccb5:	e8 06 4b 0d 00       	call   1917c0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xf5c50>
   bccba:	bf ba 00 00 00       	mov    edi,0xba
   bccbf:	31 c0                	xor    eax,eax
   bccc1:	f3 0f 11 85 18 fb ff 	movss  DWORD PTR [rbp-0x4e8],xmm0
   bccc8:	ff 
   bccc9:	e8 e2 29 f6 ff       	call   1f6b0 <syscall@plt>
   bccce:	8b 8d 28 fb ff ff    	mov    ecx,DWORD PTR [rbp-0x4d8]
   bccd4:	48 83 ec 08          	sub    rsp,0x8
   bccd8:	45 89 e9             	mov    r9d,r13d
   bccdb:	48 89 c2             	mov    rdx,rax
   bccde:	f3 0f 10 85 18 fb ff 	movss  xmm0,DWORD PTR [rbp-0x4e8]
   bcce5:	ff 
   bcce6:	41 b8 6d 00 00 00    	mov    r8d,0x6d
   bccec:	48 8d 35 1c 90 12 00 	lea    rsi,[rip+0x12901c]        # 1e5d0f <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x14a19f>
   bccf3:	f3 0f 59 05 4d b8 0d 	mulss  xmm0,DWORD PTR [rip+0xdb84d]        # 198548 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfc9d8>
   bccfa:	00 
   bccfb:	51                   	push   rcx
   bccfc:	b8 01 00 00 00       	mov    eax,0x1
   bcd01:	48 8d 0d c8 83 0f 00 	lea    rcx,[rip+0xf83c8]        # 1b50d0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x119560>
   bcd08:	48 8d 3d 61 bc 0d 00 	lea    rdi,[rip+0xdbc61]        # 198970 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfce00>
   bcd0f:	f3 0f 5a c0          	cvtss2sd xmm0,xmm0
   bcd13:	e8 e8 73 07 00       	call   134100 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x98590>
   bcd18:	41 59                	pop    r9
   bcd1a:	41 5a                	pop    r10
   bcd1c:	e9 f7 fe ff ff       	jmp    bcc18 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x210a8>
   bcd21:	0f 1f 80 00 00 00 00 	nop    DWORD PTR [rax+0x0]
   bcd28:	48 8d 05 49 9d 05 01 	lea    rax,[rip+0x1059d49]        # 1116a78 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x107af08>
   bcd2f:	41 bc 03 00 00 00    	mov    r12d,0x3
   bcd35:	83 38 01             	cmp    DWORD PTR [rax],0x1
   bcd38:	0f 8e a4 fd ff ff    	jle    bcae2 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x20f72>
   bcd3e:	e9 b5 fd ff ff       	jmp    bcaf8 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x20f88>
   bcd43:	0f 1f 44 00 00       	nop    DWORD PTR [rax+rax*1+0x0]
   bcd48:	41 bc e7 03 00 00    	mov    r12d,0x3e7
   bcd4e:	e9 8f fd ff ff       	jmp    bcae2 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x20f72>
   bcd53:	41 bc 02 00 00 00    	mov    r12d,0x2
   bcd59:	e9 84 fd ff ff       	jmp    bcae2 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x20f72>
   bcd5e:	41 bc 13 00 00 00    	mov    r12d,0x13
   bcd64:	e9 79 fd ff ff       	jmp    bcae2 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x20f72>
   bcd69:	41 bc 0a 00 00 00    	mov    r12d,0xa
   bcd6f:	e9 6e fd ff ff       	jmp    bcae2 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x20f72>
   bcd74:	41 bc 17 00 00 00    	mov    r12d,0x17
   bcd7a:	e9 63 fd ff ff       	jmp    bcae2 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x20f72>
   bcd7f:	44 89 a5 0c fb ff ff 	mov    DWORD PTR [rbp-0x4f4],r12d
   bcd86:	4c 8d 15 eb 9c 05 01 	lea    r10,[rip+0x1059ceb]        # 1116a78 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x107af08>
   bcd8d:	4d 89 ec             	mov    r12,r13
   bcd90:	31 db                	xor    ebx,ebx
   bcd92:	44 8b ad 2c fb ff ff 	mov    r13d,DWORD PTR [rbp-0x4d4]
   bcd99:	4c 8b bd 10 fb ff ff 	mov    r15,QWORD PTR [rbp-0x4f0]
   bcda0:	4c 8d b5 44 fb ff ff 	lea    r14,[rbp-0x4bc]
   bcda7:	eb 22                	jmp    bcdcb <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x2125b>
   bcda9:	0f 1f 80 00 00 00 00 	nop    DWORD PTR [rax+0x0]
   bcdb0:	41 89 14 24          	mov    DWORD PTR [r12],edx
   bcdb4:	41 83 3a 04          	cmp    DWORD PTR [r10],0x4
   bcdb8:	7f 7e                	jg     bce38 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x212c8>
   bcdba:	48 83 c3 01          	add    rbx,0x1
   bcdbe:	49 83 c6 10          	add    r14,0x10
   bcdc2:	41 39 dd             	cmp    r13d,ebx
   bcdc5:	0f 86 00 01 00 00    	jbe    bcecb <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x2135b>
   bcdcb:	41 8b 56 04          	mov    edx,DWORD PTR [r14+0x4]
   bcdcf:	83 fa 64             	cmp    edx,0x64
   bcdd2:	0f 87 ff 00 00 00    	ja     bced7 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x21367>
   bcdd8:	41 8b 04 9f          	mov    eax,DWORD PTR [r15+rbx*4]
   bcddc:	85 c0                	test   eax,eax
   bcdde:	74 d0                	je     bcdb0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x21240>
   bcde0:	83 f8 02             	cmp    eax,0x2
   bcde3:	0f 85 78 01 00 00    	jne    bcf61 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x213f1>
   bcde9:	41 89 54 24 04       	mov    DWORD PTR [r12+0x4],edx
   bcdee:	eb c4                	jmp    bcdb4 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x21244>
   bcdf0:	41 bc 04 00 00 00    	mov    r12d,0x4
   bcdf6:	e9 e7 fc ff ff       	jmp    bcae2 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x20f72>
   bcdfb:	41 bc 11 00 00 00    	mov    r12d,0x11
   bce01:	e9 dc fc ff ff       	jmp    bcae2 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x20f72>
   bce06:	41 bc 1b 00 00 00    	mov    r12d,0x1b
   bce0c:	e9 d1 fc ff ff       	jmp    bcae2 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x20f72>
   bce11:	41 bc 14 00 00 00    	mov    r12d,0x14
   bce17:	e9 c6 fc ff ff       	jmp    bcae2 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x20f72>
   bce1c:	41 bc 03 00 00 00    	mov    r12d,0x3
   bce22:	e9 bb fc ff ff       	jmp    bcae2 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x20f72>
   bce27:	41 bc 10 00 00 00    	mov    r12d,0x10
   bce2d:	e9 b0 fc ff ff       	jmp    bcae2 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x20f72>
   bce32:	66 0f 1f 44 00 00    	nop    WORD PTR [rax+rax*1+0x0]
   bce38:	45 8b 0e             	mov    r9d,DWORD PTR [r14]
   bce3b:	48 8d 3d 1e 9c 05 01 	lea    rdi,[rip+0x1059c1e]        # 1116a60 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x107aef0>
   bce42:	4c 89 95 18 fb ff ff 	mov    QWORD PTR [rbp-0x4e8],r10
   bce49:	89 95 28 fb ff ff    	mov    DWORD PTR [rbp-0x4d8],edx
   bce4f:	44 89 8d 20 fb ff ff 	mov    DWORD PTR [rbp-0x4e0],r9d
   bce56:	e8 65 49 0d 00       	call   1917c0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xf5c50>
   bce5b:	bf ba 00 00 00       	mov    edi,0xba
   bce60:	31 c0                	xor    eax,eax
   bce62:	f3 0f 11 85 2c fb ff 	movss  DWORD PTR [rbp-0x4d4],xmm0
   bce69:	ff 
   bce6a:	e8 41 28 f6 ff       	call   1f6b0 <syscall@plt>
   bce6f:	8b 95 28 fb ff ff    	mov    edx,DWORD PTR [rbp-0x4d8]
   bce75:	48 83 ec 08          	sub    rsp,0x8
   bce79:	f3 0f 10 85 2c fb ff 	movss  xmm0,DWORD PTR [rbp-0x4d4]
   bce80:	ff 
   bce81:	f3 0f 59 05 bf b6 0d 	mulss  xmm0,DWORD PTR [rip+0xdb6bf]        # 198548 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfc9d8>
   bce88:	00 
   bce89:	44 8b 8d 20 fb ff ff 	mov    r9d,DWORD PTR [rbp-0x4e0]
   bce90:	41 b8 9e 00 00 00    	mov    r8d,0x9e
   bce96:	48 8d 0d 33 82 0f 00 	lea    rcx,[rip+0xf8233]        # 1b50d0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x119560>
   bce9d:	52                   	push   rdx
   bce9e:	48 8d 35 ec b4 0d 00 	lea    rsi,[rip+0xdb4ec]        # 198391 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfc821>
   bcea5:	48 89 c2             	mov    rdx,rax
   bcea8:	48 8d 3d c1 ba 0d 00 	lea    rdi,[rip+0xdbac1]        # 198970 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfce00>
   bceaf:	b8 01 00 00 00       	mov    eax,0x1
   bceb4:	f3 0f 5a c0          	cvtss2sd xmm0,xmm0
   bceb8:	e8 43 72 07 00       	call   134100 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x98590>
   bcebd:	58                   	pop    rax
   bcebe:	4c 8b 95 18 fb ff ff 	mov    r10,QWORD PTR [rbp-0x4e8]
   bcec5:	5a                   	pop    rdx
   bcec6:	e9 ef fe ff ff       	jmp    bcdba <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x2124a>
   bcecb:	44 8b a5 0c fb ff ff 	mov    r12d,DWORD PTR [rbp-0x4f4]
   bced2:	e9 0b fc ff ff       	jmp    bcae2 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x20f72>
   bced7:	41 83 3a 01          	cmp    DWORD PTR [r10],0x1
   bcedb:	89 95 2c fb ff ff    	mov    DWORD PTR [rbp-0x4d4],edx
   bcee1:	41 bc e7 03 00 00    	mov    r12d,0x3e7
   bcee7:	0f 8e f5 fb ff ff    	jle    bcae2 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x20f72>
   bceed:	48 8d 3d 6c 9b 05 01 	lea    rdi,[rip+0x1059b6c]        # 1116a60 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x107aef0>
   bcef4:	41 8b 1e             	mov    ebx,DWORD PTR [r14]
   bcef7:	e8 c4 48 0d 00       	call   1917c0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xf5c50>
   bcefc:	bf ba 00 00 00       	mov    edi,0xba
   bcf01:	31 c0                	xor    eax,eax
   bcf03:	f3 0f 11 85 20 fb ff 	movss  DWORD PTR [rbp-0x4e0],xmm0
   bcf0a:	ff 
   bcf0b:	e8 a0 27 f6 ff       	call   1f6b0 <syscall@plt>
   bcf10:	8b 95 2c fb ff ff    	mov    edx,DWORD PTR [rbp-0x4d4]
   bcf16:	48 83 ec 08          	sub    rsp,0x8
   bcf1a:	f3 0f 10 85 20 fb ff 	movss  xmm0,DWORD PTR [rbp-0x4e0]
   bcf21:	ff 
   bcf22:	48 8d 0d a7 81 0f 00 	lea    rcx,[rip+0xf81a7]        # 1b50d0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x119560>
   bcf29:	f3 0f 59 05 17 b6 0d 	mulss  xmm0,DWORD PTR [rip+0xdb617]        # 198548 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfc9d8>
   bcf30:	00 
   bcf31:	48 8d 35 d7 8d 12 00 	lea    rsi,[rip+0x128dd7]        # 1e5d0f <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x14a19f>
   bcf38:	41 89 d9             	mov    r9d,ebx
   bcf3b:	52                   	push   rdx
   bcf3c:	41 b8 89 00 00 00    	mov    r8d,0x89
   bcf42:	48 89 c2             	mov    rdx,rax
   bcf45:	48 8d 3d 5c 69 0f 00 	lea    rdi,[rip+0xf695c]        # 1b38a8 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x117d38>
   bcf4c:	b8 01 00 00 00       	mov    eax,0x1
   bcf51:	f3 0f 5a c0          	cvtss2sd xmm0,xmm0
   bcf55:	e8 a6 71 07 00       	call   134100 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x98590>
   bcf5a:	59                   	pop    rcx
   bcf5b:	5e                   	pop    rsi
   bcf5c:	e9 81 fb ff ff       	jmp    bcae2 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x20f72>
   bcf61:	41 83 3a 01          	cmp    DWORD PTR [r10],0x1
   bcf65:	41 bc e7 03 00 00    	mov    r12d,0x3e7
   bcf6b:	0f 8e 71 fb ff ff    	jle    bcae2 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x20f72>
   bcf71:	48 8d 3d e8 9a 05 01 	lea    rdi,[rip+0x1059ae8]        # 1116a60 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x107aef0>
   bcf78:	41 8b 1e             	mov    ebx,DWORD PTR [r14]
   bcf7b:	e8 40 48 0d 00       	call   1917c0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xf5c50>
   bcf80:	bf ba 00 00 00       	mov    edi,0xba
   bcf85:	31 c0                	xor    eax,eax
   bcf87:	f3 0f 11 85 2c fb ff 	movss  DWORD PTR [rbp-0x4d4],xmm0
   bcf8e:	ff 
   bcf8f:	e8 1c 27 f6 ff       	call   1f6b0 <syscall@plt>
   bcf94:	f3 0f 10 85 2c fb ff 	movss  xmm0,DWORD PTR [rbp-0x4d4]
   bcf9b:	ff 
   bcf9c:	41 89 d9             	mov    r9d,ebx
   bcf9f:	41 b8 99 00 00 00    	mov    r8d,0x99
   bcfa5:	f3 0f 59 05 9b b5 0d 	mulss  xmm0,DWORD PTR [rip+0xdb59b]        # 198548 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfc9d8>
   bcfac:	00 
   bcfad:	48 89 c2             	mov    rdx,rax
   bcfb0:	48 8d 0d 19 81 0f 00 	lea    rcx,[rip+0xf8119]        # 1b50d0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x119560>
   bcfb7:	b8 01 00 00 00       	mov    eax,0x1
   bcfbc:	48 8d 35 4c 8d 12 00 	lea    rsi,[rip+0x128d4c]        # 1e5d0f <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x14a19f>
   bcfc3:	48 8d 3d 96 b4 0d 00 	lea    rdi,[rip+0xdb496]        # 198460 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xfc8f0>
   bcfca:	f3 0f 5a c0          	cvtss2sd xmm0,xmm0
   bcfce:	e8 2d 71 07 00       	call   134100 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x98590>
   bcfd3:	e9 0a fb ff ff       	jmp    bcae2 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x20f72>
   bcfd8:	0f 1f 84 00 00 00 00 	nop    DWORD PTR [rax+rax*1+0x0]
   bcfdf:	00 
