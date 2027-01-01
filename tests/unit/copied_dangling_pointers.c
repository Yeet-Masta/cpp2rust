// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The bytes of a struct may be copied although a pointer in it is dangling.
#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
struct token {
  const char *text;
  int length;
};
struct parser {
  int depth;
  struct token last;
  char name[8];
};
int main(void) {
  struct parser p = {1, {0, 0}, "parser"};
  char *text = malloc(8);
  strcpy(text, "create");
  p.last.text = text;
  p.last.length = 6;
  free(text);
  char saved[sizeof(struct token)];
  memcpy(saved, &p.last, sizeof saved);
  memset(&p.last, 0, sizeof p.last);
  p.last.text = "nested";
  printf("%s %d\n", p.last.text, p.last.length);
  memcpy(&p.last, saved, sizeof saved);
  printf("%d %s\n", p.last.length, p.name);
  struct parser copy;
  memcpy((char *)&copy + offsetof(struct parser, name),
         (char *)&p + offsetof(struct parser, name), 8);
  printf("%s\n", copy.name);
  return 0;
}
