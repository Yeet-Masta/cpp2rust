// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The contexts of glibc, which the runtime adds its own number to. Without a
// namespace.
#ifndef _SYS_UCONTEXT_H
#define _SYS_UCONTEXT_H 1

#include <bits/types.h>
#include <bits/types/sigset_t.h>
#include <bits/types/stack_t.h>
#include <features.h>

#pragma GCC system_header
#ifdef __USE_MISC
#define __ctx(name) name
#define NGREG 23
#else
#define __ctx(name) __##name
#endif

// Not a system header, even if one includes it.
# 24 "sys/ucontext.h"
typedef long long greg_t;
typedef greg_t gregset_t[23];

#ifdef __USE_GNU
enum {
  REG_R8 = 0,
  REG_R9,
  REG_R10,
  REG_R11,
  REG_R12,
  REG_R13,
  REG_R14,
  REG_R15,
  REG_RDI,
  REG_RSI,
  REG_RBP,
  REG_RBX,
  REG_RDX,
  REG_RAX,
  REG_RCX,
  REG_RSP,
  REG_RIP,
  REG_EFL,
  REG_CSGSFS,
  REG_ERR,
  REG_TRAPNO,
  REG_OLDMASK,
  REG_CR2
};
#endif

struct _libc_fpxreg {
  unsigned short __ctx(significand)[4];
  unsigned short __ctx(exponent);
  unsigned short __glibc_reserved1[3];
};

struct _libc_xmmreg {
  __uint32_t __ctx(element)[4];
};

struct _libc_fpstate {
  __uint16_t __ctx(cwd);
  __uint16_t __ctx(swd);
  __uint16_t __ctx(ftw);
  __uint16_t __ctx(fop);
  __uint64_t __ctx(rip);
  __uint64_t __ctx(rdp);
  __uint32_t __ctx(mxcsr);
  __uint32_t __ctx(mxcr_mask);
  struct _libc_fpxreg _st[8];
  struct _libc_xmmreg _xmm[16];
  __uint32_t __glibc_reserved1[24];
};

typedef struct _libc_fpstate *fpregset_t;

typedef struct {
  gregset_t __ctx(gregs);
  fpregset_t __ctx(fpregs);
  unsigned long long __reserved1[8];
} mcontext_t;

typedef struct ucontext_t {
  unsigned long __ctx(uc_flags);
  struct ucontext_t *uc_link;
  stack_t uc_stack;
  mcontext_t uc_mcontext;
  sigset_t uc_sigmask;
  struct _libc_fpstate __fpregs_mem;
  unsigned long long __ssp[4];
  unsigned long __place;
} ucontext_t;

#undef __ctx
#endif
