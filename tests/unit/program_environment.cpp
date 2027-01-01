// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The third parameter of main, replaced operators and names of the library.
typedef __SIZE_TYPE__ size_t;
extern "C" int printf(const char *, ...);
extern "C" void abort();
void operator delete(void *p) noexcept {
  printf("delete\n");
  __builtin_free(p);
}
struct S {
  int a = 3;
  void *operator new(__SIZE_TYPE__ n) { return ::operator new(n); }
};
int move(int a) { return a + 1; }
struct string {
  int s;
};
int main(int argc, char **argv, char **envp) {
  int *p = new int(4);
  printf("%d %d\n", *p, envp != nullptr);
  delete p;
  S *s = new S;
  printf("%d %d\n", s->a, move(1));
  delete s;
  void *q = __builtin_operator_new(8);
  __builtin_operator_delete(q);
  string t{5};
  printf("%d %d %d\n", t.s, __is_enum(S), __is_trivially_copyable(S));
  bool b = __has_trivial_copy(S);
  if (!b)
    abort();
  return 0;
}
