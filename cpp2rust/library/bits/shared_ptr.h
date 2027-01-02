// -*- C++ -*-
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// [util.sharedptr].
#ifndef _SHARED_PTR_H
#define _SHARED_PTR_H 1

#include <bits/alloc_traits.h>
#include <bits/allocator.h>
#include <bits/functional_hash.h>
#include <bits/refwrap.h>
#include <bits/stl_function.h>
#include <bits/unique_ptr.h>
#include <exception>
#include <ext/atomicity.h>
#include <ext/concurrence.h>
#include <iosfwd>
#include <typeinfo>

// Not a system header, even if one includes it.
# 23 "bits/shared_ptr.h"
namespace std {
template <class T> class auto_ptr;
template <class T> class shared_ptr;
template <class T> class weak_ptr;
template <class T> class enable_shared_from_this;

class bad_weak_ptr : public exception {
public:
  const char *what() const noexcept override { return "bad_weak_ptr"; }
};

// What the pointers to an object share, which may be in several threads.
class __control_block {
public:
  __control_block() noexcept : uses(1), weak_uses(1) {}
  virtual ~__control_block() {}
  // Destroys the object.
  virtual void dispose() noexcept = 0;
  virtual void *deleter(const type_info &) noexcept { return nullptr; }

  static void acquire(__control_block *block) noexcept {
    if (block != nullptr) {
      __atomic_add_fetch(&block->uses, 1, __ATOMIC_RELAXED);
    }
  }
  // Unless there is no use left.
  static bool acquire_used(__control_block *block) noexcept {
    if (block == nullptr) {
      return false;
    }
    long uses = __atomic_load_n(&block->uses, __ATOMIC_RELAXED);
    while (uses != 0) {
      if (__atomic_compare_exchange_n(&block->uses, &uses, uses + 1, true,
                                      __ATOMIC_ACQ_REL, __ATOMIC_RELAXED)) {
        return true;
      }
    }
    return false;
  }
  static void release(__control_block *block) noexcept {
    if (block != nullptr) {
      if (__atomic_sub_fetch(&block->uses, 1, __ATOMIC_ACQ_REL) == 0) {
        block->dispose();
        release_weak(block);
      }
    }
  }
  static void acquire_weak(__control_block *block) noexcept {
    if (block != nullptr) {
      __atomic_add_fetch(&block->weak_uses, 1, __ATOMIC_RELAXED);
    }
  }
  static void release_weak(__control_block *block) noexcept {
    if (block != nullptr) {
      if (__atomic_sub_fetch(&block->weak_uses, 1, __ATOMIC_ACQ_REL) == 0) {
        delete block;
      }
    }
  }

  long uses;
  // Plus one, while there is a use.
  long weak_uses;
};

template <class U> class __pointer_block : public __control_block {
public:
  explicit __pointer_block(U *p) noexcept : pointer_(p) {}
  void dispose() noexcept override { delete pointer_; }

private:
  U *pointer_;
};
template <class U> class __array_block : public __control_block {
public:
  explicit __array_block(U *p) noexcept : pointer_(p) {}
  void dispose() noexcept override { delete[] pointer_; }

private:
  U *pointer_;
};
template <class P, class D> class __deleter_block : public __control_block {
public:
  __deleter_block(P p, D &deleter) noexcept
      : pointer_(p), deleter_(std::move(deleter)) {}
  void dispose() noexcept override { deleter_(pointer_); }
  void *deleter(const type_info &type) noexcept override {
    return type == typeid(D) ? static_cast<void *>(std::addressof(deleter_))
                             : nullptr;
  }

private:
  P pointer_;
  D deleter_;
};
// Objects of an allocator. An allocator constructs the elements of arrays, not
// the arrays. It doesn't construct objects that are to be overwritten.
struct __value_initialize {};
struct __default_initialize {};
template <class Initialize, class A, class T>
void __destroy_shared(A &allocator, T *p) noexcept;
template <class A, class T, class... Args>
void __construct_shared(A &allocator, T *p, Args &&...args) {
  if constexpr (is_array<T>::value) {
    size_t size = 0;
    try {
      for (; size < extent<T>::value; ++size) {
        std::__construct_shared(allocator, &(*p)[size], args[size]...);
      }
    } catch (...) {
      while (size > 0) {
        --size;
        std::__destroy_shared<__value_initialize>(allocator, &(*p)[size]);
      }
      throw;
    }
  } else {
    allocator_traits<A>::construct(allocator, p, std::forward<Args>(args)...);
  }
}
template <class A, class T>
void __construct_shared(A &allocator, T *p, const __default_initialize &tag) {
  if constexpr (is_array<T>::value) {
    for (size_t i = 0; i < extent<T>::value; ++i) {
      std::__construct_shared(allocator, &(*p)[i], tag);
    }
  } else if constexpr (!is_trivially_default_constructible<T>::value) {
    ::new (static_cast<void *>(p)) T;
  }
}
template <class Initialize, class A, class T>
void __destroy_shared(A &allocator, T *p) noexcept {
  if constexpr (is_array<T>::value) {
    for (size_t i = extent<T>::value; i > 0; --i) {
      std::__destroy_shared<Initialize>(allocator, &(*p)[i - 1]);
    }
  } else if constexpr (is_same<Initialize, __default_initialize>::value) {
    p->~T();
  } else {
    allocator_traits<A>::destroy(allocator, p);
  }
}
// Objects of type T in memory of an allocator, which allocates the elements of
// arrays.
template <class T, class A, class Initialize = __value_initialize>
class __allocated_block : public __control_block {
  typedef allocator_traits<A> traits;
  static constexpr size_t units =
      sizeof(T) / sizeof(typename traits::value_type);

public:
  template <class... Args>
  __allocated_block(const A &allocator, size_t size, const Args &...args)
      : allocator_(allocator),
        pointer_(traits::allocate(allocator_, size * units)), size_(0),
        capacity_(size) {
    try {
      for (; size_ < size; ++size_) {
        std::__construct_shared(allocator_, get() + size_, args...);
      }
    } catch (...) {
      clear();
      throw;
    }
  }
  template <class... Args>
  __allocated_block(true_type, const A &allocator, Args &&...args)
      : allocator_(allocator), pointer_(traits::allocate(allocator_, 1)),
        size_(0), capacity_(1) {
    try {
      traits::construct(allocator_, get(), std::forward<Args>(args)...);
      size_ = 1;
    } catch (...) {
      clear();
      throw;
    }
  }
  void dispose() noexcept override { clear(); }
  T *get() const noexcept {
    if constexpr (is_array<T>::value) {
      return reinterpret_cast<T *>(__address(pointer_));
    } else {
      return __address(pointer_);
    }
  }

private:
  template <class U> static U *__address(U *pointer) noexcept {
    return pointer;
  }
  template <class Pointer>
  static auto __address(const Pointer &pointer) noexcept
      -> decltype(pointer.operator->()) {
    return __address(pointer.operator->());
  }
  void clear() noexcept {
    while (size_ > 0) {
      --size_;
      std::__destroy_shared<Initialize>(allocator_, get() + size_);
    }
    traits::deallocate(allocator_, pointer_, capacity_ * units);
  }

  A allocator_;
  typename traits::pointer pointer_;
  size_t size_;
  size_t capacity_;
};

// Whether a shared_ptr<U> can be converted to a shared_ptr<T>.
template <class U, class T>
struct __shared_compatible : is_convertible<U *, T *>::type {};
template <class U, size_t N>
struct __shared_compatible<U[N], U[]> : true_type {};
template <class U, size_t N>
struct __shared_compatible<U[N], const U[]> : true_type {};
// Whether a shared_ptr<T> can own a U*.
template <class U, class T, class = void>
struct __shared_constructible : is_convertible<U *, T *>::type {};
template <class U, class T>
struct __shared_constructible<U, T[], __void_t<U[1]>>
    : is_convertible<U (*)[], T (*)[]>::type {};
template <class U, class T, size_t N>
struct __shared_constructible<U, T[N], __void_t<U[N]>>
    : is_convertible<U (*)[N], T (*)[N]>::type {};

// Whether a D can delete a P.
template <class D, class P, class = void> struct __is_deleter : false_type {};
template <class D, class P>
struct __is_deleter<D, P, __void_t<decltype(declval<D &>()(declval<P &>()))>>
    : is_move_constructible<D> {};

template <class T> class shared_ptr {
  template <class D, class P>
  using __if_deleter = __enable_if_t<__is_deleter<D, P>::value>;
  template <class U>
  using __if_compatible = __enable_if_t<__shared_compatible<U, T>::value>;
  template <class U>
  using __if_constructible = __enable_if_t<__shared_constructible<U, T>::value>;

public:
  typedef shared_ptr __cpp2rust_moves_into_variant; // See <variant>.
  typedef typename remove_extent<T>::type element_type;
  typedef weak_ptr<T> weak_type;

  constexpr shared_ptr() noexcept : pointer_(nullptr), block_(nullptr) {}
  constexpr shared_ptr(nullptr_t) noexcept
      : pointer_(nullptr), block_(nullptr) {}
  template <class U, class = __if_constructible<U>>
  explicit shared_ptr(U *p)
      : pointer_(p), block_(__new_block(p, is_array<T>())) {
    __share_this(p);
  }
  template <class U, class D, class = __if_constructible<U>,
            class = __if_deleter<D, U *>>
  shared_ptr(U *p, D deleter)
      : pointer_(p), block_(new __deleter_block<U *, D>(p, deleter)) {
    __share_this(p);
  }
  template <class D, class = __if_deleter<D, nullptr_t>>
  shared_ptr(nullptr_t, D deleter)
      : pointer_(nullptr),
        block_(new __deleter_block<nullptr_t, D>(nullptr, deleter)) {}
  template <class U, class D, class A, class = __if_constructible<U>,
            class = __if_deleter<D, U *>>
  shared_ptr(U *p, D deleter, A)
      : pointer_(p), block_(new __deleter_block<U *, D>(p, deleter)) {
    __share_this(p);
  }
  template <class D, class A, class = __if_deleter<D, nullptr_t>>
  shared_ptr(nullptr_t, D deleter, A)
      : pointer_(nullptr),
        block_(new __deleter_block<nullptr_t, D>(nullptr, deleter)) {}
  template <class U>
  shared_ptr(const shared_ptr<U> &other, element_type *p) noexcept
      : pointer_(p), block_(other.block_) {
    __control_block::acquire(block_);
  }
#if __cplusplus >= 202002L
  template <class U>
  shared_ptr(shared_ptr<U> &&other, element_type *p) noexcept
      : pointer_(p), block_(other.block_) {
    other.pointer_ = nullptr;
    other.block_ = nullptr;
  }
#endif
  shared_ptr(const shared_ptr &other) noexcept
      : pointer_(other.pointer_), block_(other.block_) {
    __control_block::acquire(block_);
  }
  template <class U, class = __if_compatible<U>>
  shared_ptr(const shared_ptr<U> &other) noexcept
      : pointer_(other.pointer_), block_(other.block_) {
    __control_block::acquire(block_);
  }
  shared_ptr(shared_ptr &&other) noexcept
      : pointer_(other.pointer_), block_(other.block_) {
    other.pointer_ = nullptr;
    other.block_ = nullptr;
  }
  template <class U, class = __if_compatible<U>>
  shared_ptr(shared_ptr<U> &&other) noexcept
      : pointer_(other.pointer_), block_(other.block_) {
    other.pointer_ = nullptr;
    other.block_ = nullptr;
  }
  template <class U, class = __if_compatible<U>>
  explicit shared_ptr(const weak_ptr<U> &other)
      : pointer_(other.pointer_), block_(other.block_) {
    if (!__control_block::acquire_used(block_)) {
      throw bad_weak_ptr();
    }
  }
  template <class U, class = __if_constructible<U>>
  shared_ptr(auto_ptr<U> &&other)
      : pointer_(other.get()), block_(new __pointer_block<U>(other.get())) {
    __share_this(other.release());
  }
  template <class U, class D,
            class = __enable_if_t<
                __and_<__shared_compatible<U, T>,
                       __or_<is_reference<D>, is_move_constructible<D>>,
                       is_convertible<typename unique_ptr<U, D>::pointer,
                                      element_type *>>::value>>
  shared_ptr(unique_ptr<U, D> &&other) : pointer_(nullptr), block_(nullptr) {
    if (other.get() != nullptr) {
      typedef typename unique_ptr<U, D>::pointer pointer;
      typedef __conditional_t<
          is_reference<D>::value,
          reference_wrapper<typename remove_reference<D>::type>, D>
          deleter;
      deleter copy(std::forward<D>(other.get_deleter()));
      block_ = new __deleter_block<pointer, deleter>(other.get(), copy);
      pointer_ = other.get();
      __share_this(other.release());
    }
  }
  ~shared_ptr() { __control_block::release(block_); }

  shared_ptr &operator=(const shared_ptr &other) noexcept {
    shared_ptr(other).swap(*this);
    return *this;
  }
  template <class U, class = __if_compatible<U>>
  shared_ptr &operator=(const shared_ptr<U> &other) noexcept {
    shared_ptr(other).swap(*this);
    return *this;
  }
  shared_ptr &operator=(shared_ptr &&other) noexcept {
    shared_ptr(std::move(other)).swap(*this);
    return *this;
  }
  template <class U, class = __if_compatible<U>>
  shared_ptr &operator=(shared_ptr<U> &&other) noexcept {
    shared_ptr(std::move(other)).swap(*this);
    return *this;
  }
  template <class U, class = __if_constructible<U>>
  shared_ptr &operator=(auto_ptr<U> &&other) {
    shared_ptr(std::move(other)).swap(*this);
    return *this;
  }
  template <class U, class D,
            class = __enable_if_t<
                is_constructible<shared_ptr, unique_ptr<U, D> &&>::value>>
  shared_ptr &operator=(unique_ptr<U, D> &&other) {
    shared_ptr(std::move(other)).swap(*this);
    return *this;
  }

  void swap(shared_ptr &other) noexcept {
    std::swap(pointer_, other.pointer_);
    std::swap(block_, other.block_);
  }
  void reset() noexcept { shared_ptr().swap(*this); }
  template <class U, class = __if_constructible<U>> void reset(U *p) {
    shared_ptr(p).swap(*this);
  }
  template <class U, class D, class = __if_constructible<U>>
  void reset(U *p, D deleter) {
    shared_ptr(p, std::move(deleter)).swap(*this);
  }
  template <class U, class D, class A, class = __if_constructible<U>>
  void reset(U *p, D deleter, A allocator) {
    shared_ptr(p, std::move(deleter), allocator).swap(*this);
  }

  element_type *get() const noexcept { return pointer_; }
  typename add_lvalue_reference<element_type>::type operator*() const noexcept {
    return *pointer_;
  }
  element_type *operator->() const noexcept { return pointer_; }
  template <class E = element_type> E &operator[](ptrdiff_t i) const noexcept {
    return pointer_[i];
  }
  long use_count() const noexcept {
    return block_ == nullptr ? 0
                             : __atomic_load_n(&block_->uses, __ATOMIC_RELAXED);
  }
  bool unique() const noexcept { return use_count() == 1; }
  explicit operator bool() const noexcept { return pointer_ != nullptr; }
  template <class U>
  bool owner_before(const shared_ptr<U> &other) const noexcept {
    return less<__control_block *>()(block_, other.block_);
  }
  template <class U>
  bool owner_before(const weak_ptr<U> &other) const noexcept {
    return less<__control_block *>()(block_, other.block_);
  }

  // Shares the object of a new block.
  shared_ptr(true_type, element_type *p, __control_block *block)
      : pointer_(p), block_(block) {
    __share_this(p);
  }
  __control_block *__block() const noexcept { return block_; }

private:
  template <class> friend class shared_ptr;
  template <class> friend class weak_ptr;

  template <class U> static __control_block *__new_block(U *p, false_type) {
    static_assert(!is_void<U>::value, "cannot delete a pointer to void");
    static_assert(sizeof(U) > 0, "cannot delete an incomplete type");
    try {
      return new __pointer_block<U>(p);
    } catch (...) {
      delete p;
      throw;
    }
  }
  template <class U> static __control_block *__new_block(U *p, true_type) {
    try {
      return new __array_block<U>(p);
    } catch (...) {
      delete[] p;
      throw;
    }
  }

  // Sets the weak_ptr of an enable_shared_from_this.
  template <
      class U,
      class B = __remove_cv_t<typename remove_pointer<
          decltype(__shared_from_this_base(static_cast<U *>(nullptr)))>::type>>
  void __share(U *p, false_type, int) noexcept {
    const B *base = __shared_from_this_base(p);
    if (base != nullptr) {
      base->__share(shared_ptr<__remove_cv_t<U>>(
          *this, const_cast<__remove_cv_t<U> *>(p)));
    }
  }
  template <class U, class A> void __share(U *, A, long) noexcept {}
  template <class U> void __share_this(U *p) noexcept {
    __share(p, typename is_array<T>::type(), 0);
  }

  element_type *pointer_;
  __control_block *block_;
};

template <class T> class weak_ptr {
  template <class U>
  using __if_compatible = __enable_if_t<__shared_compatible<U, T>::value>;

public:
  typedef weak_ptr __cpp2rust_moves_into_variant; // See <variant>.
  typedef typename remove_extent<T>::type element_type;

  constexpr weak_ptr() noexcept : pointer_(nullptr), block_(nullptr) {}
  weak_ptr(const weak_ptr &other) noexcept
      : pointer_(other.pointer_), block_(other.block_) {
    __control_block::acquire_weak(block_);
  }
  template <class U, class = __if_compatible<U>>
  weak_ptr(const weak_ptr<U> &other) noexcept
      : pointer_(other.lock().get()), block_(other.block_) {
    __control_block::acquire_weak(block_);
  }
  template <class U, class = __if_compatible<U>>
  weak_ptr(const shared_ptr<U> &other) noexcept
      : pointer_(other.pointer_), block_(other.block_) {
    __control_block::acquire_weak(block_);
  }
  weak_ptr(weak_ptr &&other) noexcept
      : pointer_(other.pointer_), block_(other.block_) {
    other.pointer_ = nullptr;
    other.block_ = nullptr;
  }
  template <class U, class = __if_compatible<U>>
  weak_ptr(weak_ptr<U> &&other) noexcept
      : pointer_(other.lock().get()), block_(other.block_) {
    other.pointer_ = nullptr;
    other.block_ = nullptr;
  }
  ~weak_ptr() { __control_block::release_weak(block_); }

  weak_ptr &operator=(const weak_ptr &other) noexcept {
    weak_ptr(other).swap(*this);
    return *this;
  }
  template <class U, class = __if_compatible<U>>
  weak_ptr &operator=(const weak_ptr<U> &other) noexcept {
    weak_ptr(other).swap(*this);
    return *this;
  }
  template <class U, class = __if_compatible<U>>
  weak_ptr &operator=(const shared_ptr<U> &other) noexcept {
    weak_ptr(other).swap(*this);
    return *this;
  }
  weak_ptr &operator=(weak_ptr &&other) noexcept {
    weak_ptr(std::move(other)).swap(*this);
    return *this;
  }
  template <class U, class = __if_compatible<U>>
  weak_ptr &operator=(weak_ptr<U> &&other) noexcept {
    weak_ptr(std::move(other)).swap(*this);
    return *this;
  }

  void swap(weak_ptr &other) noexcept {
    std::swap(pointer_, other.pointer_);
    std::swap(block_, other.block_);
  }
  void reset() noexcept { weak_ptr().swap(*this); }
  long use_count() const noexcept {
    return block_ == nullptr ? 0
                             : __atomic_load_n(&block_->uses, __ATOMIC_RELAXED);
  }
  bool expired() const noexcept { return use_count() == 0; }
  shared_ptr<T> lock() const noexcept {
    shared_ptr<T> result;
    if (__control_block::acquire_used(block_)) {
      result.pointer_ = pointer_;
      result.block_ = block_;
    }
    return result;
  }
  template <class U>
  bool owner_before(const shared_ptr<U> &other) const noexcept {
    return less<__control_block *>()(block_, other.block_);
  }
  template <class U>
  bool owner_before(const weak_ptr<U> &other) const noexcept {
    return less<__control_block *>()(block_, other.block_);
  }

private:
  template <class> friend class shared_ptr;
  template <class> friend class weak_ptr;

  element_type *pointer_;
  __control_block *block_;
};

#if __cplusplus >= 201703L
template <class T> shared_ptr(weak_ptr<T>) -> shared_ptr<T>;
template <class T, class D> shared_ptr(unique_ptr<T, D>) -> shared_ptr<T>;
template <class T> weak_ptr(shared_ptr<T>) -> weak_ptr<T>;
#endif

template <class T> class enable_shared_from_this {
public:
  shared_ptr<T> shared_from_this() { return shared_ptr<T>(weak_this_); }
  shared_ptr<const T> shared_from_this() const {
    return shared_ptr<const T>(weak_this_);
  }
  weak_ptr<T> weak_from_this() noexcept { return weak_this_; }
  weak_ptr<const T> weak_from_this() const noexcept { return weak_this_; }

  template <class U> void __share(const shared_ptr<U> &p) const noexcept {
    if (weak_this_.expired()) {
      weak_this_ = p;
    }
  }
  friend const enable_shared_from_this *
  __shared_from_this_base(const enable_shared_from_this *base) {
    return base;
  }

protected:
  constexpr enable_shared_from_this() noexcept {}
  enable_shared_from_this(const enable_shared_from_this &) noexcept {}
  enable_shared_from_this &operator=(const enable_shared_from_this &) noexcept {
    return *this;
  }
  ~enable_shared_from_this() {}

private:
  mutable weak_ptr<T> weak_this_;
};

template <class T, class A, class... Args>
__enable_if_t<!is_array<T>::value, shared_ptr<T>>
allocate_shared(const A &allocator, Args &&...args) {
  typedef __remove_cv_t<T> object;
  typedef typename allocator_traits<A>::template rebind_alloc<object> rebound;
  __allocated_block<object, rebound> *block =
      new __allocated_block<object, rebound>(true_type(), rebound(allocator),
                                             std::forward<Args>(args)...);
  return shared_ptr<T>(true_type(), block->get(), block);
}
template <class T, class... Args>
__enable_if_t<!is_array<T>::value, shared_ptr<T>> make_shared(Args &&...args) {
  typedef __remove_cv_t<T> object;
  object *p = ::new object(std::forward<Args>(args)...);
  return shared_ptr<T>(p);
}
#if __cplusplus >= 202002L
template <class T, class Initialize = __value_initialize, class A,
          class... Args>
shared_ptr<T> __allocate_shared_array(const A &allocator, size_t size,
                                      const Args &...args) {
  typedef remove_cv_t<remove_extent_t<T>> element;
  typedef typename allocator_traits<A>::template rebind_alloc<
      remove_all_extents_t<element>>
      rebound;
  typedef __allocated_block<element, rebound, Initialize> block_type;
  block_type *block = new block_type(rebound(allocator), size, args...);
  return shared_ptr<T>(true_type(), block->get(), block);
}
template <class T>
  requires is_unbounded_array_v<T>
shared_ptr<T> make_shared(size_t size) {
  return std::__allocate_shared_array<T>(std::allocator<void>(), size);
}
template <class T>
  requires is_unbounded_array_v<T>
shared_ptr<T> make_shared(size_t size, const remove_extent_t<T> &value) {
  return std::__allocate_shared_array<T>(std::allocator<void>(), size, value);
}
template <class T>
  requires is_bounded_array_v<T>
shared_ptr<T> make_shared() {
  return std::__allocate_shared_array<T>(std::allocator<void>(), extent_v<T>);
}
template <class T>
  requires is_bounded_array_v<T>
shared_ptr<T> make_shared(const remove_extent_t<T> &value) {
  return std::__allocate_shared_array<T>(std::allocator<void>(), extent_v<T>,
                                         value);
}
template <class T, class A>
  requires is_unbounded_array_v<T>
shared_ptr<T> allocate_shared(const A &allocator, size_t size) {
  return std::__allocate_shared_array<T>(allocator, size);
}
template <class T, class A>
  requires is_unbounded_array_v<T>
shared_ptr<T> allocate_shared(const A &allocator, size_t size,
                              const remove_extent_t<T> &value) {
  return std::__allocate_shared_array<T>(allocator, size, value);
}
template <class T, class A>
  requires is_bounded_array_v<T>
shared_ptr<T> allocate_shared(const A &allocator) {
  return std::__allocate_shared_array<T>(allocator, extent_v<T>);
}
template <class T, class A>
  requires is_bounded_array_v<T>
shared_ptr<T> allocate_shared(const A &allocator,
                              const remove_extent_t<T> &value) {
  return std::__allocate_shared_array<T>(allocator, extent_v<T>, value);
}
template <class T, class A>
  requires(!is_unbounded_array_v<T>)
shared_ptr<T> allocate_shared_for_overwrite(const A &allocator) {
  if constexpr (is_array_v<T>) {
    return std::__allocate_shared_array<T, __default_initialize>(
        allocator, extent_v<T>, __default_initialize());
  } else {
    typedef remove_cv_t<T> object;
    typedef typename allocator_traits<A>::template rebind_alloc<object> rebound;
    typedef __allocated_block<object, rebound, __default_initialize> block_type;
    block_type *block =
        new block_type(rebound(allocator), 1, __default_initialize());
    return shared_ptr<T>(true_type(), block->get(), block);
  }
}
template <class T, class A>
  requires is_unbounded_array_v<T>
shared_ptr<T> allocate_shared_for_overwrite(const A &allocator, size_t size) {
  return std::__allocate_shared_array<T, __default_initialize>(
      allocator, size, __default_initialize());
}
template <class T>
  requires(!is_unbounded_array_v<T>)
shared_ptr<T> make_shared_for_overwrite() {
  if constexpr (is_array_v<T>) {
    return std::allocate_shared_for_overwrite<T>(std::allocator<void>());
  } else {
    return shared_ptr<T>(new remove_cv_t<T>);
  }
}
template <class T>
  requires is_unbounded_array_v<T>
shared_ptr<T> make_shared_for_overwrite(size_t size) {
  return std::allocate_shared_for_overwrite<T>(std::allocator<void>(), size);
}
#endif

template <class T, class U>
shared_ptr<T> static_pointer_cast(const shared_ptr<U> &p) noexcept {
  typedef typename shared_ptr<T>::element_type element;
  return shared_ptr<T>(p, static_cast<element *>(p.get()));
}
template <class T, class U>
shared_ptr<T> const_pointer_cast(const shared_ptr<U> &p) noexcept {
  typedef typename shared_ptr<T>::element_type element;
  return shared_ptr<T>(p, const_cast<element *>(p.get()));
}
template <class T, class U>
shared_ptr<T> dynamic_pointer_cast(const shared_ptr<U> &p) noexcept {
  typedef typename shared_ptr<T>::element_type element;
  element *result = dynamic_cast<element *>(p.get());
  if (result == nullptr) {
    return shared_ptr<T>();
  }
  return shared_ptr<T>(p, result);
}
#if __cplusplus >= 201703L
template <class T, class U>
shared_ptr<T> reinterpret_pointer_cast(const shared_ptr<U> &p) noexcept {
  typedef typename shared_ptr<T>::element_type element;
  return shared_ptr<T>(p, reinterpret_cast<element *>(p.get()));
}
#endif
#if __cplusplus >= 202002L
template <class T, class U>
shared_ptr<T> static_pointer_cast(shared_ptr<U> &&p) noexcept {
  typedef typename shared_ptr<T>::element_type element;
  element *result = static_cast<element *>(p.get());
  return shared_ptr<T>(std::move(p), result);
}
template <class T, class U>
shared_ptr<T> const_pointer_cast(shared_ptr<U> &&p) noexcept {
  typedef typename shared_ptr<T>::element_type element;
  element *result = const_cast<element *>(p.get());
  return shared_ptr<T>(std::move(p), result);
}
template <class T, class U>
shared_ptr<T> dynamic_pointer_cast(shared_ptr<U> &&p) noexcept {
  typedef typename shared_ptr<T>::element_type element;
  element *result = dynamic_cast<element *>(p.get());
  if (result == nullptr) {
    return shared_ptr<T>();
  }
  return shared_ptr<T>(std::move(p), result);
}
template <class T, class U>
shared_ptr<T> reinterpret_pointer_cast(shared_ptr<U> &&p) noexcept {
  typedef typename shared_ptr<T>::element_type element;
  element *result = reinterpret_cast<element *>(p.get());
  return shared_ptr<T>(std::move(p), result);
}
#endif

template <class D, class T> D *get_deleter(const shared_ptr<T> &p) noexcept {
  __control_block *block = p.__block();
  return block == nullptr ? nullptr
                          : static_cast<D *>(block->deleter(typeid(D)));
}

template <class T> void swap(shared_ptr<T> &a, shared_ptr<T> &b) noexcept {
  a.swap(b);
}
template <class T> void swap(weak_ptr<T> &a, weak_ptr<T> &b) noexcept {
  a.swap(b);
}

template <class T, class U>
bool operator==(const shared_ptr<T> &a, const shared_ptr<U> &b) noexcept {
  return a.get() == b.get();
}
template <class T> bool operator==(const shared_ptr<T> &p, nullptr_t) noexcept {
  return !p;
}
#if __cplusplus >= 202002L
template <class T, class U>
strong_ordering operator<=>(const shared_ptr<T> &a,
                            const shared_ptr<U> &b) noexcept {
  return a.get() <=> b.get();
}
template <class T>
strong_ordering operator<=>(const shared_ptr<T> &p, nullptr_t) noexcept {
  return p.get() <=>
         static_cast<typename shared_ptr<T>::element_type *>(nullptr);
}
#else
template <class T> bool operator==(nullptr_t, const shared_ptr<T> &p) noexcept {
  return !p;
}
template <class T, class U>
bool operator!=(const shared_ptr<T> &a, const shared_ptr<U> &b) noexcept {
  return a.get() != b.get();
}
template <class T> bool operator!=(const shared_ptr<T> &p, nullptr_t) noexcept {
  return static_cast<bool>(p);
}
template <class T> bool operator!=(nullptr_t, const shared_ptr<T> &p) noexcept {
  return static_cast<bool>(p);
}
template <class T, class U>
bool operator<(const shared_ptr<T> &a, const shared_ptr<U> &b) noexcept {
  typedef typename common_type<typename shared_ptr<T>::element_type *,
                               typename shared_ptr<U>::element_type *>::type
      pointer;
  return less<pointer>()(a.get(), b.get());
}
template <class T, class U>
bool operator>(const shared_ptr<T> &a, const shared_ptr<U> &b) noexcept {
  return b < a;
}
template <class T, class U>
bool operator<=(const shared_ptr<T> &a, const shared_ptr<U> &b) noexcept {
  return !(b < a);
}
template <class T, class U>
bool operator>=(const shared_ptr<T> &a, const shared_ptr<U> &b) noexcept {
  return !(a < b);
}
#endif

template <class C, class R, class T>
basic_ostream<C, R> &operator<<(basic_ostream<C, R> &os,
                                const shared_ptr<T> &p) {
  os << p.get();
  return os;
}

template <class T> struct hash<shared_ptr<T>> {
  size_t operator()(const shared_ptr<T> &p) const noexcept {
    return hash<typename shared_ptr<T>::element_type *>()(p.get());
  }
};

template <class T = void> struct owner_less;
template <class T> struct owner_less<shared_ptr<T>> {
  bool operator()(const shared_ptr<T> &a,
                  const shared_ptr<T> &b) const noexcept {
    return a.owner_before(b);
  }
  bool operator()(const shared_ptr<T> &a, const weak_ptr<T> &b) const noexcept {
    return a.owner_before(b);
  }
  bool operator()(const weak_ptr<T> &a, const shared_ptr<T> &b) const noexcept {
    return a.owner_before(b);
  }
};
template <class T> struct owner_less<weak_ptr<T>> {
  bool operator()(const weak_ptr<T> &a, const weak_ptr<T> &b) const noexcept {
    return a.owner_before(b);
  }
  bool operator()(const shared_ptr<T> &a, const weak_ptr<T> &b) const noexcept {
    return a.owner_before(b);
  }
  bool operator()(const weak_ptr<T> &a, const shared_ptr<T> &b) const noexcept {
    return a.owner_before(b);
  }
};
template <> struct owner_less<void> {
  typedef void is_transparent;
  template <class P, class Q>
  bool operator()(const P &a, const Q &b) const noexcept {
    return a.owner_before(b);
  }
};

// What other headers of libstdc++ use.
template <class T, __gnu_cxx::_Lock_policy = __gnu_cxx::__default_lock_policy>
class __shared_ptr : public shared_ptr<T> {
public:
  using shared_ptr<T>::shared_ptr;
};
} // namespace std
#endif
