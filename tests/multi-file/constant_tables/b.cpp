// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#define X4(x) x, x + 1, x + 2, x + 3
#define X16(x) X4(x), X4(x + 50), X4(x * 3), X4(x ^ 5)
#define X64(x) X16(x), X16(x + 200), X16(x + 1000), X16(x * 7)
#define X512(x)                                                                \
  X64(x), X64(x + 1), X64(x + 2), X64(x + 3), X64(x + 4), X64(x + 5),          \
      X64(x + 6), X64(x + 7)

extern const unsigned short large[] = {X512(1), X512(2), X512(3), X512(4),
                                       X512(5), X512(6), X512(7), X512(8)};
extern const int small[] = {1, 2, 3};
static int value = 42;
extern int *const pointer = &value;
