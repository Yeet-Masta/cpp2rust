// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstddef>
#include <cstdio>
#include <new>
#include <type_traits>
struct Env {
  Env() : value(7), self(&value) {}
  virtual ~Env() {}
  virtual int get() { return *self; }
  void set(int v) { value = v; }
  int value;
  int *self;
};
struct Derived : Env {
  int get() override { return Env::get() * 10; }
};
template <typename T> class Single {
public:
  Single() { new (&storage_) T(); }
  Env *env() { return reinterpret_cast<Env *>(&storage_); }

private:
  typename std::aligned_storage<sizeof(T), alignof(T)>::type storage_;
};
template <typename T> class Bytes {
public:
  Bytes() { new (storage_) T(); }
  T *env() { return reinterpret_cast<T *>(storage_); }

private:
  alignas(T) unsigned char storage_[sizeof(T)];
};
static Env *first() {
  static Single<Derived> s;
  return s.env();
}
static Env *second() {
  static Bytes<Derived> s;
  return s.env();
}
struct Compare {
  virtual ~Compare() {}
  virtual int compare(int a, int b) const = 0;
  virtual int base() const { return 1; }
};
struct Less : Compare {
  int compare(int a, int b) const override { return a < b; }
};
template <typename T> class Forever {
public:
  template <typename... Args> explicit Forever(Args &&...args) {
    new (&storage_) T(static_cast<Args &&>(args)...);
  }
  T *get() { return reinterpret_cast<T *>(&storage_); }

private:
  typename std::aligned_storage<sizeof(T), alignof(T)>::type storage_;
};
static const Compare *less() {
  static Forever<Less> s;
  return s.get();
}
static Bytes<Derived> global;
int main() {
  std::printf("%d %d\n", less()->compare(1, 2), less()->base());
  first()->set(3);
  second()->set(4);
  global.env()->set(5);
  std::printf("%d %d %d\n", first()->get(), second()->get(),
              global.env()->get());
  Bytes<Derived> local;
  local.env()->set(6);
  std::printf("%d\n", local.env()->get());
}
