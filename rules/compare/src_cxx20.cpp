// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <compare>

typedef std::strong_ordering t1;

typedef std::weak_ordering t2;

typedef std::partial_ordering t3;

const std::strong_ordering &f1() { return std::strong_ordering::less; }

const std::strong_ordering &f2() { return std::strong_ordering::equal; }

const std::strong_ordering &f3() { return std::strong_ordering::equivalent; }

const std::strong_ordering &f4() { return std::strong_ordering::greater; }

bool f5(std::strong_ordering a0, std::strong_ordering a1) { return a0 == a1; }

template <typename T1> bool f6(std::strong_ordering a0, T1 a1) {
  return a0 == 0;
}

template <typename T1> bool f7(std::strong_ordering a0, T1 a1) {
  return a0 < 0;
}

template <typename T1> bool f8(std::strong_ordering a0, T1 a1) {
  return a0 > 0;
}

template <typename T1> bool f9(std::strong_ordering a0, T1 a1) {
  return a0 <= 0;
}

template <typename T1> bool f10(std::strong_ordering a0, T1 a1) {
  return a0 >= 0;
}

const std::weak_ordering &f11() { return std::weak_ordering::less; }

const std::weak_ordering &f12() { return std::weak_ordering::equivalent; }

const std::weak_ordering &f13() { return std::weak_ordering::greater; }

const std::partial_ordering &f14() { return std::partial_ordering::less; }

const std::partial_ordering &f15() { return std::partial_ordering::equivalent; }

const std::partial_ordering &f16() { return std::partial_ordering::greater; }

const std::partial_ordering &f17() { return std::partial_ordering::unordered; }

bool f18(std::weak_ordering a0, std::weak_ordering a1) { return a0 == a1; }

bool f19(std::partial_ordering a0, std::partial_ordering a1) {
  return a0 == a1;
}

template <typename T1> bool f20(std::weak_ordering a0, T1 a1) {
  return a0 == 0;
}

template <typename T1> bool f21(std::weak_ordering a0, T1 a1) { return a0 < 0; }

template <typename T1> bool f22(std::weak_ordering a0, T1 a1) { return a0 > 0; }

template <typename T1> bool f23(std::weak_ordering a0, T1 a1) {
  return a0 <= 0;
}

template <typename T1> bool f24(std::weak_ordering a0, T1 a1) {
  return a0 >= 0;
}

template <typename T1> bool f25(std::partial_ordering a0, T1 a1) {
  return a0 == 0;
}

template <typename T1> bool f26(std::partial_ordering a0, T1 a1) {
  return a0 < 0;
}

template <typename T1> bool f27(std::partial_ordering a0, T1 a1) {
  return a0 > 0;
}

template <typename T1> bool f28(std::partial_ordering a0, T1 a1) {
  return a0 <= 0;
}

template <typename T1> bool f29(std::partial_ordering a0, T1 a1) {
  return a0 >= 0;
}

std::weak_ordering f30(std::strong_ordering a0) {
  return a0.operator std::weak_ordering();
}

std::partial_ordering f31(std::strong_ordering a0) {
  return a0.operator std::partial_ordering();
}

std::partial_ordering f32(std::weak_ordering a0) {
  return a0.operator std::partial_ordering();
}

bool f33(std::partial_ordering a0) { return std::is_eq(a0); }

bool f34(std::partial_ordering a0) { return std::is_neq(a0); }

bool f35(std::partial_ordering a0) { return std::is_lt(a0); }

bool f36(std::partial_ordering a0) { return std::is_lteq(a0); }

bool f37(std::partial_ordering a0) { return std::is_gt(a0); }

bool f38(std::partial_ordering a0) { return std::is_gteq(a0); }

template <typename T1> bool f39(T1 a0, std::strong_ordering a1) {
  return 0 < a1;
}

template <typename T1> bool f40(T1 a0, std::strong_ordering a1) {
  return 0 > a1;
}

template <typename T1> bool f41(T1 a0, std::strong_ordering a1) {
  return 0 <= a1;
}

template <typename T1> bool f42(T1 a0, std::strong_ordering a1) {
  return 0 >= a1;
}

template <typename T1> bool f43(T1 a0, std::weak_ordering a1) { return 0 < a1; }

template <typename T1> bool f44(T1 a0, std::weak_ordering a1) { return 0 > a1; }

template <typename T1> bool f45(T1 a0, std::weak_ordering a1) {
  return 0 <= a1;
}

template <typename T1> bool f46(T1 a0, std::weak_ordering a1) {
  return 0 >= a1;
}

template <typename T1> bool f47(T1 a0, std::partial_ordering a1) {
  return 0 < a1;
}

template <typename T1> bool f48(T1 a0, std::partial_ordering a1) {
  return 0 > a1;
}

template <typename T1> bool f49(T1 a0, std::partial_ordering a1) {
  return 0 <= a1;
}

template <typename T1> bool f50(T1 a0, std::partial_ordering a1) {
  return 0 >= a1;
}

// A rewritten comparison with reversed operands.
template <typename T1>
std::strong_ordering f51(T1 a0, std::strong_ordering a1) {
  return 0 <=> a1;
}

template <typename T1> std::weak_ordering f52(T1 a0, std::weak_ordering a1) {
  return 0 <=> a1;
}

template <typename T1>
std::partial_ordering f53(T1 a0, std::partial_ordering a1) {
  return 0 <=> a1;
}

template <typename T1>
std::strong_ordering f54(std::strong_ordering a0, T1 a1) {
  return a0 <=> 0;
}

template <typename T1> std::weak_ordering f55(std::weak_ordering a0, T1 a1) {
  return a0 <=> 0;
}

template <typename T1>
std::partial_ordering f56(std::partial_ordering a0, T1 a1) {
  return a0 <=> 0;
}
