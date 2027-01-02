// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <new>

template <typename T1> T1 *f5(T1 *a0) { return std::launder(a0); }

using t1 = std::align_val_t;

void *f6(std::size_t a0, std::align_val_t a1) { return ::operator new(a0, a1); }

void f7(void *a0, std::align_val_t a1) { return ::operator delete(a0, a1); }

void *f8(std::size_t a0, std::align_val_t a1) {
  return ::operator new[](a0, a1);
}

void f9(void *a0, std::align_val_t a1) { return ::operator delete[](a0, a1); }

void f10(void *a0, std::size_t a1) { return ::operator delete(a0, a1); }

void f11(void *a0, std::size_t a1) { return ::operator delete[](a0, a1); }

using t2 = std::nothrow_t;

const std::nothrow_t &f12() { return std::nothrow; }

void *f13(std::size_t a0, const std::nothrow_t &a1) {
  return ::operator new(a0, a1);
}

void *f14(std::size_t a0, const std::nothrow_t &a1) {
  return ::operator new[](a0, a1);
}

void f16(void *a0, void *a1) { return ::operator delete(a0, a1); }

void f17(void *a0, void *a1) { return ::operator delete[](a0, a1); }

void f18(void *a0, std::size_t a1, std::align_val_t a2) {
  return ::operator delete(a0, a1, a2);
}

void f19(void *a0, std::size_t a1, std::align_val_t a2) {
  return ::operator delete[](a0, a1, a2);
}

void *f20(std::size_t a0, std::align_val_t a1, const std::nothrow_t &a2) {
  return ::operator new(a0, a1, a2);
}

void *f21(std::size_t a0, std::align_val_t a1, const std::nothrow_t &a2) {
  return ::operator new[](a0, a1, a2);
}

void f22(void *a0, const std::nothrow_t &a1) {
  return ::operator delete(a0, a1);
}

void f23(void *a0, const std::nothrow_t &a1) {
  return ::operator delete[](a0, a1);
}

void f24(void *a0, std::align_val_t a1, const std::nothrow_t &a2) {
  return ::operator delete(a0, a1, a2);
}

void f25(void *a0, std::align_val_t a1, const std::nothrow_t &a2) {
  return ::operator delete[](a0, a1, a2);
}
