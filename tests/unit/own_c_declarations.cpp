// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Declarations of C functions by the program, and a constant argv.
extern "C" void abort(void);
extern "C" int printf(const char *, ...);
extern "C" void exit(int);
extern "C" __SIZE_TYPE__ strlen(const char *);
extern "C" void *memcpy(void *, const void *, __SIZE_TYPE__);
int main(int argc, const char *argv[]) {
  char b[4];
  memcpy(b, "abc", 4);
  printf("%d %s\n", (int)strlen(b), b);
  if (argc > 5)
    abort();
  if (!argv[0])
    abort();
  exit(0);
}
