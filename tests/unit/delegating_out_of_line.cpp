// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstdio>
class W {
public:
  explicit W(int n);
  W(int n, int *b);
  ~W();
  int *b_ = nullptr;
  int n_ = 0;
  bool own_ = false;
};
static int storage[4] = {1, 2, 3, 4};
W::W(int n) : W(n, storage) { own_ = true; }
W::W(int n, int *b) {
  b_ = b;
  n_ = n;
  own_ = false;
}
W::~W() { std::printf("~W %d\n", own_); }
int main() {
  W w(3);
  std::printf("%d %d %d\n", w.n_, w.own_, w.b_[2]);
}
