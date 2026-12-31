// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// if_nameindex, whose result has pointers. Without a namespace.
#ifndef CPP2RUST_LIBRARY_NET_IF_H
#define CPP2RUST_LIBRARY_NET_IF_H

#define if_nameindex(...) __system_if_nameindex(__VA_ARGS__)
#define if_freenameindex(names) __system_if_freenameindex(names)
#include_next <net/if.h>
#undef if_nameindex
#undef if_freenameindex

#ifdef __USE_MISC
#include <stdlib.h>
#include <string.h>

#pragma GCC system_header
#ifdef __cplusplus
extern "C" {
#endif
// The number of the interface at the position, or 0.
unsigned __cpp2rust_interface(int position);
#ifdef __cplusplus
}
#endif

// Not a system header, even if one includes it.
# 30 "net/if.h"
static inline struct if_nameindex *if_nameindex(void) {
  int count = 0;
  while (__cpp2rust_interface(count) != 0) {
    ++count;
  }
  struct if_nameindex *names =
      (struct if_nameindex *)calloc(count + 1, sizeof(struct if_nameindex));
  for (int i = 0; i < count; ++i) {
    char name[IF_NAMESIZE] = "";
    names[i].if_index = __cpp2rust_interface(i);
    if_indextoname(names[i].if_index, name);
    names[i].if_name = strdup(name);
  }
  return names;
}

static inline void if_freenameindex(struct if_nameindex *names) {
  for (struct if_nameindex *name = names; name->if_name; ++name) {
    free(name->if_name);
  }
  free(names);
}
#endif

#endif
