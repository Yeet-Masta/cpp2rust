// -*- C++ -*-
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// [container.alloc.reqmts]: how the containers written in C++ use their
// allocator. The objects of std::allocator are those of new.
#ifndef CPP2RUST_LIBRARY_ALLOCATOR_H
#define CPP2RUST_LIBRARY_ALLOCATOR_H

#include <bits/alloc_traits.h>
#include <bits/allocator.h>
#include <bits/stl_pair.h>
#include <bits/uses_allocator.h>
#include <new>
#include <tuple>
#include <type_traits>

// Not a system header, even if one includes it.
# 20 "bits/cpp2rust_allocator.h"
namespace std {
template <class Alloc> struct __cpp2rust_is_std_allocator : false_type {};
template <class T>
struct __cpp2rust_is_std_allocator<allocator<T>> : true_type {};

// Whether the allocator constructs the elements with itself, or with the one
// that get returns, if they use an allocator.
template <class Alloc> struct __cpp2rust_passes_allocator : false_type {};

// As pair_in_place of rules/pair/library.h.
template <class T1, class T2> pair<T1, T2> __cpp2rust_pair_in_place(T1, T2) {
  __builtin_unreachable();
}

// Selects the constructor of a node of a map with the arguments of the
// constructor of the mapped value.
struct __cpp2rust_mapped {};

// [allocator.uses.construction].
template <class T> struct __cpp2rust_using_allocator {
  template <class Alloc, class... Args>
  static T make(const Alloc &allocator, Args &&...args) {
    if constexpr (!uses_allocator<T, Alloc>::value) {
      return T(std::forward<Args>(args)...);
    } else if constexpr (is_constructible<T, allocator_arg_t, const Alloc &,
                                          Args...>::value) {
      return T(allocator_arg, allocator, std::forward<Args>(args)...);
    } else {
      return T(std::forward<Args>(args)..., allocator);
    }
  }
};
template <class T1, class T2> struct __cpp2rust_using_allocator<pair<T1, T2>> {
  typedef __cpp2rust_using_allocator<typename remove_const<T1>::type> First;
  typedef __cpp2rust_using_allocator<typename remove_const<T2>::type> Second;

  template <class Alloc> static pair<T1, T2> make(const Alloc &allocator) {
    return std::__cpp2rust_pair_in_place<T1, T2>(First::make(allocator),
                                                 Second::make(allocator));
  }
  template <class Alloc, class U1, class U2>
  static pair<T1, T2> make(const Alloc &allocator, U1 &&first, U2 &&second) {
    return std::__cpp2rust_pair_in_place<T1, T2>(
        First::make(allocator, std::forward<U1>(first)),
        Second::make(allocator, std::forward<U2>(second)));
  }
  template <class Alloc, class U1, class U2>
  static pair<T1, T2> make(const Alloc &allocator, const pair<U1, U2> &value) {
    return make(allocator, value.first, value.second);
  }
  template <class Alloc, class U1, class U2>
  static pair<T1, T2> make(const Alloc &allocator, pair<U1, U2> &value) {
    return make(allocator, value.first, value.second);
  }
  template <class Alloc, class U1, class U2>
  static pair<T1, T2> make(const Alloc &allocator, pair<U1, U2> &&value) {
    return make(allocator, std::forward<U1>(value.first),
                std::forward<U2>(value.second));
  }
  template <class Alloc, class K, class... Args>
  static pair<T1, T2> make(const Alloc &allocator, __cpp2rust_mapped, K &&key,
                           Args &&...args) {
    return std::__cpp2rust_pair_in_place<T1, T2>(
        First::make(allocator, std::forward<K>(key)),
        Second::make(allocator, std::forward<Args>(args)...));
  }
  template <class Alloc, class... Args1, class... Args2>
  static pair<T1, T2> make(const Alloc &allocator, piecewise_construct_t,
                           tuple<Args1...> &&first, tuple<Args2...> &&second) {
    return make(allocator, first, second,
                typename _Build_index_tuple<sizeof...(Args1)>::__type(),
                typename _Build_index_tuple<sizeof...(Args2)>::__type());
  }
  template <class Alloc, class... Args1, class... Args2>
  static pair<T1, T2> make(const Alloc &allocator, piecewise_construct_t piece,
                           const tuple<Args1...> &first,
                           const tuple<Args2...> &second) {
    return make(allocator, piece, tuple<Args1...>(first),
                tuple<Args2...>(second));
  }

private:
  template <class Alloc, class... Args1, size_t... Is, class... Args2,
            size_t... Js>
  static pair<T1, T2> make(const Alloc &allocator, tuple<Args1...> &first,
                           tuple<Args2...> &second, _Index_tuple<Is...>,
                           _Index_tuple<Js...>) {
    return std::__cpp2rust_pair_in_place<T1, T2>(
        First::make(allocator, std::forward<Args1>(std::get<Is>(first))...),
        Second::make(allocator, std::forward<Args2>(std::get<Js>(second))...));
  }
};

// Memory for an object, which is returned if its constructor throws.
template <class Object, class Alloc> struct __cpp2rust_allocation {
  typedef typename allocator_traits<Alloc>::template rebind_alloc<Object>
      allocator_type;
  typedef allocator_traits<allocator_type> traits;

  explicit __cpp2rust_allocation(const Alloc &other)
      : allocator(other), object(traits::allocate(allocator, 1)) {}
  ~__cpp2rust_allocation() {
    if (object != nullptr) {
      traits::deallocate(allocator, object, 1);
    }
  }
  Object *release() {
    Object *released = object;
    object = nullptr;
    return released;
  }

  allocator_type allocator;
  Object *object;
};

// Whether the allocator has its own way to construct a T, or to destroy one.
template <class Alloc, class T, class Void, class... Args>
struct __cpp2rust_has_construct : false_type {};
template <class Alloc, class T, class... Args>
struct __cpp2rust_has_construct<Alloc, T,
                                __void_t<decltype(declval<Alloc &>().construct(
                                    declval<T *>(), declval<Args>()...))>,
                                Args...> : true_type {};
template <class Alloc, class T, class = void>
struct __cpp2rust_has_destroy : false_type {};
template <class Alloc, class T>
struct __cpp2rust_has_destroy<
    Alloc, T, __void_t<decltype(declval<Alloc &>().destroy(declval<T *>()))>>
    : true_type {};

// The element that an allocator constructs, which is a part of a node. The
// links of the node are constructed before.
template <class Node, class = void> struct __cpp2rust_node_element {
  typedef Node type;
  static void start(Node *) {}
  static Node *get(Node *node) { return node; }
};
template <class Node>
struct __cpp2rust_node_element<Node,
                               __void_t<typename Node::__cpp2rust_links>> {
  typedef decltype(Node::value) type;
  static void start(Node *node) {
    typedef typename Node::__cpp2rust_links links;
    ::new (static_cast<void *>(static_cast<links *>(node))) links();
  }
  static type *get(Node *node) { return std::__addressof(node->value); }
};

template <class Node, class Alloc, class... Args>
void __cpp2rust_construct_node(Alloc &allocator, Node *node, Args &&...args) {
  typedef __cpp2rust_node_element<Node> element;
  if constexpr (__cpp2rust_has_construct<Alloc, typename element::type, void,
                                         Args...>::value) {
    element::start(node);
    allocator.construct(element::get(node), std::forward<Args>(args)...);
  } else {
    ::new (static_cast<void *>(node)) Node(std::forward<Args>(args)...);
  }
}
template <class Node, class Alloc, class K, class... Args>
void __cpp2rust_construct_node(Alloc &allocator, Node *node, __cpp2rust_mapped,
                               K &&key, Args &&...args) {
  typedef __cpp2rust_node_element<Node> element;
  if constexpr (__cpp2rust_has_construct<Alloc, typename element::type, void,
                                         const piecewise_construct_t &,
                                         tuple<K &&>,
                                         tuple<Args &&...>>::value) {
    element::start(node);
    allocator.construct(element::get(node), piecewise_construct,
                        std::forward_as_tuple(std::forward<K>(key)),
                        std::forward_as_tuple(std::forward<Args>(args)...));
  } else {
    ::new (static_cast<void *>(node)) Node(
        __cpp2rust_mapped(), std::forward<K>(key), std::forward<Args>(args)...);
  }
}

template <class Node, class Alloc, class... Args>
Node *__cpp2rust_new_node(const Alloc &allocator, Args &&...args) {
  if constexpr (__cpp2rust_is_std_allocator<Alloc>::value) {
    return new Node(std::forward<Args>(args)...);
  } else {
    __cpp2rust_allocation<Node, Alloc> allocation(allocator);
    if constexpr (__cpp2rust_passes_allocator<Alloc>::value) {
      ::new (static_cast<void *>(allocation.object)) Node(
          allocator_arg, __cpp2rust_passes_allocator<Alloc>::get(allocator),
          std::forward<Args>(args)...);
    } else {
      std::__cpp2rust_construct_node(allocation.allocator, allocation.object,
                                     std::forward<Args>(args)...);
    }
    return allocation.release();
  }
}

template <class T, class Alloc, class... Args>
T *__cpp2rust_new_element(const Alloc &allocator, Args &&...args) {
  if constexpr (__cpp2rust_passes_allocator<Alloc>::value) {
    __cpp2rust_allocation<T, Alloc> allocation(allocator);
    ::new (static_cast<void *>(allocation.object))
        T(__cpp2rust_using_allocator<T>::make(
            __cpp2rust_passes_allocator<Alloc>::get(allocator),
            std::forward<Args>(args)...));
    return allocation.release();
  } else {
    return std::__cpp2rust_new_node<T>(allocator, std::forward<Args>(args)...);
  }
}

template <class Object, class Alloc>
void __cpp2rust_delete(const Alloc &allocator, Object *object) {
  if constexpr (__cpp2rust_is_std_allocator<Alloc>::value) {
    delete object;
  } else if (object != nullptr) {
    typedef typename allocator_traits<Alloc>::template rebind_alloc<Object>
        rebound_type;
    typedef __cpp2rust_node_element<Object> element;
    rebound_type rebound(allocator);
    if constexpr (__cpp2rust_has_destroy<rebound_type,
                                         typename element::type>::value) {
      rebound.destroy(element::get(object));
    } else {
      object->~Object();
    }
    allocator_traits<rebound_type>::deallocate(rebound, object, 1);
  }
}

template <class Alloc> Alloc __cpp2rust_copied(const Alloc &allocator) {
  if constexpr (__cpp2rust_is_std_allocator<Alloc>::value) {
    return Alloc();
  } else {
    return allocator_traits<Alloc>::select_on_container_copy_construction(
        allocator);
  }
}

// Whether the memory of the one can be returned to the other.
template <class Alloc>
bool __cpp2rust_same_allocator(const Alloc &a, const Alloc &b) {
  if constexpr (allocator_traits<Alloc>::is_always_equal::value) {
    return true;
  } else {
    return a == b;
  }
}

// Whether a move assignment takes the memory of the other container.
template <class Alloc>
bool __cpp2rust_takes_memory(const Alloc &a, const Alloc &b) {
  if constexpr (allocator_traits<
                    Alloc>::propagate_on_container_move_assignment::value) {
    return true;
  } else {
    return std::__cpp2rust_same_allocator(a, b);
  }
}
template <class Alloc>
void __cpp2rust_move_allocator(Alloc &allocator, Alloc &other) {
  if constexpr (!__cpp2rust_is_std_allocator<Alloc>::value &&
                allocator_traits<
                    Alloc>::propagate_on_container_move_assignment::value) {
    allocator = std::move(other);
  }
}

// Whether a copy assignment replaces the allocator, so that the container needs
// new memory.
template <class Alloc>
bool __cpp2rust_replaces_allocator(const Alloc &a, const Alloc &b) {
  if constexpr (allocator_traits<
                    Alloc>::propagate_on_container_copy_assignment::value) {
    return !std::__cpp2rust_same_allocator(a, b);
  } else {
    return false;
  }
}
template <class Alloc>
void __cpp2rust_copy_allocator(Alloc &allocator, const Alloc &other) {
  if constexpr (allocator_traits<
                    Alloc>::propagate_on_container_copy_assignment::value) {
    allocator = other;
  }
}
template <class Alloc>
void __cpp2rust_swap_allocators(Alloc &a, Alloc &b) noexcept {
  if constexpr (!__cpp2rust_is_std_allocator<Alloc>::value &&
                allocator_traits<Alloc>::propagate_on_container_swap::value) {
    using std::swap;
    swap(a, b);
  }
}

template <class Container, class Alloc>
using __cpp2rust_enable_uses =
    typename enable_if<uses_allocator<Container, Alloc>::value, int>::type;
} // namespace std

#endif
