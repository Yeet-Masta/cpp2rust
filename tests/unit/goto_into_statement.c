// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <stdio.h>
int into_loop(int n) {
  int i = 0, s = 0;
  if (n > 5)
    goto mid;
  for (i = 0; i < n; i++) {
    s += 1;
  mid:
    s += 10;
    if (s > 100)
      break;
    if (i == 2)
      continue;
    s += 1000;
  }
  return s;
}
int into_if(int a) {
  int r = 0;
  if (a == 1)
    goto in;
  if (a == 2) {
    r = 5;
  in:
    r += 7;
  } else {
    r = 100;
    goto in2;
  }
  r++;
  if (r < 0) {
  in2:
    r += 2;
  }
  return r;
}
int into_while(int n) {
  int x = n;
  goto test;
  while (x > 0) {
    printf("w%d ", x);
    x -= 2;
  test:
    if (x == 5) {
      x--;
      goto test;
    }
    printf("t%d ", x);
  }
  return x;
}
int range(int c) {
  switch (c) {
  case 'a' ... 'f':
    return c - 'a' + 10;
  case '0' ... '9':
    return c - '0';
  default:
    return -1;
  }
}
int shadow(int x) {
  int t = 1;
  if (x)
    goto l;
  {
    int t = 50;
  l:
    t = 7;
    x += t;
  }
  {
    int t = 3;
    x += t;
  }
  return x * 100 + t;
}
int before(int v) {
  int y;
  switch (v) {
    y = 3;
    int z;
  case 0:
    z = 4;
    y = 1;
    break;
  case 1:
    y = 2;
    z = y;
    y += z;
  }
  return v < 2 ? y : 0;
}
int nosw(int v) {
  switch (v)
  case 3:
    return 1;
  return 0;
}
void sendn(char *to, const char *from, int count) {
  int n = (count + 7) / 8;
  switch (count % 8) {
  case 0:
    do {
      *to++ = *from++;
    case 7:
      *to++ = *from++;
    case 6:
      *to++ = *from++;
    case 5:
      *to++ = *from++;
    case 4:
      *to++ = *from++;
    case 3:
      *to++ = *from++;
    case 2:
      *to++ = *from++;
    case 1:
      *to++ = *from++;
    } while (--n > 0);
  }
}
struct co {
  int state, i;
};
int gen(struct co *c) {
  switch (c->state) {
  case 0:
    for (c->i = 0; c->i < 3; c->i++) {
      c->state = 1;
      return c->i;
    case 1:;
    }
    c->state = 2;
  case 2:;
  }
  return -1;
}
int inner(int k) {
  int r = 0;
  for (int j = 0; j < 4; j++) {
    switch (k) {
    case 1:
      while (r < 100) {
        r += 9;
        if (r % 2)
          continue;
        if (r > 40)
          break;
      case 2:
        r += 4;
      }
      break;
    case 3:
      if (j == 2)
        continue;
      {
      default:
        r += j;
      }
    }
  }
  return r;
}
int in_switch(int v) {
  int n = 0;
again:
  switch (v) {
  case 1:
    n += 1;
    v = 2;
    goto again;
  case 2:
    n += 10;
    goto deep;
  case 3: {
    n += 100;
  deep:
    n += 1000;
    break;
  }
  case 4:
    goto done;
  }
  n += 5;
done:
  return n;
}
int unused(int x) {
  if (x) {
    x++;
  }
lab:
  __attribute__((unused));
  return x;
}
int main(void) {
  for (int i = 0; i < 9; i++)
    printf("%d %d %d %d %d %d | ", into_loop(i), into_if(i), shadow(i),
           before(i), nosw(i), into_while(i));
  printf("\n%d %d %d\n", range('c'), range('7'), range('z'));
  char b[32] = {0};
  sendn(b, "hello duff device!", 19);
  printf("%s\n", b);
  struct co c = {0, 0};
  for (int i = 0; i < 5; i++)
    printf("%d ", gen(&c));
  for (int i = 0; i < 5; i++)
    printf("%d %d ", inner(i), in_switch(i));
  printf("%d\n", unused(2));
  return 0;
}
