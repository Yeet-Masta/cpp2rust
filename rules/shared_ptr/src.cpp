// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstddef>
#include <memory>
#include <utility>

template <typename T1> using t1 = std::shared_ptr<T1>;
template <typename T1> using t2 = std::weak_ptr<T1>;

template <typename T1> std::shared_ptr<T1> f1() {
  return std::shared_ptr<T1>();
}

template <typename T1> std::shared_ptr<T1> f2(std::nullptr_t) {
  return std::shared_ptr<T1>(nullptr);
}

template <typename T1, typename T2> std::shared_ptr<T1> f3(T2 *p) {
  return std::shared_ptr<T1>(p);
}

template <typename T1> std::shared_ptr<T1> f4(const std::shared_ptr<T1> &o) {
  return std::shared_ptr<T1>(o);
}

template <typename T1> std::shared_ptr<T1> f5(std::shared_ptr<T1> &&o) {
  return std::shared_ptr<T1>(std::move(o));
}

template <typename T1, typename T2>
std::shared_ptr<T1> f6(const std::shared_ptr<T2> &o) {
  return std::shared_ptr<T1>(o);
}

template <typename T1, typename T2>
std::shared_ptr<T1> f7(std::shared_ptr<T2> &&o) {
  return std::shared_ptr<T1>(std::move(o));
}

template <typename T1, typename T2>
std::shared_ptr<T1> f8(std::unique_ptr<T2> &&o) {
  return std::shared_ptr<T1>(std::move(o));
}

template <typename T1, typename T2>
std::shared_ptr<T1> f9(const std::shared_ptr<T2> &o, T1 *p) {
  return std::shared_ptr<T1>(o, p);
}

template <typename T1, typename... T2> std::shared_ptr<T1> f11(T2 &&...a0) {
  return std::make_shared<T1>(std::forward<T2>(a0)...);
}

template <typename T1>
std::shared_ptr<T1> &f12(std::shared_ptr<T1> &dst,
                         const std::shared_ptr<T1> &src) {
  return dst = src;
}

template <typename T1>
std::shared_ptr<T1> &f13(std::shared_ptr<T1> &dst, std::shared_ptr<T1> &&src) {
  return dst = std::move(src);
}

template <typename T1, typename T2>
std::shared_ptr<T1> &f14(std::shared_ptr<T1> &dst,
                         const std::shared_ptr<T2> &src) {
  return dst = src;
}

template <typename T1, typename T2>
std::shared_ptr<T1> &f15(std::shared_ptr<T1> &dst, std::shared_ptr<T2> &&src) {
  return dst = std::move(src);
}

template <typename T1, typename T2>
std::shared_ptr<T1> &f16(std::shared_ptr<T1> &dst, std::unique_ptr<T2> &&src) {
  return dst = std::move(src);
}

template <typename T1> void f17(std::shared_ptr<T1> &o) { return o.reset(); }

template <typename T1, typename T2> void f18(std::shared_ptr<T1> &o, T2 *p) {
  return o.reset(p);
}

template <typename T1> T1 *f19(const std::shared_ptr<T1> &o) { return o.get(); }

template <typename T1> T1 &f20(const std::shared_ptr<T1> &o) { return *o; }

template <typename T1> T1 *f21(const std::shared_ptr<T1> &o) {
  return o.operator->();
}

template <typename T1> long f22(const std::shared_ptr<T1> &o) {
  return o.use_count();
}

template <typename T1> bool f23(const std::shared_ptr<T1> &o) {
  return o.operator bool();
}

template <typename T1, typename T2>
bool f24(const std::shared_ptr<T1> &a, const std::shared_ptr<T2> &b) {
  return a == b;
}

template <typename T1> bool f25(const std::shared_ptr<T1> &o, std::nullptr_t) {
  return o == nullptr;
}

template <typename T1>
void f28(std::shared_ptr<T1> &a, std::shared_ptr<T1> &b) {
  return a.swap(b);
}

template <typename T1, typename T2>
std::shared_ptr<T1> f29(const std::shared_ptr<T2> &o) {
  return std::static_pointer_cast<T1>(o);
}

template <typename T1, typename T2>
std::shared_ptr<T1> f30(const std::shared_ptr<T2> &o) {
  return std::dynamic_pointer_cast<T1>(o);
}

template <typename T1> std::weak_ptr<T1> f40() { return std::weak_ptr<T1>(); }

template <typename T1, typename T2>
std::weak_ptr<T1> f41(const std::shared_ptr<T2> &o) {
  return std::weak_ptr<T1>(o);
}

template <typename T1> std::weak_ptr<T1> f42(const std::weak_ptr<T1> &o) {
  return std::weak_ptr<T1>(o);
}

template <typename T1> std::weak_ptr<T1> f43(std::weak_ptr<T1> &&o) {
  return std::weak_ptr<T1>(std::move(o));
}

template <typename T1, typename T2>
std::weak_ptr<T1> &f44(std::weak_ptr<T1> &dst, const std::shared_ptr<T2> &src) {
  return dst = src;
}

template <typename T1>
std::weak_ptr<T1> &f45(std::weak_ptr<T1> &dst, const std::weak_ptr<T1> &src) {
  return dst = src;
}

template <typename T1>
std::weak_ptr<T1> &f46(std::weak_ptr<T1> &dst, std::weak_ptr<T1> &&src) {
  return dst = std::move(src);
}

template <typename T1> std::shared_ptr<T1> f47(const std::weak_ptr<T1> &o) {
  return o.lock();
}

template <typename T1> bool f48(const std::weak_ptr<T1> &o) {
  return o.expired();
}

template <typename T1> long f49(const std::weak_ptr<T1> &o) {
  return o.use_count();
}

template <typename T1> void f50(std::weak_ptr<T1> &o) { return o.reset(); }
