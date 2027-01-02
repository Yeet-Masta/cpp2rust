// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Definitions of the functions of <memory> for raw memory (see the comment of
// rules/algorithm/library.h).
#include <iterator>
#include <memory>
#include <new>
#include <utility>

template <class T> void *raw_address(T &object) {
  return const_cast<void *>(static_cast<const volatile void *>(&object));
}

template <class T, class U>
bool allocator_operator_EqualEqual(const std::allocator<T> &,
                                   const std::allocator<U> &) {
  return true;
}
template <class T, class U>
bool allocator_operator_ExclaimEqual(const std::allocator<T> &,
                                     const std::allocator<U> &) {
  return false;
}

// [specialized.destroy], but for the standards that don't have it.
template <class T> void destroy_object(T *location) {
  if constexpr (std::is_array<T>::value) {
    for (auto &element : *location) {
      cpp2rust_library::destroy_object(&element);
    }
  } else {
    location->~T();
  }
}

// The objects that an algorithm constructed in raw memory, which are destroyed
// if the construction of another one throws.
template <class It> struct ConstructedRange {
  It first;
  It &current;
  bool done = false;

  ConstructedRange(It &current) : first(current), current(current) {}
  ConstructedRange(const ConstructedRange &) = delete;
  ~ConstructedRange() {
    if (!done) {
      for (; first != current; ++first) {
        cpp2rust_library::destroy_object(&*first);
      }
    }
  }
};

template <class It>
using iterator_value = typename std::iterator_traits<It>::value_type;

// [uninitialized.copy]
template <class InputIt, class ForwardIt>
ForwardIt uninitialized_copy(InputIt first, InputIt last, ForwardIt result) {
  typedef cpp2rust_library::iterator_value<ForwardIt> T;
  cpp2rust_library::ConstructedRange<ForwardIt> constructed(result);
  for (; first != last; ++result, (void)++first) {
    ::new (cpp2rust_library::raw_address(*result)) T(*first);
  }
  constructed.done = true;
  return result;
}

template <class InputIt, class Size, class ForwardIt>
ForwardIt uninitialized_copy_n(InputIt first, Size n, ForwardIt result) {
  typedef cpp2rust_library::iterator_value<ForwardIt> T;
  cpp2rust_library::ConstructedRange<ForwardIt> constructed(result);
  for (; n > 0; ++result, (void)++first, --n) {
    ::new (cpp2rust_library::raw_address(*result)) T(*first);
  }
  constructed.done = true;
  return result;
}

// [uninitialized.fill]
template <class ForwardIt, class V>
void uninitialized_fill(ForwardIt first, ForwardIt last, const V &x) {
  typedef cpp2rust_library::iterator_value<ForwardIt> T;
  cpp2rust_library::ConstructedRange<ForwardIt> constructed(first);
  for (; first != last; ++first) {
    ::new (cpp2rust_library::raw_address(*first)) T(x);
  }
  constructed.done = true;
}

template <class ForwardIt, class Size, class V>
ForwardIt uninitialized_fill_n(ForwardIt first, Size n, const V &x) {
  typedef cpp2rust_library::iterator_value<ForwardIt> T;
  cpp2rust_library::ConstructedRange<ForwardIt> constructed(first);
  for (; n > 0; ++first, --n) {
    ::new (cpp2rust_library::raw_address(*first)) T(x);
  }
  constructed.done = true;
  return first;
}

#if __cplusplus >= 201703L
// [uninitialized.construct.default]
template <class ForwardIt>
void uninitialized_default_construct(ForwardIt first, ForwardIt last) {
  typedef cpp2rust_library::iterator_value<ForwardIt> T;
  cpp2rust_library::ConstructedRange<ForwardIt> constructed(first);
  for (; first != last; ++first) {
    ::new (cpp2rust_library::raw_address(*first)) T;
  }
  constructed.done = true;
}

template <class ForwardIt, class Size>
ForwardIt uninitialized_default_construct_n(ForwardIt first, Size n) {
  typedef cpp2rust_library::iterator_value<ForwardIt> T;
  cpp2rust_library::ConstructedRange<ForwardIt> constructed(first);
  for (; n > 0; ++first, --n) {
    ::new (cpp2rust_library::raw_address(*first)) T;
  }
  constructed.done = true;
  return first;
}

// [uninitialized.construct.value]
template <class ForwardIt>
void uninitialized_value_construct(ForwardIt first, ForwardIt last) {
  typedef cpp2rust_library::iterator_value<ForwardIt> T;
  cpp2rust_library::ConstructedRange<ForwardIt> constructed(first);
  for (; first != last; ++first) {
    ::new (cpp2rust_library::raw_address(*first)) T();
  }
  constructed.done = true;
}

template <class ForwardIt, class Size>
ForwardIt uninitialized_value_construct_n(ForwardIt first, Size n) {
  typedef cpp2rust_library::iterator_value<ForwardIt> T;
  cpp2rust_library::ConstructedRange<ForwardIt> constructed(first);
  for (; n > 0; ++first, --n) {
    ::new (cpp2rust_library::raw_address(*first)) T();
  }
  constructed.done = true;
  return first;
}

// [uninitialized.move]
template <class InputIt, class ForwardIt>
ForwardIt uninitialized_move(InputIt first, InputIt last, ForwardIt result) {
  typedef cpp2rust_library::iterator_value<ForwardIt> T;
  cpp2rust_library::ConstructedRange<ForwardIt> constructed(result);
  for (; first != last; ++result, (void)++first) {
    ::new (cpp2rust_library::raw_address(*result)) T(std::move(*first));
  }
  constructed.done = true;
  return result;
}

template <class InputIt, class Size, class ForwardIt>
std::pair<InputIt, ForwardIt> uninitialized_move_n(InputIt first, Size n,
                                                   ForwardIt result) {
  typedef cpp2rust_library::iterator_value<ForwardIt> T;
  cpp2rust_library::ConstructedRange<ForwardIt> constructed(result);
  for (; n > 0; ++result, (void)++first, --n) {
    ::new (cpp2rust_library::raw_address(*result)) T(std::move(*first));
  }
  constructed.done = true;
  return std::pair<InputIt, ForwardIt>(first, result);
}

// [specialized.destroy]
template <class T> void destroy_at(T *location) {
  cpp2rust_library::destroy_object(location);
}

template <class ForwardIt> void destroy(ForwardIt first, ForwardIt last) {
  for (; first != last; ++first) {
    cpp2rust_library::destroy_object(&*first);
  }
}

template <class ForwardIt, class Size>
ForwardIt destroy_n(ForwardIt first, Size n) {
  for (; n > 0; (void)++first, --n) {
    cpp2rust_library::destroy_object(&*first);
  }
  return first;
}
#endif

#if __cplusplus >= 202002L
// [specialized.construct]
template <class T, class... Args> T *construct_at(T *location, Args &&...args) {
  if constexpr (std::is_array<T>::value) {
    return ::new (cpp2rust_library::raw_address(*location)) T[1]();
  } else {
    return ::new (cpp2rust_library::raw_address(*location))
        T(std::forward<Args>(args)...);
  }
}
#endif
