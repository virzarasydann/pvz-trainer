
PlantsVsZombies.exe:     file format pei-i386


Disassembly of section .text:

00410990 <.text+0xf990>:
  410990:	83 ec 18             	sub    $0x18,%esp
  410993:	53                   	push   %ebx
  410994:	55                   	push   %ebp
  410995:	8b 6c 24 28          	mov    0x28(%esp),%ebp
  410999:	56                   	push   %esi
  41099a:	8b 74 24 30          	mov    0x30(%esp),%esi
  41099e:	57                   	push   %edi
  41099f:	8b f8                	mov    %eax,%edi
  4109a1:	83 fd 08             	cmp    $0x8,%ebp
  4109a4:	0f 87 da 04 00 00    	ja     0x410e84
  4109aa:	83 ff 05             	cmp    $0x5,%edi
  4109ad:	0f 87 d1 04 00 00    	ja     0x410e84
  4109b3:	8b 44 24 2c          	mov    0x2c(%esp),%eax
  4109b7:	8b 88 78 01 00 00    	mov    0x178(%eax),%ecx
  4109bd:	56                   	push   %esi
  4109be:	8b dd                	mov    %ebp,%ebx
  4109c0:	e8 bb 76 01 00       	call   0x428080
  4109c5:	8b c8                	mov    %eax,%ecx
  4109c7:	85 c9                	test   %ecx,%ecx
  4109c9:	0f 85 a9 04 00 00    	jne    0x410e78
  4109cf:	8b c6                	mov    %esi,%eax
  4109d1:	e8 4a d8 01 00       	call   0x42e220
  4109d6:	84 c0                	test   %al,%al
  4109d8:	0f 85 9a 04 00 00    	jne    0x410e78
  4109de:	8b 54 24 2c          	mov    0x2c(%esp),%edx
  4109e2:	57                   	push   %edi
  4109e3:	55                   	push   %ebp
  4109e4:	8d 5c 24 20          	lea    0x20(%esp),%ebx
  4109e8:	e8 b3 f2 ff ff       	call   0x40fca0
  4109ed:	8b 82 a4 00 00 00    	mov    0xa4(%edx),%eax
  4109f3:	83 b8 18 09 00 00 2b 	cmpl   $0x2b,0x918(%eax)
  4109fa:	75 5a                	jne    0x410a56
  4109fc:	83 7c 24 18 00       	cmpl   $0x0,0x18(%esp)
  410a01:	0f 85 7d 04 00 00    	jne    0x410e84
  410a07:	83 7c 24 24 00       	cmpl   $0x0,0x24(%esp)
  410a0c:	0f 85 72 04 00 00    	jne    0x410e84
  410a12:	83 7c 24 20 00       	cmpl   $0x0,0x20(%esp)
  410a17:	0f 85 67 04 00 00    	jne    0x410e84
  410a1d:	83 7c 24 1c 00       	cmpl   $0x0,0x1c(%esp)
  410a22:	0f 85 5c 04 00 00    	jne    0x410e84
  410a28:	8b 88 3c 09 00 00    	mov    0x93c(%eax),%ecx
  410a2e:	83 79 08 03          	cmpl   $0x3,0x8(%ecx)
  410a32:	0f 85 fa 03 00 00    	jne    0x410e32
  410a38:	8b c6                	mov    %esi,%eax
  410a3a:	e8 21 af 05 00       	call   0x46b960
  410a3f:	84 c0                	test   %al,%al
  410a41:	0f 85 eb 03 00 00    	jne    0x410e32
  410a47:	b8 0b 00 00 00       	mov    $0xb,%eax
  410a4c:	5f                   	pop    %edi
  410a4d:	5e                   	pop    %esi
  410a4e:	5d                   	pop    %ebp
  410a4f:	5b                   	pop    %ebx
  410a50:	83 c4 18             	add    $0x18,%esp
  410a53:	c2 0c 00             	ret    $0xc
  410a56:	6a 01                	push   $0x1
  410a58:	8b dd                	mov    %ebp,%ebx
  410a5a:	e8 11 ad ff ff       	call   0x40b770
  410a5f:	85 c0                	test   %eax,%eax
  410a61:	0f 95 c0             	setne  %al
  410a64:	83 fe 0b             	cmp    $0xb,%esi
  410a67:	75 22                	jne    0x410a8b
  410a69:	83 7c 24 24 00       	cmpl   $0x0,0x24(%esp)
  410a6e:	0f 85 10 04 00 00    	jne    0x410e84
  410a74:	33 d2                	xor    %edx,%edx
  410a76:	84 c0                	test   %al,%al
  410a78:	0f 95 c2             	setne  %dl
  410a7b:	4a                   	dec    %edx
  410a7c:	83 e2 02             	and    $0x2,%edx
  410a7f:	8b c2                	mov    %edx,%eax
  410a81:	5f                   	pop    %edi
  410a82:	5e                   	pop    %esi
  410a83:	5d                   	pop    %ebp
  410a84:	5b                   	pop    %ebx
  410a85:	83 c4 18             	add    $0x18,%esp
  410a88:	c2 0c 00             	ret    $0xc
  410a8b:	83 fe 23             	cmp    $0x23,%esi
  410a8e:	75 41                	jne    0x410ad1
  410a90:	83 7c 24 20 00       	cmpl   $0x0,0x20(%esp)
  410a95:	0f 85 e9 03 00 00    	jne    0x410e84
  410a9b:	8b 44 24 24          	mov    0x24(%esp),%eax
  410a9f:	85 c0                	test   %eax,%eax
  410aa1:	74 1f                	je     0x410ac2
  410aa3:	80 b8 43 01 00 00 00 	cmpb   $0x0,0x143(%eax)
  410aaa:	74 16                	je     0x410ac2
  410aac:	83 b8 30 01 00 00 00 	cmpl   $0x0,0x130(%eax)
  410ab3:	7f 0d                	jg     0x410ac2
  410ab5:	83 b8 34 01 00 00 01 	cmpl   $0x1,0x134(%eax)
  410abc:	0f 85 70 03 00 00    	jne    0x410e32
  410ac2:	b8 0d 00 00 00       	mov    $0xd,%eax
  410ac7:	5f                   	pop    %edi
  410ac8:	5e                   	pop    %esi
  410ac9:	5d                   	pop    %ebp
  410aca:	5b                   	pop    %ebx
  410acb:	83 c4 18             	add    $0x18,%esp
  410ace:	c2 0c 00             	ret    $0xc
  410ad1:	33 d2                	xor    %edx,%edx
  410ad3:	3a c2                	cmp    %dl,%al
  410ad5:	74 0d                	je     0x410ae4
  410ad7:	8d 42 09             	lea    0x9(%edx),%eax
  410ada:	5f                   	pop    %edi
  410adb:	5e                   	pop    %esi
  410adc:	5d                   	pop    %ebp
  410add:	5b                   	pop    %ebx
  410ade:	83 c4 18             	add    $0x18,%esp
  410ae1:	c2 0c 00             	ret    $0xc
  410ae4:	8b 44 24 18          	mov    0x18(%esp),%eax
  410ae8:	3b c2                	cmp    %edx,%eax
  410aea:	74 19                	je     0x410b05
  410aec:	83 78 24 10          	cmpl   $0x10,0x24(%eax)
  410af0:	75 13                	jne    0x410b05
  410af2:	b9 01 00 00 00       	mov    $0x1,%ecx
  410af7:	39 88 34 01 00 00    	cmp    %ecx,0x134(%eax)
  410afd:	74 0b                	je     0x410b0a
  410aff:	88 4c 24 30          	mov    %cl,0x30(%esp)
  410b03:	eb 09                	jmp    0x410b0e
  410b05:	b9 01 00 00 00       	mov    $0x1,%ecx
  410b0a:	88 54 24 30          	mov    %dl,0x30(%esp)
  410b0e:	3b c2                	cmp    %edx,%eax
  410b10:	74 12                	je     0x410b24
  410b12:	83 78 24 21          	cmpl   $0x21,0x24(%eax)
  410b16:	75 0c                	jne    0x410b24
  410b18:	88 4c 24 17          	mov    %cl,0x17(%esp)
  410b1c:	39 88 34 01 00 00    	cmp    %ecx,0x134(%eax)
  410b22:	75 04                	jne    0x410b28
  410b24:	88 54 24 17          	mov    %dl,0x17(%esp)
  410b28:	8b 54 24 2c          	mov    0x2c(%esp),%edx
  410b2c:	6a 02                	push   $0x2
  410b2e:	e8 3d ac ff ff       	call   0x40b770
  410b33:	85 c0                	test   %eax,%eax
  410b35:	74 0f                	je     0x410b46
  410b37:	b8 0a 00 00 00       	mov    $0xa,%eax
  410b3c:	5f                   	pop    %edi
  410b3d:	5e                   	pop    %esi
  410b3e:	5d                   	pop    %ebp
  410b3f:	5b                   	pop    %ebx
  410b40:	83 c4 18             	add    $0x18,%esp
  410b43:	c2 0c 00             	ret    $0xc
  410b46:	6a 07                	push   $0x7
  410b48:	e8 23 ac ff ff       	call   0x40b770
  410b4d:	85 c0                	test   %eax,%eax
  410b4f:	0f 85 2f 03 00 00    	jne    0x410e84
  410b55:	55                   	push   %ebp
  410b56:	8b c7                	mov    %edi,%eax
  410b58:	8b f2                	mov    %edx,%esi
  410b5a:	e8 d1 fd ff ff       	call   0x410930
  410b5f:	84 c0                	test   %al,%al
  410b61:	0f 85 1d 03 00 00    	jne    0x410e84
  410b67:	8d 44 6d 30          	lea    0x30(%ebp,%ebp,2),%eax
  410b6b:	8d 0c 47             	lea    (%edi,%eax,2),%ecx
  410b6e:	8b c6                	mov    %esi,%eax
  410b70:	8b 0c 88             	mov    (%eax,%ecx,4),%ecx
  410b73:	83 f9 02             	cmp    $0x2,%ecx
  410b76:	0f 84 08 03 00 00    	je     0x410e84
  410b7c:	85 c9                	test   %ecx,%ecx
  410b7e:	0f 84 00 03 00 00    	je     0x410e84
  410b84:	8b 74 24 34          	mov    0x34(%esp),%esi
  410b88:	83 fe 10             	cmp    $0x10,%esi
  410b8b:	0f 84 ad 02 00 00    	je     0x410e3e
  410b91:	83 fe 13             	cmp    $0x13,%esi
  410b94:	0f 84 a4 02 00 00    	je     0x410e3e
  410b9a:	83 fe 18             	cmp    $0x18,%esi
  410b9d:	0f 84 9b 02 00 00    	je     0x410e3e
  410ba3:	83 fe 15             	cmp    $0x15,%esi
  410ba6:	74 05                	je     0x410bad
  410ba8:	83 fe 2e             	cmp    $0x2e,%esi
  410bab:	75 25                	jne    0x410bd2
  410bad:	83 f9 03             	cmp    $0x3,%ecx
  410bb0:	74 11                	je     0x410bc3
  410bb2:	e8 d9 e2 00 00       	call   0x41ee90
  410bb7:	84 c0                	test   %al,%al
  410bb9:	75 08                	jne    0x410bc3
  410bbb:	8b 54 24 18          	mov    0x18(%esp),%edx
  410bbf:	85 d2                	test   %edx,%edx
  410bc1:	74 13                	je     0x410bd6
  410bc3:	b8 0c 00 00 00       	mov    $0xc,%eax
  410bc8:	5f                   	pop    %edi
  410bc9:	5e                   	pop    %esi
  410bca:	5d                   	pop    %ebp
  410bcb:	5b                   	pop    %ebx
  410bcc:	83 c4 18             	add    $0x18,%esp
  410bcf:	c2 0c 00             	ret    $0xc
  410bd2:	8b 54 24 18          	mov    0x18(%esp),%edx
  410bd6:	8b 5c 24 24          	mov    0x24(%esp),%ebx
  410bda:	83 f9 03             	cmp    $0x3,%ecx
  410bdd:	75 27                	jne    0x410c06
  410bdf:	80 7c 24 30 00       	cmpb   $0x0,0x30(%esp)
  410be4:	75 20                	jne    0x410c06
  410be6:	83 fe 2b             	cmp    $0x2b,%esi
  410be9:	74 1b                	je     0x410c06
  410beb:	85 db                	test   %ebx,%ebx
  410bed:	0f 84 54 fe ff ff    	je     0x410a47
  410bf3:	83 7b 24 2b          	cmpl   $0x2b,0x24(%ebx)
  410bf7:	0f 85 4a fe ff ff    	jne    0x410a47
  410bfd:	83 fe 1e             	cmp    $0x1e,%esi
  410c00:	0f 85 41 fe ff ff    	jne    0x410a47
  410c06:	83 fe 21             	cmp    $0x21,%esi
  410c09:	75 26                	jne    0x410c31
  410c0b:	85 db                	test   %ebx,%ebx
  410c0d:	0f 85 71 02 00 00    	jne    0x410e84
  410c13:	85 d2                	test   %edx,%edx
  410c15:	0f 85 69 02 00 00    	jne    0x410e84
  410c1b:	39 54 24 1c          	cmp    %edx,0x1c(%esp)
  410c1f:	0f 85 5f 02 00 00    	jne    0x410e84
  410c25:	33 c0                	xor    %eax,%eax
  410c27:	5f                   	pop    %edi
  410c28:	5e                   	pop    %esi
  410c29:	5d                   	pop    %ebp
  410c2a:	5b                   	pop    %ebx
  410c2b:	83 c4 18             	add    $0x18,%esp
  410c2e:	c2 0c 00             	ret    $0xc
  410c31:	8b 4c 24 2c          	mov    0x2c(%esp),%ecx
  410c35:	8b c1                	mov    %ecx,%eax
  410c37:	e8 54 e2 00 00       	call   0x41ee90
  410c3c:	84 c0                	test   %al,%al
  410c3e:	74 16                	je     0x410c56
  410c40:	80 7c 24 17 00       	cmpb   $0x0,0x17(%esp)
  410c45:	75 0f                	jne    0x410c56
  410c47:	b8 05 00 00 00       	mov    $0x5,%eax
  410c4c:	5f                   	pop    %edi
  410c4d:	5e                   	pop    %esi
  410c4e:	5d                   	pop    %ebp
  410c4f:	5b                   	pop    %ebx
  410c50:	83 c4 18             	add    $0x18,%esp
  410c53:	c2 0c 00             	ret    $0xc
  410c56:	83 fe 1e             	cmp    $0x1e,%esi
  410c59:	75 72                	jne    0x410ccd
  410c5b:	85 db                	test   %ebx,%ebx
  410c5d:	74 0a                	je     0x410c69
  410c5f:	83 7b 24 2f          	cmpl   $0x2f,0x24(%ebx)
  410c63:	0f 84 1b 02 00 00    	je     0x410e84
  410c69:	8b 7c 24 1c          	mov    0x1c(%esp),%edi
  410c6d:	85 ff                	test   %edi,%edi
  410c6f:	0f 84 bd 01 00 00    	je     0x410e32
  410c75:	8b 91 a4 00 00 00    	mov    0xa4(%ecx),%edx
  410c7b:	8b 82 4c 09 00 00    	mov    0x94c(%edx),%eax
  410c81:	83 b8 5c 02 00 00 00 	cmpl   $0x0,0x25c(%eax)
  410c88:	0f 84 f6 01 00 00    	je     0x410e84
  410c8e:	8b 4f 44             	mov    0x44(%edi),%ecx
  410c91:	03 c9                	add    %ecx,%ecx
  410c93:	b8 56 55 55 55       	mov    $0x55555556,%eax
  410c98:	f7 e9                	imul   %ecx
  410c9a:	8b ca                	mov    %edx,%ecx
  410c9c:	c1 e9 1f             	shr    $0x1f,%ecx
  410c9f:	03 ca                	add    %edx,%ecx
  410ca1:	39 4f 40             	cmp    %ecx,0x40(%edi)
  410ca4:	0f 8d da 01 00 00    	jge    0x410e84
  410caa:	83 7f 24 1e          	cmpl   $0x1e,0x24(%edi)
  410cae:	0f 85 d0 01 00 00    	jne    0x410e84
  410cb4:	83 bf 34 01 00 00 01 	cmpl   $0x1,0x134(%edi)
  410cbb:	0f 84 c3 01 00 00    	je     0x410e84
  410cc1:	33 c0                	xor    %eax,%eax
  410cc3:	5f                   	pop    %edi
  410cc4:	5e                   	pop    %esi
  410cc5:	5d                   	pop    %ebp
  410cc6:	5b                   	pop    %ebx
  410cc7:	83 c4 18             	add    $0x18,%esp
  410cca:	c2 0c 00             	ret    $0xc
  410ccd:	80 7c 24 30 00       	cmpb   $0x0,0x30(%esp)
  410cd2:	74 11                	je     0x410ce5
  410cd4:	83 fe 04             	cmp    $0x4,%esi
  410cd7:	75 0c                	jne    0x410ce5
  410cd9:	8b c6                	mov    %esi,%eax
  410cdb:	5f                   	pop    %edi
  410cdc:	5e                   	pop    %esi
  410cdd:	5d                   	pop    %ebp
  410cde:	5b                   	pop    %ebx
  410cdf:	83 c4 18             	add    $0x18,%esp
  410ce2:	c2 0c 00             	ret    $0xc
  410ce5:	85 d2                	test   %edx,%edx
  410ce7:	74 50                	je     0x410d39
  410ce9:	83 fe 2b             	cmp    $0x2b,%esi
  410cec:	75 39                	jne    0x410d27
  410cee:	85 db                	test   %ebx,%ebx
  410cf0:	0f 85 8e 01 00 00    	jne    0x410e84
  410cf6:	8b 4c 24 18          	mov    0x18(%esp),%ecx
  410cfa:	56                   	push   %esi
  410cfb:	e8 80 61 05 00       	call   0x466e80
  410d00:	84 c0                	test   %al,%al
  410d02:	74 11                	je     0x410d15
  410d04:	8b 54 24 18          	mov    0x18(%esp),%edx
  410d08:	83 ba 34 01 00 00 01 	cmpl   $0x1,0x134(%edx)
  410d0f:	0f 85 1d 01 00 00    	jne    0x410e32
  410d15:	b8 2b 00 00 00       	mov    $0x2b,%eax
  410d1a:	e8 61 ac 05 00       	call   0x46b980
  410d1f:	84 c0                	test   %al,%al
  410d21:	0f 85 c5 00 00 00    	jne    0x410dec
  410d27:	8b 44 24 18          	mov    0x18(%esp),%eax
  410d2b:	83 78 24 30          	cmpl   $0x30,0x24(%eax)
  410d2f:	0f 84 4f 01 00 00    	je     0x410e84
  410d35:	8b 4c 24 2c          	mov    0x2c(%esp),%ecx
  410d39:	85 db                	test   %ebx,%ebx
  410d3b:	0f 84 91 00 00 00    	je     0x410dd2
  410d41:	56                   	push   %esi
  410d42:	8b cb                	mov    %ebx,%ecx
  410d44:	e8 37 61 05 00       	call   0x466e80
  410d49:	84 c0                	test   %al,%al
  410d4b:	74 0d                	je     0x410d5a
  410d4d:	83 bb 34 01 00 00 01 	cmpl   $0x1,0x134(%ebx)
  410d54:	0f 85 d8 00 00 00    	jne    0x410e32
  410d5a:	8b c6                	mov    %esi,%eax
  410d5c:	e8 1f ac 05 00       	call   0x46b980
  410d61:	84 c0                	test   %al,%al
  410d63:	0f 85 83 00 00 00    	jne    0x410dec
  410d69:	83 fe 03             	cmp    $0x3,%esi
  410d6c:	74 09                	je     0x410d77
  410d6e:	83 fe 17             	cmp    $0x17,%esi
  410d71:	0f 85 0d 01 00 00    	jne    0x410e84
  410d77:	8b 4c 24 2c          	mov    0x2c(%esp),%ecx
  410d7b:	8b 91 a4 00 00 00    	mov    0xa4(%ecx),%edx
  410d81:	8b 82 4c 09 00 00    	mov    0x94c(%edx),%eax
  410d87:	83 b8 5c 02 00 00 00 	cmpl   $0x0,0x25c(%eax)
  410d8e:	0f 84 f0 00 00 00    	je     0x410e84
  410d94:	8b 4b 44             	mov    0x44(%ebx),%ecx
  410d97:	03 c9                	add    %ecx,%ecx
  410d99:	b8 56 55 55 55       	mov    $0x55555556,%eax
  410d9e:	f7 e9                	imul   %ecx
  410da0:	8b ca                	mov    %edx,%ecx
  410da2:	c1 e9 1f             	shr    $0x1f,%ecx
  410da5:	03 ca                	add    %edx,%ecx
  410da7:	39 4b 40             	cmp    %ecx,0x40(%ebx)
  410daa:	0f 8d d4 00 00 00    	jge    0x410e84
  410db0:	3b 73 24             	cmp    0x24(%ebx),%esi
  410db3:	0f 85 cb 00 00 00    	jne    0x410e84
  410db9:	83 bb 34 01 00 00 01 	cmpl   $0x1,0x134(%ebx)
  410dc0:	0f 84 be 00 00 00    	je     0x410e84
  410dc6:	33 c0                	xor    %eax,%eax
  410dc8:	5f                   	pop    %edi
  410dc9:	5e                   	pop    %esi
  410dca:	5d                   	pop    %ebp
  410dcb:	5b                   	pop    %ebx
  410dcc:	83 c4 18             	add    $0x18,%esp
  410dcf:	c2 0c 00             	ret    $0xc
  410dd2:	8b 91 a4 00 00 00    	mov    0xa4(%ecx),%edx
  410dd8:	80 ba 34 09 00 00 00 	cmpb   $0x0,0x934(%edx)
  410ddf:	75 1a                	jne    0x410dfb
  410de1:	8b c6                	mov    %esi,%eax
  410de3:	e8 98 ab 05 00       	call   0x46b980
  410de8:	84 c0                	test   %al,%al
  410dea:	74 46                	je     0x410e32
  410dec:	b8 08 00 00 00       	mov    $0x8,%eax
  410df1:	5f                   	pop    %edi
  410df2:	5e                   	pop    %esi
  410df3:	5d                   	pop    %ebp
  410df4:	5b                   	pop    %ebx
  410df5:	83 c4 18             	add    $0x18,%esp
  410df8:	c2 0c 00             	ret    $0xc
  410dfb:	83 fe 2f             	cmp    $0x2f,%esi
  410dfe:	75 1c                	jne    0x410e1c
  410e00:	8b 4c 24 2c          	mov    0x2c(%esp),%ecx
  410e04:	57                   	push   %edi
  410e05:	55                   	push   %ebp
  410e06:	e8 35 f1 ff ff       	call   0x40ff40
  410e0b:	84 c0                	test   %al,%al
  410e0d:	75 23                	jne    0x410e32
  410e0f:	8d 46 d9             	lea    -0x27(%esi),%eax
  410e12:	5f                   	pop    %edi
  410e13:	5e                   	pop    %esi
  410e14:	5d                   	pop    %ebp
  410e15:	5b                   	pop    %ebx
  410e16:	83 c4 18             	add    $0x18,%esp
  410e19:	c2 0c 00             	ret    $0xc
  410e1c:	83 fe 2b             	cmp    $0x2b,%esi
  410e1f:	75 11                	jne    0x410e32
  410e21:	8b 54 24 2c          	mov    0x2c(%esp),%edx
  410e25:	8b cf                	mov    %edi,%ecx
  410e27:	8b c5                	mov    %ebp,%eax
  410e29:	e8 c2 e8 ff ff       	call   0x40f6f0
  410e2e:	84 c0                	test   %al,%al
  410e30:	74 52                	je     0x410e84
  410e32:	33 c0                	xor    %eax,%eax
  410e34:	5f                   	pop    %edi
  410e35:	5e                   	pop    %esi
  410e36:	5d                   	pop    %ebp
  410e37:	5b                   	pop    %ebx
  410e38:	83 c4 18             	add    $0x18,%esp
  410e3b:	c2 0c 00             	ret    $0xc
  410e3e:	8b 54 24 2c          	mov    0x2c(%esp),%edx
  410e42:	8b cf                	mov    %edi,%ecx
  410e44:	8b c5                	mov    %ebp,%eax
  410e46:	e8 a5 e8 ff ff       	call   0x40f6f0
  410e4b:	84 c0                	test   %al,%al
  410e4d:	75 0f                	jne    0x410e5e
  410e4f:	b8 03 00 00 00       	mov    $0x3,%eax
  410e54:	5f                   	pop    %edi
  410e55:	5e                   	pop    %esi
  410e56:	5d                   	pop    %ebp
  410e57:	5b                   	pop    %ebx
  410e58:	83 c4 18             	add    $0x18,%esp
  410e5b:	c2 0c 00             	ret    $0xc
  410e5e:	83 7c 24 24 00       	cmpl   $0x0,0x24(%esp)
  410e63:	75 1f                	jne    0x410e84
  410e65:	83 7c 24 18 00       	cmpl   $0x0,0x18(%esp)
  410e6a:	75 18                	jne    0x410e84
  410e6c:	33 c0                	xor    %eax,%eax
  410e6e:	5f                   	pop    %edi
  410e6f:	5e                   	pop    %esi
  410e70:	5d                   	pop    %ebp
  410e71:	5b                   	pop    %ebx
  410e72:	83 c4 18             	add    $0x18,%esp
  410e75:	c2 0c 00             	ret    $0xc
  410e78:	8b c1                	mov    %ecx,%eax
  410e7a:	5f                   	pop    %edi
  410e7b:	5e                   	pop    %esi
  410e7c:	5d                   	pop    %ebp
  410e7d:	5b                   	pop    %ebx
  410e7e:	83 c4 18             	add    $0x18,%esp
  410e81:	c2 0c 00             	ret    $0xc
  410e84:	5f                   	pop    %edi
  410e85:	5e                   	pop    %esi
  410e86:	5d                   	pop    %ebp
  410e87:	b8 01 00 00 00       	mov    $0x1,%eax
  410e8c:	5b                   	pop    %ebx
  410e8d:	83 c4 18             	add    $0x18,%esp
  410e90:	c2 0c 00             	ret    $0xc
  410e93:	cc                   	int3
  410e94:	cc                   	int3
  410e95:	cc                   	int3
  410e96:	cc                   	int3
  410e97:	cc                   	int3
  410e98:	cc                   	int3
  410e99:	cc                   	int3
  410e9a:	cc                   	int3
  410e9b:	cc                   	int3
  410e9c:	cc                   	int3
  410e9d:	cc                   	int3
  410e9e:	cc                   	int3
  410e9f:	cc                   	int3
  410ea0:	55                   	push   %ebp
  410ea1:	8b ec                	mov    %esp,%ebp
  410ea3:	83 e4 f8             	and    $0xfffffff8,%esp
  410ea6:	83 ec 10             	sub    $0x10,%esp
  410ea9:	8b 87 a4 00 00 00    	mov    0xa4(%edi),%eax
  410eaf:	8b 88 20 03 00 00    	mov    0x320(%eax),%ecx
  410eb5:	8b 57 40             	mov    0x40(%edi),%edx
  410eb8:	53                   	push   %ebx
  410eb9:	8b 99 0c 01 00 00    	mov    0x10c(%ecx),%ebx
  410ebf:	56                   	push   %esi
  410ec0:	8b b1 08 01 00 00    	mov    0x108(%ecx),%esi
  410ec6:	8b 4f 44             	mov    0x44(%edi),%ecx
  410ec9:	2b f2                	sub    %edx,%esi
  410ecb:	2b d9                	sub    %ecx,%ebx
  410ecd:	83 b8 74 08 00 00 00 	cmpl   $0x0,0x874(%eax)
  410ed4:	c6 44 24 0d 00       	movb   $0x0,0xd(%esp)
  410ed9:	c6 44 24 0e 00       	movb   $0x0,0xe(%esp)
  410ede:	c6 44 24 0f 00       	movb   $0x0,0xf(%esp)
  410ee3:	74 26                	je     0x410f0b
  410ee5:	8b 80 74 08 00 00    	mov    0x874(%eax),%eax
  410eeb:	03 cb                	add    %ebx,%ecx
  410eed:	89 44 24 10          	mov    %eax,0x10(%esp)
  410ef1:	8b 00                	mov    (%eax),%eax
  410ef3:	51                   	push   %ecx
  410ef4:	8b 4c 24 14          	mov    0x14(%esp),%ecx
  410ef8:	03 d6                	add    %esi,%edx
  410efa:	52                   	push   %edx
  410efb:	8b                   	.byte 0x8b
  410efc:	90                   	nop
  410efd:	10 01                	adc    %al,(%ecx)
	...
