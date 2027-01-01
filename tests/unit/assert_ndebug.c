// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// assert is defined anew by each inclusion of <assert.h>.
#define NDEBUG 1
#include <assert.h>
#include <stdio.h>
static int calls;
static int count(void) { return ++calls; }
static int without(void) {
  assert(missing(3) > 2);
  assert(count() == 7);
  return calls;
}
#undef NDEBUG
#include <assert.h>
static int with(void) {
  assert(count() == 1);
  const char *p = "x";
  assert(p);
  assert(p && "message");
  return calls;
}
#define NDEBUG
#include <assert.h>
static int again(int x) {
  if (x)
    assert(count() == 0);
  else
    calls = 10;
  return calls;
}
int main(void) {
  printf("%d %d %d\n", without(), with(), again(1));
  return 0;
}
