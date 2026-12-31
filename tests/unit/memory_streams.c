// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The streams of fmemopen and open_memstream.

#define _GNU_SOURCE
#include <stdio.h>
#include <string.h>
int main(void) {
  char b[8] = "ab\0cd";
  char o[16] = {0};
  FILE *f = fmemopen(b, 8, "r");
  printf("%zu\n", fread(o, 1, 16, f));
  fseek(f, 0, SEEK_END);
  printf("%ld\n", ftell(f));
  fclose(f);
  f = fmemopen(b, 8, "r+");
  printf("%zu\n", fread(o, 1, 16, f));
  fseek(f, 0, SEEK_END);
  printf("%ld\n", ftell(f));
  fclose(f);
  f = fmemopen(b, 8, "w");
  printf("%d ", (int)strlen(b));
  fputs("xyzxyzxyzxyz", f);
  printf("%d\n", fflush(f));
  fclose(f);
  fwrite(b, 1, 8, stdout);
  puts("");
  f = fmemopen(b, 8, "a");
  printf("%ld\n", ftell(f));
  fclose(f);
  strcpy(b, "abc");
  f = fmemopen(b, 8, "a+");
  fputs("de", f);
  fclose(f);
  puts(b);
  f = fmemopen(NULL, 8, "w+");
  fputs("hello", f);
  rewind(f);
  printf("%s\n", fgets(o, 16, f));
  fclose(f);
  char *p;
  size_t n;
  f = open_memstream(&p, &n);
  fprintf(f, "%d-%s", 5, "xx");
  fflush(f);
  printf("%s %zu\n", p, n);
  fputs("more", f);
  fseek(f, 1, SEEK_SET);
  fflush(f);
  printf("%s %zu\n", p, n);
  fclose(f);
  printf("%s %zu\n", p, n);
  return 0;
}
