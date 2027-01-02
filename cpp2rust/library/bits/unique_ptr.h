// -*- C++ -*-
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// [unique.ptr].
#ifndef _UNIQUE_PTR_H
#define _UNIQUE_PTR_H 1

#include <bits/c++config.h>
#include <bits/functional_hash.h>
#include <bits/move.h>
#include <bits/stl_function.h>
#include <iosfwd>
#include <type_traits>
#if __cplusplus >= 202002L
#include <compare>
#include <ostream>
#endif

// Not a system header, even if one includes it.
# 22 "bits/unique_ptr.h"
namespace std {
template <class T> struct default_delete {
  constexpr default_delete() noexcept = default;
  template <class U, class = __enable_if_t<is_convertible<U *, T *>::value>>
  default_delete(const default_delete<U> &) noexcept {}
  void operator()(T *p) const {
    static_assert(!is_void<T>::value, "cannot delete a pointer to void");
    static_assert(sizeof(T) > 0, "cannot delete an incomplete type");
    delete p;
  }
};
template <class T> struct default_delete<T[]> {
  constexpr default_delete() noexcept = default;
  template <class U,
            class = __enable_if_t<is_convertible<U (*)[], T (*)[]>::value>>
  default_delete(const default_delete<U[]> &) noexcept {}
  template <class U>
  __enable_if_t<is_convertible<U (*)[], T (*)[]>::value>
  operator()(U *p) const {
    static_assert(sizeof(T) > 0, "cannot delete an incomplete type");
    delete[] p;
  }
};

template <class T, class D, class = void> struct __deleter_pointer {
  typedef T *type;
};
template <class T, class D>
struct __deleter_pointer<
    T, D, __void_t<typename remove_reference<D>::type::pointer>> {
  typedef typename remove_reference<D>::type::pointer type;
};
template <class D>
using __if_default_deleter = __enable_if_t<
    __and_<__not_<is_pointer<D>>, is_default_constructible<D>>::value>;

// The pointer and the deleter of a unique_ptr. A deleter without state isn't
// stored, as every field takes storage in Rust.
template <class P, class D,
          bool = __and_<is_empty<D>, is_trivially_default_constructible<D>,
                        is_trivially_copyable<D>>::value>
struct __unique_ptr_data {
  P pointer_;
  D deleter_;

  constexpr __unique_ptr_data() : pointer_(), deleter_() {}
  explicit __unique_ptr_data(P p) : pointer_(p), deleter_() {}
  template <class E>
  __unique_ptr_data(P p, E &&deleter)
      : pointer_(p), deleter_(std::forward<E>(deleter)) {}
  template <class Q, class E, bool Empty>
  __unique_ptr_data(P p, __unique_ptr_data<Q, E, Empty> &other, true_type)
      : pointer_(p), deleter_(std::forward<E>(other.__get())) {}

  D &__get() { return deleter_; }
  const D &__get() const { return deleter_; }
  void __destroy(P p) { deleter_(p); }
  void __reset(P p) {
    P old = pointer_;
    pointer_ = p;
    if (old != nullptr) {
      __destroy(old);
    }
  }
  template <class Q, class E, bool Empty>
  void __assign(P p, __unique_ptr_data<Q, E, Empty> &other) {
    __reset(p);
    deleter_ = std::forward<E>(other.__get());
  }
  void __swap(__unique_ptr_data &other) {
    using std::swap;
    swap(pointer_, other.pointer_);
    swap(deleter_, other.deleter_);
  }
};
template <class P, class D> struct __unique_ptr_data<P, D, true> {
  P pointer_;

  constexpr __unique_ptr_data() : pointer_() {}
  explicit __unique_ptr_data(P p) : pointer_(p) {}
  template <class E> __unique_ptr_data(P p, E &&) : pointer_(p) {}
  template <class Q, class E, bool Empty>
  __unique_ptr_data(P p, __unique_ptr_data<Q, E, Empty> &, true_type)
      : pointer_(p) {}

  D &__get() const {
    static D deleter;
    return deleter;
  }
  void __destroy(P p) {
    D deleter;
    deleter(p);
  }
  void __reset(P p) {
    P old = pointer_;
    pointer_ = p;
    if (old != nullptr) {
      __destroy(old);
    }
  }
  // The object that is deleted may own the other pointer.
  template <class Q, class E, bool Empty>
  void __assign(P p, __unique_ptr_data<Q, E, Empty> &) {
    __reset(p);
  }
  void __swap(__unique_ptr_data &other) {
    P p = pointer_;
    pointer_ = other.pointer_;
    other.pointer_ = p;
  }
};

#if _GLIBCXX_USE_DEPRECATED
#pragma GCC diagnostic push
#pragma GCC diagnostic ignored "-Wdeprecated-declarations"
template <class T> class auto_ptr;
#endif

template <class T, class D = default_delete<T>> class unique_ptr {
public:
  typedef unique_ptr __cpp2rust_moves_into_variant; // See <variant>.
  typedef typename __deleter_pointer<T, D>::type pointer;
  typedef T element_type;
  typedef D deleter_type;

  template <class E = D, class = __if_default_deleter<E>>
  constexpr unique_ptr() noexcept : data_() {}
  template <class E = D, class = __if_default_deleter<E>>
  constexpr unique_ptr(nullptr_t) noexcept : data_() {}
  template <class E = D, class = __if_default_deleter<E>>
  explicit unique_ptr(pointer p) noexcept : data_(p) {}
  template <class E = D, class = __enable_if_t<is_copy_constructible<E>::value>>
  unique_ptr(pointer p, const D &deleter) noexcept : data_(p, deleter) {}
  template <class E = D,
            class = __enable_if_t<__and_<__not_<is_lvalue_reference<E>>,
                                         is_move_constructible<E>>::value>>
  unique_ptr(
      pointer p,
      __enable_if_t<!is_lvalue_reference<E>::value, E &&> deleter) noexcept
      : data_(p, std::move(deleter)) {}
  unique_ptr(unique_ptr &&other) noexcept
      : data_(other.release(), other.data_, true_type()) {}
  template <class U, class E,
            class = __enable_if_t<__and_<
                is_convertible<typename unique_ptr<U, E>::pointer, pointer>,
                __not_<is_array<U>>,
                __conditional_t<is_reference<D>::value, is_same<E, D>,
                                is_convertible<E, D>>>::value>>
  unique_ptr(unique_ptr<U, E> &&other) noexcept
      : data_(other.release(), other.data_, true_type()) {}
#if _GLIBCXX_USE_DEPRECATED
  template <class U,
            class = __enable_if_t<__and_<is_convertible<U *, T *>,
                                         is_same<D, default_delete<T>>>::value>>
  unique_ptr(auto_ptr<U> &&other) noexcept : data_(other.release()) {}
#endif
  unique_ptr(const unique_ptr &) = delete;
  ~unique_ptr() {
    if (data_.pointer_ != nullptr) {
      data_.__destroy(data_.pointer_);
    }
    data_.pointer_ = pointer();
  }

  unique_ptr &operator=(unique_ptr &&other) noexcept {
    data_.__assign(other.release(), other.data_);
    return *this;
  }
  template <class U, class E>
  __enable_if_t<
      __and_<is_convertible<typename unique_ptr<U, E>::pointer, pointer>,
             __not_<is_array<U>>, is_assignable<D &, E &&>>::value,
      unique_ptr &>
  operator=(unique_ptr<U, E> &&other) noexcept {
    data_.__assign(other.release(), other.data_);
    return *this;
  }
  unique_ptr &operator=(nullptr_t) noexcept {
    reset();
    return *this;
  }
  unique_ptr &operator=(const unique_ptr &) = delete;

  typename add_lvalue_reference<T>::type operator*() const {
    return *data_.pointer_;
  }
  pointer operator->() const noexcept { return data_.pointer_; }
  pointer get() const noexcept { return data_.pointer_; }
  D &get_deleter() noexcept { return data_.__get(); }
  const D &get_deleter() const noexcept { return data_.__get(); }
  explicit operator bool() const noexcept { return data_.pointer_ != nullptr; }

  pointer release() noexcept {
    pointer p = data_.pointer_;
    data_.pointer_ = pointer();
    return p;
  }
  void reset(pointer p = pointer()) noexcept { data_.__reset(p); }
  void swap(unique_ptr &other) noexcept { data_.__swap(other.data_); }

private:
  template <class, class> friend class unique_ptr;

  __unique_ptr_data<pointer, D> data_;
};

#if _GLIBCXX_USE_DEPRECATED
#pragma GCC diagnostic pop
#endif

template <class T, class D> class unique_ptr<T[], D> {
  // Whether a U can be converted to the pointer.
  template <class U>
  using __if_pointer = __enable_if_t<__or_<
      is_same<U, typename __deleter_pointer<T, D>::type>, is_same<U, nullptr_t>,
      __and_<is_pointer<U>,
             is_same<typename __deleter_pointer<T, D>::type, T *>,
             is_convertible<typename remove_pointer<U>::type (*)[], T (*)[]>>>::
                                         value>;

public:
  typedef unique_ptr __cpp2rust_moves_into_variant; // See <variant>.
  typedef typename __deleter_pointer<T, D>::type pointer;
  typedef T element_type;
  typedef D deleter_type;

  template <class E = D, class = __if_default_deleter<E>>
  constexpr unique_ptr() noexcept : data_() {}
  template <class E = D, class = __if_default_deleter<E>>
  constexpr unique_ptr(nullptr_t) noexcept : data_() {}
  template <class U, class E = D, class = __if_default_deleter<E>,
            class = __if_pointer<U>>
  explicit unique_ptr(U p) noexcept : data_(p) {}
  template <class U, class E = D,
            class = __enable_if_t<is_copy_constructible<E>::value>,
            class = __if_pointer<U>>
  unique_ptr(U p, const D &deleter) noexcept : data_(p, deleter) {}
  template <class U, class E = D,
            class = __enable_if_t<__and_<__not_<is_lvalue_reference<E>>,
                                         is_move_constructible<E>>::value>,
            class = __if_pointer<U>>
  unique_ptr(
      U p, __enable_if_t<!is_lvalue_reference<E>::value, E &&> deleter) noexcept
      : data_(p, std::move(deleter)) {}
  unique_ptr(unique_ptr &&other) noexcept
      : data_(other.release(), other.data_, true_type()) {}
  template <class U, class E,
            class = __enable_if_t<__and_<
                is_array<U>, is_same<pointer, element_type *>,
                is_same<typename unique_ptr<U, E>::pointer,
                        typename unique_ptr<U, E>::element_type *>,
                is_convertible<typename unique_ptr<U, E>::element_type (*)[],
                               element_type (*)[]>,
                __conditional_t<is_reference<D>::value, is_same<E, D>,
                                is_convertible<E, D>>>::value>>
  unique_ptr(unique_ptr<U, E> &&other) noexcept
      : data_(other.release(), other.data_, true_type()) {}
  unique_ptr(const unique_ptr &) = delete;
  ~unique_ptr() {
    if (data_.pointer_ != nullptr) {
      data_.__destroy(data_.pointer_);
    }
    data_.pointer_ = pointer();
  }

  unique_ptr &operator=(unique_ptr &&other) noexcept {
    data_.__assign(other.release(), other.data_);
    return *this;
  }
  template <class U, class E>
  __enable_if_t<
      __and_<is_array<U>, is_same<pointer, element_type *>,
             is_same<typename unique_ptr<U, E>::pointer,
                     typename unique_ptr<U, E>::element_type *>,
             is_convertible<typename unique_ptr<U, E>::element_type (*)[],
                            element_type (*)[]>,
             is_assignable<D &, E &&>>::value,
      unique_ptr &>
  operator=(unique_ptr<U, E> &&other) noexcept {
    data_.__assign(other.release(), other.data_);
    return *this;
  }
  unique_ptr &operator=(nullptr_t) noexcept {
    reset();
    return *this;
  }
  unique_ptr &operator=(const unique_ptr &) = delete;

  T &operator[](size_t i) const { return data_.pointer_[i]; }
  pointer get() const noexcept { return data_.pointer_; }
  D &get_deleter() noexcept { return data_.__get(); }
  const D &get_deleter() const noexcept { return data_.__get(); }
  explicit operator bool() const noexcept { return data_.pointer_ != nullptr; }

  pointer release() noexcept {
    pointer p = data_.pointer_;
    data_.pointer_ = pointer();
    return p;
  }
  template <class U, class = __if_pointer<U>> void reset(U p) noexcept {
    data_.__reset(p);
  }
  void reset(nullptr_t = nullptr) noexcept { reset(pointer()); }
  void swap(unique_ptr &other) noexcept { data_.__swap(other.data_); }

private:
  template <class, class> friend class unique_ptr;

  __unique_ptr_data<pointer, D> data_;
};

template <class T, class D>
void swap(unique_ptr<T, D> &a, unique_ptr<T, D> &b) noexcept {
  a.swap(b);
}

template <class T, class D, class U, class E>
bool operator==(const unique_ptr<T, D> &a, const unique_ptr<U, E> &b) {
  return a.get() == b.get();
}
template <class T, class D>
bool operator==(const unique_ptr<T, D> &p, nullptr_t) noexcept {
  return !p;
}
#if __cplusplus < 202002L
template <class T, class D>
bool operator==(nullptr_t, const unique_ptr<T, D> &p) noexcept {
  return !p;
}
template <class T, class D, class U, class E>
bool operator!=(const unique_ptr<T, D> &a, const unique_ptr<U, E> &b) {
  return a.get() != b.get();
}
template <class T, class D>
bool operator!=(const unique_ptr<T, D> &p, nullptr_t) noexcept {
  return static_cast<bool>(p);
}
template <class T, class D>
bool operator!=(nullptr_t, const unique_ptr<T, D> &p) noexcept {
  return static_cast<bool>(p);
}
#endif
template <class T, class D, class U, class E>
bool operator<(const unique_ptr<T, D> &a, const unique_ptr<U, E> &b) {
  typedef
      typename common_type<typename unique_ptr<T, D>::pointer,
                           typename unique_ptr<U, E>::pointer>::type pointer;
  return less<pointer>()(a.get(), b.get());
}
template <class T, class D, class U, class E>
bool operator>(const unique_ptr<T, D> &a, const unique_ptr<U, E> &b) {
  return b < a;
}
template <class T, class D, class U, class E>
bool operator<=(const unique_ptr<T, D> &a, const unique_ptr<U, E> &b) {
  return !(b < a);
}
template <class T, class D, class U, class E>
bool operator>=(const unique_ptr<T, D> &a, const unique_ptr<U, E> &b) {
  return !(a < b);
}
template <class T, class D>
bool operator<(const unique_ptr<T, D> &p, nullptr_t) {
  return less<typename unique_ptr<T, D>::pointer>()(p.get(), nullptr);
}
template <class T, class D>
bool operator<(nullptr_t, const unique_ptr<T, D> &p) {
  return less<typename unique_ptr<T, D>::pointer>()(nullptr, p.get());
}
template <class T, class D>
bool operator>(const unique_ptr<T, D> &p, nullptr_t) {
  return less<typename unique_ptr<T, D>::pointer>()(nullptr, p.get());
}
template <class T, class D>
bool operator>(nullptr_t, const unique_ptr<T, D> &p) {
  return less<typename unique_ptr<T, D>::pointer>()(p.get(), nullptr);
}
template <class T, class D>
bool operator<=(const unique_ptr<T, D> &p, nullptr_t) {
  return !less<typename unique_ptr<T, D>::pointer>()(nullptr, p.get());
}
template <class T, class D>
bool operator<=(nullptr_t, const unique_ptr<T, D> &p) {
  return !less<typename unique_ptr<T, D>::pointer>()(p.get(), nullptr);
}
template <class T, class D>
bool operator>=(const unique_ptr<T, D> &p, nullptr_t) {
  return !less<typename unique_ptr<T, D>::pointer>()(p.get(), nullptr);
}
template <class T, class D>
bool operator>=(nullptr_t, const unique_ptr<T, D> &p) {
  return !less<typename unique_ptr<T, D>::pointer>()(nullptr, p.get());
}
#if __cplusplus >= 202002L
template <class T, class D>
  requires three_way_comparable<typename unique_ptr<T, D>::pointer>
compare_three_way_result_t<typename unique_ptr<T, D>::pointer>
operator<=>(const unique_ptr<T, D> &p, nullptr_t) {
  return p.get() <=> static_cast<typename unique_ptr<T, D>::pointer>(nullptr);
}
template <class T, class D, class U, class E>
  requires three_way_comparable_with<typename unique_ptr<T, D>::pointer,
                                     typename unique_ptr<U, E>::pointer>
compare_three_way_result_t<typename unique_ptr<T, D>::pointer,
                           typename unique_ptr<U, E>::pointer>
operator<=>(const unique_ptr<T, D> &a, const unique_ptr<U, E> &b) {
  return a.get() <=> b.get();
}
#endif

template <class T, class D, class P = typename unique_ptr<T, D>::pointer,
          bool = __poison_hash<P>::__enable_hash_call>
struct __unique_ptr_hash {
private:
  __unique_ptr_hash(__unique_ptr_hash &&);
  ~__unique_ptr_hash();
};
template <class T, class D, class P> struct __unique_ptr_hash<T, D, P, true> {
  size_t operator()(const unique_ptr<T, D> &p) const
      noexcept(noexcept(hash<P>()(p.get()))) {
    return hash<P>()(p.get());
  }
};
template <class T, class D>
struct hash<unique_ptr<T, D>> : __unique_ptr_hash<T, D> {};

#if __cplusplus >= 201402L
template <class T, class... Args>
__enable_if_t<!is_array<T>::value, unique_ptr<T>> make_unique(Args &&...args) {
  return unique_ptr<T>(new T(std::forward<Args>(args)...));
}
template <class T>
__enable_if_t<is_array<T>::value && extent<T>::value == 0, unique_ptr<T>>
make_unique(size_t size) {
  return unique_ptr<T>(new remove_extent_t<T>[size]());
}
template <class T, class... Args>
__enable_if_t<extent<T>::value != 0> make_unique(Args &&...) = delete;
#endif
#if __cplusplus >= 202002L
template <class T>
__enable_if_t<!is_array<T>::value, unique_ptr<T>> make_unique_for_overwrite() {
  return unique_ptr<T>(new T);
}
template <class T>
__enable_if_t<is_array<T>::value && extent<T>::value == 0, unique_ptr<T>>
make_unique_for_overwrite(size_t size) {
  return unique_ptr<T>(new remove_extent_t<T>[size]);
}
template <class T, class... Args>
__enable_if_t<extent<T>::value != 0>
make_unique_for_overwrite(Args &&...) = delete;

template <class C, class R, class T, class D>
  requires requires(basic_ostream<C, R> &os, const unique_ptr<T, D> &p) {
    os << p.get();
  }
basic_ostream<C, R> &operator<<(basic_ostream<C, R> &os,
                                const unique_ptr<T, D> &p) {
  os << p.get();
  return os;
}
#endif
} // namespace std
#endif
