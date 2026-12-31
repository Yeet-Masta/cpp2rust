// translation-fail: refcount, unsafe
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

int main(void) {
  int x = 3, y;
  __asm__("addl $4, %0" : "=r"(y) : "0"(x));
  return y - 7;
}
