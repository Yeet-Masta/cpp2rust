// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The limit of a loop that takes several elements at once may be before the
// first one.
#include <cstdint>
#include <cstdio>
#include <vector>
struct P {
  int x, y;
};
template <class T> void check(const T *begin, const T *limit) {
  const T *limit8 = limit - 7;
  int fast = 0, slow = 0;
  const T *p = begin;
  while (p < limit8) {
    p += 8;
    ++fast;
  }
  while (p < limit) {
    ++p;
    ++slow;
  }
  std::printf("%d %d %d%d%d%d %td\n", fast, slow, begin >= limit8,
              limit8 <= begin, limit8 > begin, limit8 == begin, limit8 - begin);
}
int main() {
  const char *text = "abcdef";
  check(text, text + 6);
  int a[3] = {1, 2, 3};
  check(a, a + 3);
  std::vector<double> v(5);
  check(v.data(), v.data() + 5);
  P q[2];
  check(q, q + 2);
  check(&q[0].x, &q[0].x + 1);
  unsigned char *h = new unsigned char[4];
  check(h, h + 4);
  check(reinterpret_cast<const uint16_t *>(h),
        reinterpret_cast<const uint16_t *>(h + 4));
  delete[] h;
  const void *l = text - 2;
  std::printf("%d\n", l < static_cast<const void *>(text));
}
