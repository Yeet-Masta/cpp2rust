// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The object of setjmp.h, without a namespace.
#ifndef __jmp_buf_tag_defined
#define __jmp_buf_tag_defined 1

// Not a system header, even if one includes it.
# 10 "bits/types/struct___jmp_buf_tag.h"
struct __jmp_buf_tag {
  // The call of the function, and the call to setjmp in it.
  unsigned long __target[2];
  int __mask_was_saved;
  unsigned long __saved_mask;
};

#endif
