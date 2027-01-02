// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The functions of the C++ ABI for arrays and exceptions.
#include <cstdio>
#include <cxxabi.h>
#include <exception>
#include <new>
#include <string>
static int live, built;
struct Node {
  int id;
  std::string name;
};
void make(void *p) {
  if (built == 3)
    throw 7;
  new (p) Node{built++, "n"};
  ++live;
}
void kill(void *p) {
  static_cast<Node *>(p)->~Node();
  --live;
}
int main() {
  built = -10;
  Node *a =
      static_cast<Node *>(abi::__cxa_vec_new(4, sizeof(Node), 16, make, kill));
  printf("%d %d %zu\n", live, a[2].id, reinterpret_cast<size_t *>(a)[-1]);
  abi::__cxa_vec_delete(a, sizeof(Node), 16, kill);
  printf("%d\n", live);
  built = 0;
  try {
    abi::__cxa_vec_new(5, sizeof(Node), 16, make, kill);
  } catch (int e) {
    printf("%d %d\n", e, live);
    printf("%s\n", abi::__cxa_current_exception_type()->name());
  }
  printf("%d\n", abi::__cxa_current_exception_type() == nullptr);
  try {
    abi::__cxa_bad_cast();
  } catch (std::bad_cast &e) {
    puts(e.what());
  }
}
