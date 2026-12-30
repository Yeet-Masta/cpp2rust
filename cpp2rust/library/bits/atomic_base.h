// -*- C++ -*-
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// [atomics].
#ifndef _GLIBCXX_ATOMIC_BASE_H
#define _GLIBCXX_ATOMIC_BASE_H 1

#include <bits/atomic_lockfree_defines.h>
#include <bits/c++config.h>
#include <bits/move.h>
#include <bits/version.h>
#include <sched.h>
#include <stdint.h>
#include <type_traits>

// Not a system header, even if one includes it.
# 19 "bits/atomic_base.h"
namespace std {
#if __cplusplus > 201703L
enum class memory_order : int {
  relaxed,
  consume,
  acquire,
  release,
  acq_rel,
  seq_cst
};
inline constexpr memory_order memory_order_relaxed = memory_order::relaxed;
inline constexpr memory_order memory_order_consume = memory_order::consume;
inline constexpr memory_order memory_order_acquire = memory_order::acquire;
inline constexpr memory_order memory_order_release = memory_order::release;
inline constexpr memory_order memory_order_acq_rel = memory_order::acq_rel;
inline constexpr memory_order memory_order_seq_cst = memory_order::seq_cst;
#else
typedef enum memory_order {
  memory_order_relaxed,
  memory_order_consume,
  memory_order_acquire,
  memory_order_release,
  memory_order_acq_rel,
  memory_order_seq_cst
} memory_order;
#endif

inline void atomic_thread_fence(memory_order) noexcept {
  __atomic_thread_fence(__ATOMIC_SEQ_CST);
}
inline void atomic_signal_fence(memory_order) noexcept {
  __atomic_signal_fence(__ATOMIC_SEQ_CST);
}
template <class T> T kill_dependency(T value) noexcept { return value; }

// All the operations are sequentially consistent.
//
// Storage has the object, or a pointer to it.
template <class T, class Storage>
class __cpp2rust_atomic_value : protected Storage {
public:
  typedef T value_type;

  constexpr __cpp2rust_atomic_value() = default;
  template <class U>
  constexpr explicit __cpp2rust_atomic_value(U &value) : Storage(value) {}

#if __cplusplus >= 201703L
  static constexpr bool is_always_lock_free =
      __atomic_always_lock_free(sizeof(T), 0);
#endif
  bool is_lock_free() const noexcept {
    return __atomic_always_lock_free(sizeof(T), 0);
  }

  // The objects that a value is copied to may have no default constructor.
  T load(memory_order = memory_order_seq_cst) const noexcept {
    T value(*this->__object());
    __atomic_load(this->__object(), &value, __ATOMIC_SEQ_CST);
    return value;
  }
  operator T() const noexcept { return load(); }

  void store(T value, memory_order = memory_order_seq_cst) noexcept {
    __atomic_store(this->__object(), &value, __ATOMIC_SEQ_CST);
  }

  T exchange(T value, memory_order = memory_order_seq_cst) noexcept {
    T old(value);
    __atomic_exchange(this->__object(), &value, &old, __ATOMIC_SEQ_CST);
    return old;
  }

  bool compare_exchange_strong(T &expected, T desired,
                               memory_order = memory_order_seq_cst) noexcept {
    return __atomic_compare_exchange(this->__object(), &expected, &desired,
                                     false, __ATOMIC_SEQ_CST, __ATOMIC_SEQ_CST);
  }
  bool compare_exchange_strong(T &expected, T desired, memory_order,
                               memory_order) noexcept {
    return compare_exchange_strong(expected, desired);
  }
  bool compare_exchange_weak(T &expected, T desired,
                             memory_order = memory_order_seq_cst) noexcept {
    return compare_exchange_strong(expected, desired);
  }
  bool compare_exchange_weak(T &expected, T desired, memory_order,
                             memory_order) noexcept {
    return compare_exchange_strong(expected, desired);
  }
};

template <class T, class Storage>
class __cpp2rust_atomic_scalar : protected Storage {
public:
  typedef T value_type;

  constexpr __cpp2rust_atomic_scalar() = default;
  template <class U>
  constexpr explicit __cpp2rust_atomic_scalar(U &value) : Storage(value) {}

#if __cplusplus >= 201703L
  static constexpr bool is_always_lock_free =
      __atomic_always_lock_free(sizeof(T), 0);
#endif
  bool is_lock_free() const noexcept {
    return __atomic_always_lock_free(sizeof(T), 0);
  }

  T load(memory_order = memory_order_seq_cst) const noexcept {
    return __atomic_load_n(this->__object(), __ATOMIC_SEQ_CST);
  }
  operator T() const noexcept { return load(); }

  void store(T value, memory_order = memory_order_seq_cst) noexcept {
    __atomic_store_n(this->__object(), value, __ATOMIC_SEQ_CST);
  }

  T exchange(T value, memory_order = memory_order_seq_cst) noexcept {
    return __atomic_exchange_n(this->__object(), value, __ATOMIC_SEQ_CST);
  }

  bool compare_exchange_strong(T &expected, T desired,
                               memory_order = memory_order_seq_cst) noexcept {
    return __atomic_compare_exchange_n(this->__object(), &expected, desired,
                                       false, __ATOMIC_SEQ_CST,
                                       __ATOMIC_SEQ_CST);
  }
  bool compare_exchange_strong(T &expected, T desired, memory_order,
                               memory_order) noexcept {
    return compare_exchange_strong(expected, desired);
  }
  bool compare_exchange_weak(T &expected, T desired,
                             memory_order = memory_order_seq_cst) noexcept {
    return compare_exchange_strong(expected, desired);
  }
  bool compare_exchange_weak(T &expected, T desired, memory_order,
                             memory_order) noexcept {
    return compare_exchange_strong(expected, desired);
  }
};

template <class T, class Storage>
class __cpp2rust_atomic_integer : public __cpp2rust_atomic_scalar<T, Storage> {
public:
  typedef T difference_type;

  constexpr __cpp2rust_atomic_integer() = default;
  template <class U>
  constexpr explicit __cpp2rust_atomic_integer(U &value)
      : __cpp2rust_atomic_scalar<T, Storage>(value) {}

  T fetch_add(T n, memory_order = memory_order_seq_cst) noexcept {
    return __atomic_fetch_add(this->__object(), n, __ATOMIC_SEQ_CST);
  }
  T fetch_sub(T n, memory_order = memory_order_seq_cst) noexcept {
    return __atomic_fetch_sub(this->__object(), n, __ATOMIC_SEQ_CST);
  }
  T fetch_and(T n, memory_order = memory_order_seq_cst) noexcept {
    return __atomic_fetch_and(this->__object(), n, __ATOMIC_SEQ_CST);
  }
  T fetch_or(T n, memory_order = memory_order_seq_cst) noexcept {
    return __atomic_fetch_or(this->__object(), n, __ATOMIC_SEQ_CST);
  }
  T fetch_xor(T n, memory_order = memory_order_seq_cst) noexcept {
    return __atomic_fetch_xor(this->__object(), n, __ATOMIC_SEQ_CST);
  }

  T operator++(int) noexcept { return fetch_add(1); }
  T operator--(int) noexcept { return fetch_sub(1); }
  T operator++() noexcept {
    return __atomic_add_fetch(this->__object(), 1, __ATOMIC_SEQ_CST);
  }
  T operator--() noexcept {
    return __atomic_sub_fetch(this->__object(), 1, __ATOMIC_SEQ_CST);
  }
  T operator+=(T n) noexcept {
    return __atomic_add_fetch(this->__object(), n, __ATOMIC_SEQ_CST);
  }
  T operator-=(T n) noexcept {
    return __atomic_sub_fetch(this->__object(), n, __ATOMIC_SEQ_CST);
  }
  T operator&=(T n) noexcept {
    return __atomic_and_fetch(this->__object(), n, __ATOMIC_SEQ_CST);
  }
  T operator|=(T n) noexcept {
    return __atomic_or_fetch(this->__object(), n, __ATOMIC_SEQ_CST);
  }
  T operator^=(T n) noexcept {
    return __atomic_xor_fetch(this->__object(), n, __ATOMIC_SEQ_CST);
  }
};

template <class T, class Storage>
class __cpp2rust_atomic_pointer : public __cpp2rust_atomic_scalar<T, Storage> {
public:
  typedef ptrdiff_t difference_type;

  constexpr __cpp2rust_atomic_pointer() = default;
  template <class U>
  constexpr explicit __cpp2rust_atomic_pointer(U &value)
      : __cpp2rust_atomic_scalar<T, Storage>(value) {}

  T fetch_add(ptrdiff_t n, memory_order = memory_order_seq_cst) noexcept {
    T value = this->load();
    while (!this->compare_exchange_strong(value, value + n)) {
    }
    return value;
  }
  T fetch_sub(ptrdiff_t n, memory_order = memory_order_seq_cst) noexcept {
    return fetch_add(-n);
  }

  T operator++(int) noexcept { return fetch_add(1); }
  T operator--(int) noexcept { return fetch_sub(1); }
  T operator++() noexcept { return fetch_add(1) + 1; }
  T operator--() noexcept { return fetch_sub(1) - 1; }
  T operator+=(ptrdiff_t n) noexcept { return fetch_add(n) + n; }
  T operator-=(ptrdiff_t n) noexcept { return fetch_sub(n) - n; }
};

template <class T, class Storage>
class __cpp2rust_atomic_float : public __cpp2rust_atomic_value<T, Storage> {
public:
  typedef T difference_type;

  constexpr __cpp2rust_atomic_float() = default;
  template <class U>
  constexpr explicit __cpp2rust_atomic_float(U &value)
      : __cpp2rust_atomic_value<T, Storage>(value) {}

  T fetch_add(T n, memory_order = memory_order_seq_cst) noexcept {
    T value = this->load();
    while (!this->compare_exchange_strong(value, value + n)) {
    }
    return value;
  }
  T fetch_sub(T n, memory_order = memory_order_seq_cst) noexcept {
    return fetch_add(-n);
  }

  T operator+=(T n) noexcept { return fetch_add(n) + n; }
  T operator-=(T n) noexcept { return fetch_sub(n) - n; }
};

template <class T, class Storage> struct __cpp2rust_atomic_type {
  typedef typename remove_cv<T>::type V;
  typedef typename conditional<
      is_floating_point<V>::value, __cpp2rust_atomic_float<T, Storage>,
      typename conditional<
          is_integral<V>::value && !is_same<V, bool>::value,
          __cpp2rust_atomic_integer<T, Storage>,
          typename conditional<
              is_same<V, bool>::value ||
                  (is_pointer<V>::value &&
                   !is_object<typename remove_pointer<V>::type>::value),
              __cpp2rust_atomic_scalar<T, Storage>,
              typename conditional<
                  is_pointer<V>::value, __cpp2rust_atomic_pointer<T, Storage>,
                  __cpp2rust_atomic_value<T, Storage>>::type>::type>::type>::
      type type;
};

template <class T> class __cpp2rust_atomic_object {
protected:
#if __cplusplus > 201703L
  constexpr __cpp2rust_atomic_object() : value_() {}
#else
  __cpp2rust_atomic_object() = default;
#endif
  constexpr explicit __cpp2rust_atomic_object(T &value) : value_(value) {}
  T *__object() const noexcept { return &value_; }

private:
  mutable T value_;
};

template <class T>
struct atomic : __cpp2rust_atomic_type<T, __cpp2rust_atomic_object<T>>::type {
  typedef typename __cpp2rust_atomic_type<T, __cpp2rust_atomic_object<T>>::type
      Base;

  constexpr atomic() = default;
  constexpr atomic(T value) noexcept : Base(value) {}
  atomic(const atomic &) = delete;
  atomic &operator=(const atomic &) = delete;

  T operator=(T value) noexcept {
    this->store(value);
    return value;
  }
#if __cplusplus > 201703L
  void wait(T old, memory_order = memory_order_seq_cst) const noexcept {
    while (true) {
      T value = this->load();
      if (__builtin_memcmp(&value, &old, sizeof(T)) != 0) {
        return;
      }
      sched_yield();
    }
  }
  void notify_one() noexcept {}
  void notify_all() noexcept {}
#endif
};

#if __cplusplus > 201703L
template <class T> class __cpp2rust_atomic_reference {
protected:
  explicit __cpp2rust_atomic_reference(T &object) : object_(&object) {}
  T *__object() const noexcept { return object_; }

private:
  T *object_;
};

template <class T>
struct atomic_ref
    : __cpp2rust_atomic_type<T, __cpp2rust_atomic_reference<T>>::type {
  typedef
      typename __cpp2rust_atomic_type<T, __cpp2rust_atomic_reference<T>>::type
          Base;
  static constexpr size_t required_alignment = alignof(T);

  explicit atomic_ref(T &object) : Base(object) {}
  atomic_ref(const atomic_ref &) = default;
  atomic_ref &operator=(const atomic_ref &) = delete;

  T operator=(T value) noexcept {
    this->store(value);
    return value;
  }
};
#endif

struct atomic_flag {
  constexpr atomic_flag() noexcept : value_(false) {}
  // Of ATOMIC_FLAG_INIT.
  constexpr atomic_flag(int) noexcept : value_(false) {}
  atomic_flag(const atomic_flag &) = delete;
  atomic_flag &operator=(const atomic_flag &) = delete;

  bool test_and_set(memory_order = memory_order_seq_cst) noexcept {
    return __atomic_exchange_n(&value_, true, __ATOMIC_SEQ_CST);
  }
  void clear(memory_order = memory_order_seq_cst) noexcept {
    __atomic_store_n(&value_, false, __ATOMIC_SEQ_CST);
  }
#if __cplusplus > 201703L
  bool test(memory_order = memory_order_seq_cst) const noexcept {
    return __atomic_load_n(&value_, __ATOMIC_SEQ_CST);
  }
  void wait(bool old, memory_order = memory_order_seq_cst) const noexcept {
    while (test() == old) {
      sched_yield();
    }
  }
  void notify_one() noexcept {}
  void notify_all() noexcept {}
#endif

private:
  bool value_;
};
#define ATOMIC_FLAG_INIT {0}
#define ATOMIC_VAR_INIT(value) {value}

typedef atomic<bool> atomic_bool;
typedef atomic<char> atomic_char;
typedef atomic<signed char> atomic_schar;
typedef atomic<unsigned char> atomic_uchar;
typedef atomic<short> atomic_short;
typedef atomic<unsigned short> atomic_ushort;
typedef atomic<int> atomic_int;
typedef atomic<unsigned int> atomic_uint;
typedef atomic<long> atomic_long;
typedef atomic<unsigned long> atomic_ulong;
typedef atomic<long long> atomic_llong;
typedef atomic<unsigned long long> atomic_ullong;
typedef atomic<wchar_t> atomic_wchar_t;
#if __cplusplus > 201703L
typedef atomic<char8_t> atomic_char8_t;
#endif
typedef atomic<char16_t> atomic_char16_t;
typedef atomic<char32_t> atomic_char32_t;
typedef atomic<int8_t> atomic_int8_t;
typedef atomic<uint8_t> atomic_uint8_t;
typedef atomic<int16_t> atomic_int16_t;
typedef atomic<uint16_t> atomic_uint16_t;
typedef atomic<int32_t> atomic_int32_t;
typedef atomic<uint32_t> atomic_uint32_t;
typedef atomic<int64_t> atomic_int64_t;
typedef atomic<uint64_t> atomic_uint64_t;
typedef atomic<int_least8_t> atomic_int_least8_t;
typedef atomic<uint_least8_t> atomic_uint_least8_t;
typedef atomic<int_least16_t> atomic_int_least16_t;
typedef atomic<uint_least16_t> atomic_uint_least16_t;
typedef atomic<int_least32_t> atomic_int_least32_t;
typedef atomic<uint_least32_t> atomic_uint_least32_t;
typedef atomic<int_least64_t> atomic_int_least64_t;
typedef atomic<uint_least64_t> atomic_uint_least64_t;
typedef atomic<int_fast8_t> atomic_int_fast8_t;
typedef atomic<uint_fast8_t> atomic_uint_fast8_t;
typedef atomic<int_fast16_t> atomic_int_fast16_t;
typedef atomic<uint_fast16_t> atomic_uint_fast16_t;
typedef atomic<int_fast32_t> atomic_int_fast32_t;
typedef atomic<uint_fast32_t> atomic_uint_fast32_t;
typedef atomic<int_fast64_t> atomic_int_fast64_t;
typedef atomic<uint_fast64_t> atomic_uint_fast64_t;
typedef atomic<intptr_t> atomic_intptr_t;
typedef atomic<uintptr_t> atomic_uintptr_t;
typedef atomic<size_t> atomic_size_t;
typedef atomic<ptrdiff_t> atomic_ptrdiff_t;
typedef atomic<intmax_t> atomic_intmax_t;
typedef atomic<uintmax_t> atomic_uintmax_t;

// The value of an argument isn't deduced from it.
template <class T> struct __cpp2rust_atomic_argument {
  typedef typename atomic<T>::value_type type;
  typedef ptrdiff_t difference;
};

template <class T> bool atomic_is_lock_free(const atomic<T> *a) noexcept {
  return a->is_lock_free();
}
template <class T>
void atomic_init(atomic<T> *a,
                 typename __cpp2rust_atomic_argument<T>::type value) noexcept {
  a->store(value);
}
template <class T>
void atomic_store(atomic<T> *a,
                  typename __cpp2rust_atomic_argument<T>::type value) noexcept {
  a->store(value);
}
template <class T>
void atomic_store_explicit(atomic<T> *a,
                           typename __cpp2rust_atomic_argument<T>::type value,
                           memory_order) noexcept {
  a->store(value);
}
template <class T> T atomic_load(const atomic<T> *a) noexcept {
  return a->load();
}
template <class T>
T atomic_load_explicit(const atomic<T> *a, memory_order) noexcept {
  return a->load();
}
template <class T>
T atomic_exchange(atomic<T> *a,
                  typename __cpp2rust_atomic_argument<T>::type value) noexcept {
  return a->exchange(value);
}
template <class T>
T atomic_exchange_explicit(atomic<T> *a,
                           typename __cpp2rust_atomic_argument<T>::type value,
                           memory_order) noexcept {
  return a->exchange(value);
}
template <class T>
bool atomic_compare_exchange_weak(
    atomic<T> *a, typename __cpp2rust_atomic_argument<T>::type *expected,
    typename __cpp2rust_atomic_argument<T>::type desired) noexcept {
  return a->compare_exchange_strong(*expected, desired);
}
template <class T>
bool atomic_compare_exchange_strong(
    atomic<T> *a, typename __cpp2rust_atomic_argument<T>::type *expected,
    typename __cpp2rust_atomic_argument<T>::type desired) noexcept {
  return a->compare_exchange_strong(*expected, desired);
}
template <class T>
bool atomic_compare_exchange_weak_explicit(
    atomic<T> *a, typename __cpp2rust_atomic_argument<T>::type *expected,
    typename __cpp2rust_atomic_argument<T>::type desired, memory_order,
    memory_order) noexcept {
  return a->compare_exchange_strong(*expected, desired);
}
template <class T>
bool atomic_compare_exchange_strong_explicit(
    atomic<T> *a, typename __cpp2rust_atomic_argument<T>::type *expected,
    typename __cpp2rust_atomic_argument<T>::type desired, memory_order,
    memory_order) noexcept {
  return a->compare_exchange_strong(*expected, desired);
}

template <class T> struct __cpp2rust_atomic_argument<T *> {
  typedef T *type;
  typedef ptrdiff_t difference;
};

#define __CPP2RUST_ATOMIC_FETCH(name)                                          \
  template <class T>                                                           \
  T atomic_fetch_##name(atomic<T> *a,                                          \
                        typename atomic<T>::difference_type n) noexcept {      \
    return a->fetch_##name(n);                                                 \
  }                                                                            \
  template <class T>                                                           \
  T atomic_fetch_##name##_explicit(atomic<T> *a,                               \
                                   typename atomic<T>::difference_type n,      \
                                   memory_order) noexcept {                    \
    return a->fetch_##name(n);                                                 \
  }
__CPP2RUST_ATOMIC_FETCH(add)
__CPP2RUST_ATOMIC_FETCH(sub)
__CPP2RUST_ATOMIC_FETCH(and)
__CPP2RUST_ATOMIC_FETCH(or)
__CPP2RUST_ATOMIC_FETCH(xor)
#undef __CPP2RUST_ATOMIC_FETCH

inline bool atomic_flag_test_and_set(atomic_flag *flag) noexcept {
  return flag->test_and_set();
}
inline bool atomic_flag_test_and_set_explicit(atomic_flag *flag,
                                              memory_order) noexcept {
  return flag->test_and_set();
}
inline void atomic_flag_clear(atomic_flag *flag) noexcept { flag->clear(); }
inline void atomic_flag_clear_explicit(atomic_flag *flag,
                                       memory_order) noexcept {
  flag->clear();
}
#if __cplusplus > 201703L
inline bool atomic_flag_test(const atomic_flag *flag) noexcept {
  return flag->test();
}
inline bool atomic_flag_test_explicit(const atomic_flag *flag,
                                      memory_order) noexcept {
  return flag->test();
}
inline void atomic_flag_wait(const atomic_flag *flag, bool old) noexcept {
  flag->wait(old);
}
inline void atomic_flag_notify_one(atomic_flag *flag) noexcept {
  flag->notify_one();
}
inline void atomic_flag_notify_all(atomic_flag *flag) noexcept {
  flag->notify_all();
}
template <class T>
void atomic_wait(const atomic<T> *a,
                 typename __cpp2rust_atomic_argument<T>::type old) noexcept {
  a->wait(old);
}
template <class T> void atomic_notify_one(atomic<T> *a) noexcept {
  a->notify_one();
}
template <class T> void atomic_notify_all(atomic<T> *a) noexcept {
  a->notify_all();
}
#endif
} // namespace std
#endif
