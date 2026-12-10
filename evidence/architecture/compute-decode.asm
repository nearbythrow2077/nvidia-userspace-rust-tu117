
/usr/lib/x86_64-linux-gnu/libnvidia-ml.so.595.99.02:     file format elf64-x86-64


Disassembly of section .text:

000000000014a0d0 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xae560>:
  14a0d0:	48 85 ff             	test   %rdi,%rdi
  14a0d3:	74 3b                	je     14a110 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xae5a0>
  14a0d5:	48 85 f6             	test   %rsi,%rsi
  14a0d8:	74 36                	je     14a110 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xae5a0>
  14a0da:	44 8d 4a ff          	lea    -0x1(%rdx),%r9d
  14a0de:	b8 1f 00 00 00       	mov    $0x1f,%eax
  14a0e3:	41 83 f9 42          	cmp    $0x42,%r9d
  14a0e7:	77 2c                	ja     14a115 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xae5a5>
  14a0e9:	83 fa 12             	cmp    $0x12,%edx
  14a0ec:	75 32                	jne    14a120 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xae5b0>
  14a0ee:	83 f9 03             	cmp    $0x3,%ecx
  14a0f1:	75 2d                	jne    14a120 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xae5b0>
  14a0f3:	41 83 f8 05          	cmp    $0x5,%r8d
  14a0f7:	b8 07 00 00 00       	mov    $0x7,%eax
  14a0fc:	44 0f 44 c0          	cmove  %eax,%r8d
  14a100:	89 0f                	mov    %ecx,(%rdi)
  14a102:	31 c0                	xor    %eax,%eax
  14a104:	44 89 06             	mov    %r8d,(%rsi)
  14a107:	c3                   	ret
  14a108:	0f 1f 84 00 00 00 00 	nopl   0x0(%rax,%rax,1)
  14a10f:	00 
  14a110:	b8 1f 00 00 00       	mov    $0x1f,%eax
  14a115:	c3                   	ret
  14a116:	66 2e 0f 1f 84 00 00 	cs nopw 0x0(%rax,%rax,1)
  14a11d:	00 00 00 
  14a120:	83 f9 05             	cmp    $0x5,%ecx
  14a123:	75 2b                	jne    14a150 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xae5e0>
  14a125:	41 8d 40 fb          	lea    -0x5(%r8),%eax
  14a129:	83 f8 02             	cmp    $0x2,%eax
  14a12c:	77 d2                	ja     14a100 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xae590>
  14a12e:	48 8d 15 3b 35 09 00 	lea    0x9353b(%rip),%rdx        # 1dd670 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0x141b00>
  14a135:	b9 06 00 00 00       	mov    $0x6,%ecx
  14a13a:	44 8b 04 82          	mov    (%rdx,%rax,4),%r8d
  14a13e:	89 0f                	mov    %ecx,(%rdi)
  14a140:	31 c0                	xor    %eax,%eax
  14a142:	44 89 06             	mov    %r8d,(%rsi)
  14a145:	c3                   	ret
  14a146:	66 2e 0f 1f 84 00 00 	cs nopw 0x0(%rax,%rax,1)
  14a14d:	00 00 00 
  14a150:	83 f9 08             	cmp    $0x8,%ecx
  14a153:	75 ab                	jne    14a100 <nvmlDeviceGetUnrepairableMemoryFlag_v1@@Base+0xae590>
  14a155:	41 83 f8 02          	cmp    $0x2,%r8d
  14a159:	b8 00 00 00 00       	mov    $0x0,%eax
  14a15e:	89 0f                	mov    %ecx,(%rdi)
  14a160:	44 0f 44 c0          	cmove  %eax,%r8d
  14a164:	31 c0                	xor    %eax,%eax
  14a166:	44 89 06             	mov    %r8d,(%rsi)
  14a169:	c3                   	ret
  14a16a:	66 0f 1f 44 00 00    	nopw   0x0(%rax,%rax,1)
