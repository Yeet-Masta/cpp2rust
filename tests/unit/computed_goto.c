// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <stddef.h>
#include <stdio.h>
enum { PUSH, ADD, MUL, DUP, JNZ, DEC, PRINT, HALT };
static int run(const int *code) {
  static void *const table[] = {
      [PUSH] = &&push, [ADD] = &&add, [MUL] = &&mul,     [DUP] = &&dup,
      [JNZ] = &&jnz,   [DEC] = &&dec, [PRINT] = &&print, [HALT] = &&halt,
  };
  int stack[16], *sp = stack;
  const int *pc = code;
#define NEXT goto *table[*pc++]
  NEXT;
push:
  *sp++ = *pc++;
  NEXT;
add:
  --sp;
  sp[-1] += *sp;
  NEXT;
mul:
  --sp;
  sp[-1] *= *sp;
  NEXT;
dup:
  sp[0] = sp[-1];
  ++sp;
  NEXT;
jnz:
  if (sp[-1]) {
    pc = code + *pc;
    NEXT;
  }
  ++pc;
  NEXT;
dec:
  --sp[-1];
  NEXT;
print:
  printf("%d\n", sp[-1]);
  NEXT;
halt:
  return (int)(sp - stack);
}
static int offsets(int n) {
  static const int table[] = {&&zero - &&zero, &&one - &&zero, &&two - &&zero};
  int total = 0;
  while (1) {
    if (n < 0)
      return total;
    void *next = &&zero + table[n-- % 3];
    goto *next;
  zero:
    total += 1;
    continue;
  one:
    total += 10;
    continue;
  two:
    total += 100;
  }
}
static const char *state(const char *s) {
  void *next = &&start;
  for (; *s; ++s) {
    goto *next;
  start:
    next = *s == 'a' ? &&seen : &&start;
    continue;
  seen:
    if (*s == 'b')
      goto found;
    next = &&start;
  }
  return "no";
found:
  return s;
}
int main(void) {
  int code[] = {PUSH, 3,   PRINT, DEC, JNZ,   2,   PUSH,
                5,    ADD, DUP,   MUL, PRINT, HALT};
  printf("%d\n", run(code));
  printf("%d\n", offsets(7));
  printf("%s %s\n", state("xxabyy"), state("ba"));
  return 0;
}
