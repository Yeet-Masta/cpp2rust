// -*- C++ -*-
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// [mem.res.class], [mem.poly.allocator.class] and [mem.res.global]
#ifndef CPP2RUST_LIBRARY_BITS_MEMORY_RESOURCE_H
#define CPP2RUST_LIBRARY_BITS_MEMORY_RESOURCE_H

#if __cplusplus >= 201703L
#define __glibcxx_want_polymorphic_allocator
#include <atomic>
#include <bits/cpp2rust_allocator.h>
#include <bits/version.h>
#include <cstddef>
#include <new>

// Not a system header, even if one includes it.
# 19 "bits/memory_resource.h"
namespace std {
namespace pmr {
class memory_resource {
public:
  memory_resource() = default;
  memory_resource(const memory_resource &) = default;
  virtual ~memory_resource() {}
  memory_resource &operator=(const memory_resource &) = default;

  [[nodiscard]] void *allocate(size_t bytes,
                               size_t alignment = alignof(max_align_t)) {
    return do_allocate(bytes, alignment);
  }
  void deallocate(void *memory, size_t bytes,
                  size_t alignment = alignof(max_align_t)) {
    do_deallocate(memory, bytes, alignment);
  }
  bool is_equal(const memory_resource &other) const noexcept {
    return do_is_equal(other);
  }

private:
  virtual void *do_allocate(size_t bytes, size_t alignment) = 0;
  virtual void do_deallocate(void *memory, size_t bytes, size_t alignment) = 0;
  virtual bool do_is_equal(const memory_resource &other) const noexcept = 0;
};

inline bool operator==(const memory_resource &a,
                       const memory_resource &b) noexcept {
  return &a == &b || a.is_equal(b);
}
#if __cplusplus < 202002L
inline bool operator!=(const memory_resource &a,
                       const memory_resource &b) noexcept {
  return !(a == b);
}
#endif

class __cpp2rust_new_delete_resource : public memory_resource {
  void *do_allocate(size_t bytes, size_t alignment) override {
    if (alignment > __STDCPP_DEFAULT_NEW_ALIGNMENT__) {
      return ::operator new(bytes, align_val_t(alignment));
    }
    return ::operator new(bytes);
  }
  void do_deallocate(void *memory, size_t, size_t alignment) override {
    if (alignment > __STDCPP_DEFAULT_NEW_ALIGNMENT__) {
      ::operator delete(memory, align_val_t(alignment));
    } else {
      ::operator delete(memory);
    }
  }
  bool do_is_equal(const memory_resource &other) const noexcept override {
    return this == &other;
  }
};

class __cpp2rust_null_resource : public memory_resource {
  void *do_allocate(size_t, size_t) override { throw bad_alloc(); }
  void do_deallocate(void *, size_t, size_t) override {}
  bool do_is_equal(const memory_resource &other) const noexcept override {
    return this == &other;
  }
};

inline memory_resource *new_delete_resource() noexcept {
  // It is never destroyed.
  static memory_resource *resource = new __cpp2rust_new_delete_resource();
  return resource;
}
inline memory_resource *null_memory_resource() noexcept {
  static memory_resource *resource = new __cpp2rust_null_resource();
  return resource;
}

inline atomic<memory_resource *> &__cpp2rust_default_resource() {
  static atomic<memory_resource *> resource(new_delete_resource());
  return resource;
}
inline memory_resource *get_default_resource() noexcept {
  return __cpp2rust_default_resource().load();
}
inline memory_resource *
set_default_resource(memory_resource *resource) noexcept {
  return __cpp2rust_default_resource().exchange(
      resource == nullptr ? new_delete_resource() : resource);
}

// [mem.poly.allocator.class]
#if __cplusplus >= 202002L
template <class T = byte>
#else
template <class T>
#endif
class polymorphic_allocator {
public:
  typedef T value_type;

  polymorphic_allocator() noexcept : resource_(get_default_resource()) {}
  polymorphic_allocator(memory_resource *resource) : resource_(resource) {}
  polymorphic_allocator(const polymorphic_allocator &other) = default;
  template <class U>
  polymorphic_allocator(const polymorphic_allocator<U> &other) noexcept
      : resource_(other.resource()) {}
  polymorphic_allocator &operator=(const polymorphic_allocator &) = delete;

  [[nodiscard]] T *allocate(size_t count) {
    if (count > static_cast<size_t>(-1) / 2 / sizeof(T)) {
      throw bad_array_new_length();
    }
    return static_cast<T *>(resource_->allocate(count * sizeof(T), alignof(T)));
  }
  void deallocate(T *memory, size_t count) noexcept {
    resource_->deallocate(memory, count * sizeof(T), alignof(T));
  }
#if __cplusplus >= 202002L
  [[nodiscard]] void *allocate_bytes(size_t bytes,
                                     size_t alignment = alignof(max_align_t)) {
    return resource_->allocate(bytes, alignment);
  }
  void deallocate_bytes(void *memory, size_t bytes,
                        size_t alignment = alignof(max_align_t)) {
    resource_->deallocate(memory, bytes, alignment);
  }
  template <class U> [[nodiscard]] U *allocate_object(size_t count = 1) {
    if (count > static_cast<size_t>(-1) / 2 / sizeof(U)) {
      throw bad_array_new_length();
    }
    return static_cast<U *>(allocate_bytes(count * sizeof(U), alignof(U)));
  }
  template <class U> void deallocate_object(U *memory, size_t count = 1) {
    deallocate_bytes(memory, count * sizeof(U), alignof(U));
  }
  template <class U, class... Args>
  [[nodiscard]] U *new_object(Args &&...args) {
    U *object = allocate_object<U>();
    try {
      construct(object, std::forward<Args>(args)...);
    } catch (...) {
      deallocate_object(object);
      throw;
    }
    return object;
  }
  template <class U> void delete_object(U *object) {
    object->~U();
    deallocate_object(object);
  }
#endif
  template <class U, class... Args> void construct(U *object, Args &&...args) {
    ::new (static_cast<void *>(object)) U(__cpp2rust_using_allocator<U>::make(
        *this, std::forward<Args>(args)...));
  }
  template <class U> void destroy(U *object) { object->~U(); }
  polymorphic_allocator select_on_container_copy_construction() const {
    return polymorphic_allocator();
  }
  memory_resource *resource() const { return resource_; }

private:
  memory_resource *resource_;
};

template <class T, class U>
bool operator==(const polymorphic_allocator<T> &a,
                const polymorphic_allocator<U> &b) noexcept {
  return *a.resource() == *b.resource();
}
#if __cplusplus < 202002L
template <class T, class U>
bool operator!=(const polymorphic_allocator<T> &a,
                const polymorphic_allocator<U> &b) noexcept {
  return !(a == b);
}
#endif

} // namespace pmr

template <class T>
struct __cpp2rust_passes_allocator<pmr::polymorphic_allocator<T>> : true_type {
  static const pmr::polymorphic_allocator<T> &
  get(const pmr::polymorphic_allocator<T> &allocator) {
    return allocator;
  }
};
} // namespace std
#endif
#endif
