// -*- C++ -*-
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// [insert.iterators], instead of those of the header of the system.
#ifndef CPP2RUST_LIBRARY_STL_ITERATOR_H
#define CPP2RUST_LIBRARY_STL_ITERATOR_H

// Those that it includes aren't renamed.
#include <bits/cpp_type_traits.h>
#include <bits/move.h>
#include <bits/ptr_traits.h>
#include <bits/stl_iterator_base_types.h>
#include <ext/type_traits.h>
#if __cplusplus >= 202002L
#include <bits/exception_defines.h>
#include <bits/iterator_concepts.h>
#include <bits/stl_construct.h>
#include <compare>
#include <limits>
#include <new>
#endif

#define back_insert_iterator __system_back_insert_iterator
#define back_inserter __system_back_inserter
#define common_iterator __system_common_iterator
#define front_insert_iterator __system_front_insert_iterator
#define front_inserter __system_front_inserter
#define insert_iterator __system_insert_iterator
#define inserter __system_inserter
#define make_move_iterator __system_make_move_iterator
#define make_reverse_iterator __system_make_reverse_iterator
#define move_iterator __system_move_iterator
#define move_sentinel __system_move_sentinel
#define reverse_iterator __system_reverse_iterator
#include_next <bits/stl_iterator.h>
#undef back_insert_iterator
#undef back_inserter
#undef common_iterator
#undef front_insert_iterator
#undef front_inserter
#undef insert_iterator
#undef inserter
#undef make_move_iterator
#undef make_reverse_iterator
#undef move_iterator
#undef move_sentinel
#undef reverse_iterator

// Not a system header, even if one includes it.
# 52 "bits/stl_iterator.h"
namespace std {
#if __cplusplus >= 202002L
typedef ptrdiff_t __cpp2rust_insert_difference;
#else
typedef void __cpp2rust_insert_difference;
#endif

template <class Container> class back_insert_iterator {
public:
  typedef output_iterator_tag iterator_category;
  typedef void value_type;
  typedef __cpp2rust_insert_difference difference_type;
  typedef void pointer;
  typedef void reference;
  typedef Container container_type;

  explicit back_insert_iterator(Container &container)
      : container_(&container) {}

  back_insert_iterator &operator=(const typename Container::value_type &value) {
    container_->push_back(value);
    return *this;
  }
  back_insert_iterator &operator=(typename Container::value_type &&value) {
    container_->push_back(std::move(value));
    return *this;
  }
  back_insert_iterator &operator*() { return *this; }
  back_insert_iterator &operator++() { return *this; }
  back_insert_iterator operator++(int) { return *this; }

private:
  Container *container_;
};

template <class Container>
back_insert_iterator<Container> back_inserter(Container &container) {
  return back_insert_iterator<Container>(container);
}

template <class Container> class front_insert_iterator {
public:
  typedef output_iterator_tag iterator_category;
  typedef void value_type;
  typedef __cpp2rust_insert_difference difference_type;
  typedef void pointer;
  typedef void reference;
  typedef Container container_type;

  explicit front_insert_iterator(Container &container)
      : container_(&container) {}

  front_insert_iterator &
  operator=(const typename Container::value_type &value) {
    container_->push_front(value);
    return *this;
  }
  front_insert_iterator &operator=(typename Container::value_type &&value) {
    container_->push_front(std::move(value));
    return *this;
  }
  front_insert_iterator &operator*() { return *this; }
  front_insert_iterator &operator++() { return *this; }
  front_insert_iterator operator++(int) { return *this; }

private:
  Container *container_;
};

template <class Container>
front_insert_iterator<Container> front_inserter(Container &container) {
  return front_insert_iterator<Container>(container);
}

template <class Container> class insert_iterator {
public:
  typedef output_iterator_tag iterator_category;
  typedef void value_type;
  typedef __cpp2rust_insert_difference difference_type;
  typedef void pointer;
  typedef void reference;
  typedef Container container_type;

  insert_iterator(Container &container, typename Container::iterator position)
      : container_(&container), position_(position) {}

  insert_iterator &operator=(const typename Container::value_type &value) {
    position_ = container_->insert(position_, value);
    ++position_;
    return *this;
  }
  insert_iterator &operator=(typename Container::value_type &&value) {
    position_ = container_->insert(position_, std::move(value));
    ++position_;
    return *this;
  }
  insert_iterator &operator*() { return *this; }
  insert_iterator &operator++() { return *this; }
  insert_iterator &operator++(int) { return *this; }

private:
  Container *container_;
  typename Container::iterator position_;
};

template <class Container>
insert_iterator<Container> inserter(Container &container,
                                    typename Container::iterator position) {
  return insert_iterator<Container>(container, position);
}

template <class It> class reverse_iterator {
public:
  typedef It iterator_type;
  typedef typename iterator_traits<It>::pointer pointer;
#if __cplusplus >= 202002L
  typedef __conditional_t<random_access_iterator<It>,
                          random_access_iterator_tag,
                          bidirectional_iterator_tag>
      iterator_concept;
  typedef __detail::__clamp_iter_cat<
      typename iterator_traits<It>::iterator_category,
      random_access_iterator_tag>
      iterator_category;
  typedef iter_value_t<It> value_type;
  typedef iter_difference_t<It> difference_type;
  typedef iter_reference_t<It> reference;
#else
  typedef typename iterator_traits<It>::iterator_category iterator_category;
  typedef typename iterator_traits<It>::value_type value_type;
  typedef typename iterator_traits<It>::difference_type difference_type;
  typedef typename iterator_traits<It>::reference reference;
#endif

  constexpr reverse_iterator() : base_() {}
  constexpr explicit reverse_iterator(It base) : base_(base) {}
  template <class U, typename enable_if<!is_same<U, It>::value &&
                                            is_convertible<U, It>::value,
                                        int>::type = 0>
  constexpr reverse_iterator(const reverse_iterator<U> &other)
      : base_(other.base()) {}

  constexpr It base() const { return base_; }
  _GLIBCXX17_CONSTEXPR reference operator*() const {
    It position = base_;
    --position;
    return *position;
  }
  _GLIBCXX17_CONSTEXPR pointer operator->() const {
    It position = base_;
    --position;
    if constexpr (is_pointer<pointer>::value) {
      return std::addressof(*position);
    } else {
      return position.operator->();
    }
  }
  _GLIBCXX17_CONSTEXPR reference operator[](difference_type n) const {
    return *(*this + n);
  }

  _GLIBCXX17_CONSTEXPR reverse_iterator &operator++() {
    --base_;
    return *this;
  }
  _GLIBCXX17_CONSTEXPR reverse_iterator operator++(int) {
    reverse_iterator old = *this;
    --base_;
    return old;
  }
  _GLIBCXX17_CONSTEXPR reverse_iterator &operator--() {
    ++base_;
    return *this;
  }
  _GLIBCXX17_CONSTEXPR reverse_iterator operator--(int) {
    reverse_iterator old = *this;
    ++base_;
    return old;
  }
  _GLIBCXX17_CONSTEXPR reverse_iterator operator+(difference_type n) const {
    return reverse_iterator(base_ - n);
  }
  _GLIBCXX17_CONSTEXPR reverse_iterator operator-(difference_type n) const {
    return reverse_iterator(base_ + n);
  }
  _GLIBCXX17_CONSTEXPR reverse_iterator &operator+=(difference_type n) {
    base_ -= n;
    return *this;
  }
  _GLIBCXX17_CONSTEXPR reverse_iterator &operator-=(difference_type n) {
    base_ += n;
    return *this;
  }

private:
  It base_;
};

template <class It, class U>
_GLIBCXX17_CONSTEXPR bool operator==(const reverse_iterator<It> &a,
                                     const reverse_iterator<U> &b) {
  return a.base() == b.base();
}
#if __cplusplus < 202002L
template <class It, class U>
_GLIBCXX17_CONSTEXPR bool operator!=(const reverse_iterator<It> &a,
                                     const reverse_iterator<U> &b) {
  return a.base() != b.base();
}
#endif
template <class It, class U>
_GLIBCXX17_CONSTEXPR bool operator<(const reverse_iterator<It> &a,
                                    const reverse_iterator<U> &b) {
  return b.base() < a.base();
}
template <class It, class U>
_GLIBCXX17_CONSTEXPR bool operator>(const reverse_iterator<It> &a,
                                    const reverse_iterator<U> &b) {
  return a.base() < b.base();
}
template <class It, class U>
_GLIBCXX17_CONSTEXPR bool operator<=(const reverse_iterator<It> &a,
                                     const reverse_iterator<U> &b) {
  return !(a.base() < b.base());
}
template <class It, class U>
_GLIBCXX17_CONSTEXPR bool operator>=(const reverse_iterator<It> &a,
                                     const reverse_iterator<U> &b) {
  return !(b.base() < a.base());
}
#if __cplusplus >= 202002L
template <class It, three_way_comparable_with<It> U>
constexpr compare_three_way_result_t<It, U>
operator<=>(const reverse_iterator<It> &a, const reverse_iterator<U> &b) {
  return b.base() <=> a.base();
}
#endif
template <class It, class U>
_GLIBCXX17_CONSTEXPR auto operator-(const reverse_iterator<It> &a,
                                    const reverse_iterator<U> &b)
    -> decltype(b.base() - a.base()) {
  return b.base() - a.base();
}
#if __cplusplus >= 202002L
template <class It, class U>
  requires(!sized_sentinel_for<It, U>)
inline constexpr bool
    disable_sized_sentinel_for<reverse_iterator<It>, reverse_iterator<U>> =
        true;
#endif
template <class It>
reverse_iterator<It> operator+(typename reverse_iterator<It>::difference_type n,
                               const reverse_iterator<It> &it) {
  return it + n;
}
template <class It>
_GLIBCXX17_CONSTEXPR reverse_iterator<It> make_reverse_iterator(It it) {
  return reverse_iterator<It>(it);
}

#if __cplusplus >= 202002L
// [move.sentinel]
template <semiregular Sent> class move_sentinel {
public:
  constexpr move_sentinel() : last_() {}
  constexpr explicit move_sentinel(Sent last) : last_(std::move(last)) {}
  template <class S2>
    requires convertible_to<const S2 &, Sent>
  constexpr move_sentinel(const move_sentinel<S2> &other)
      : last_(other.base()) {}

  constexpr Sent base() const { return last_; }

private:
  Sent last_;
};

#endif

// [move.iterators]
template <class It>
class move_iterator
#if __cplusplus >= 202002L
    : public __detail::__move_iter_cat<It>
#endif
{
#if __cplusplus >= 202002L
  static auto __concept() {
    if constexpr (random_access_iterator<It>) {
      return random_access_iterator_tag{};
    } else if constexpr (bidirectional_iterator<It>) {
      return bidirectional_iterator_tag{};
    } else if constexpr (forward_iterator<It>) {
      return forward_iterator_tag{};
    } else {
      return input_iterator_tag{};
    }
  }
#else
  typedef typename iterator_traits<It>::reference __base_reference;
#endif

public:
  typedef It iterator_type;
  typedef It pointer;
#if __cplusplus >= 202002L
  typedef decltype(__concept()) iterator_concept;
  typedef iter_value_t<It> value_type;
  typedef iter_difference_t<It> difference_type;
  typedef iter_rvalue_reference_t<It> reference;
#else
  typedef typename iterator_traits<It>::iterator_category iterator_category;
  typedef typename iterator_traits<It>::value_type value_type;
  typedef typename iterator_traits<It>::difference_type difference_type;
  typedef
      typename conditional<is_reference<__base_reference>::value,
                           typename remove_reference<__base_reference>::type &&,
                           __base_reference>::type reference;
#endif

  constexpr move_iterator() : base_() {}
  constexpr explicit move_iterator(It base) : base_(std::move(base)) {}
  template <class U,
            typename enable_if<!is_same<U, It>::value &&
                                   is_convertible<const U &, It>::value,
                               int>::type = 0>
  constexpr move_iterator(const move_iterator<U> &other)
      : base_(other.base()) {}
  template <class U,
            typename enable_if<!is_same<U, It>::value &&
                                   is_assignable<It &, const U &>::value,
                               int>::type = 0>
  _GLIBCXX17_CONSTEXPR move_iterator &operator=(const move_iterator<U> &other) {
    base_ = other.base();
    return *this;
  }

#if __cplusplus >= 202002L
  constexpr const It &base() const & noexcept { return base_; }
  constexpr It base() && { return std::move(base_); }
  constexpr reference operator*() const { return ranges::iter_move(base_); }
  constexpr reference operator[](difference_type n) const {
    return ranges::iter_move(base_ + n);
  }
#else
  _GLIBCXX17_CONSTEXPR It base() const { return base_; }
  _GLIBCXX17_CONSTEXPR reference operator*() const {
    return static_cast<reference>(*base_);
  }
  _GLIBCXX17_CONSTEXPR reference operator[](difference_type n) const {
    return static_cast<reference>(base_[n]);
  }
#endif
  _GLIBCXX17_CONSTEXPR pointer operator->() const { return base_; }

  _GLIBCXX17_CONSTEXPR move_iterator &operator++() {
    ++base_;
    return *this;
  }
#if __cplusplus >= 202002L
  constexpr void operator++(int)
    requires(!forward_iterator<It>)
  {
    ++base_;
  }
  constexpr move_iterator operator++(int)
    requires forward_iterator<It>
  {
#else
  _GLIBCXX17_CONSTEXPR move_iterator operator++(int) {
#endif
    move_iterator old = *this;
    ++base_;
    return old;
  }
  _GLIBCXX17_CONSTEXPR move_iterator &operator--() {
    --base_;
    return *this;
  }
  _GLIBCXX17_CONSTEXPR move_iterator operator--(int) {
    move_iterator old = *this;
    --base_;
    return old;
  }
  _GLIBCXX17_CONSTEXPR move_iterator operator+(difference_type n) const {
    return move_iterator(base_ + n);
  }
  _GLIBCXX17_CONSTEXPR move_iterator operator-(difference_type n) const {
    return move_iterator(base_ - n);
  }
  _GLIBCXX17_CONSTEXPR move_iterator &operator+=(difference_type n) {
    base_ += n;
    return *this;
  }
  _GLIBCXX17_CONSTEXPR move_iterator &operator-=(difference_type n) {
    base_ -= n;
    return *this;
  }

#if __cplusplus >= 202002L
  template <sentinel_for<It> Sent>
  friend constexpr bool operator==(const move_iterator &a,
                                   const move_sentinel<Sent> &b) {
    return a.base() == b.base();
  }
  template <sized_sentinel_for<It> Sent>
  friend constexpr iter_difference_t<It> operator-(const move_sentinel<Sent> &a,
                                                   const move_iterator &b) {
    return a.base() - b.base();
  }
  template <sized_sentinel_for<It> Sent>
  friend constexpr iter_difference_t<It>
  operator-(const move_iterator &a, const move_sentinel<Sent> &b) {
    return a.base() - b.base();
  }
  friend constexpr iter_rvalue_reference_t<It>
  iter_move(const move_iterator &it) {
    return ranges::iter_move(it.base_);
  }
  template <indirectly_swappable<It> U>
  friend constexpr void iter_swap(const move_iterator &a,
                                  const move_iterator<U> &b) {
    ranges::iter_swap(a.base(), b.base());
  }
#endif

private:
  It base_;
};

template <class It, class U>
_GLIBCXX17_CONSTEXPR bool operator==(const move_iterator<It> &a,
                                     const move_iterator<U> &b) {
  return a.base() == b.base();
}
#if __cplusplus >= 202002L
template <class It, three_way_comparable_with<It> U>
constexpr compare_three_way_result_t<It, U>
operator<=>(const move_iterator<It> &a, const move_iterator<U> &b) {
  return a.base() <=> b.base();
}
#else
template <class It, class U>
_GLIBCXX17_CONSTEXPR bool operator!=(const move_iterator<It> &a,
                                     const move_iterator<U> &b) {
  return !(a.base() == b.base());
}
#endif
template <class It, class U>
_GLIBCXX17_CONSTEXPR bool operator<(const move_iterator<It> &a,
                                    const move_iterator<U> &b) {
  return a.base() < b.base();
}
template <class It, class U>
_GLIBCXX17_CONSTEXPR bool operator>(const move_iterator<It> &a,
                                    const move_iterator<U> &b) {
  return b.base() < a.base();
}
template <class It, class U>
_GLIBCXX17_CONSTEXPR bool operator<=(const move_iterator<It> &a,
                                     const move_iterator<U> &b) {
  return !(b.base() < a.base());
}
template <class It, class U>
_GLIBCXX17_CONSTEXPR bool operator>=(const move_iterator<It> &a,
                                     const move_iterator<U> &b) {
  return !(a.base() < b.base());
}
template <class It, class U>
_GLIBCXX17_CONSTEXPR auto operator-(const move_iterator<It> &a,
                                    const move_iterator<U> &b)
    -> decltype(a.base() - b.base()) {
  return a.base() - b.base();
}
#if __cplusplus >= 202002L
template <class It, class U>
  requires(!sized_sentinel_for<It, U>)
inline constexpr bool
    disable_sized_sentinel_for<move_iterator<It>, move_iterator<U>> = true;
#endif
template <class It>
_GLIBCXX17_CONSTEXPR move_iterator<It>
operator+(typename move_iterator<It>::difference_type n,
          const move_iterator<It> &it) {
  return it + n;
}
template <class It>
_GLIBCXX17_CONSTEXPR move_iterator<It> make_move_iterator(It it) {
  return move_iterator<It>(std::move(it));
}

#if __cplusplus >= 202002L
// [iterators.common], with an iterator and a sentinel instead of a union.
template <input_or_output_iterator It, sentinel_for<It> Sent>
  requires(!same_as<It, Sent>) && copyable<It>
class common_iterator {
public:
  class __arrow_proxy {
  public:
    constexpr __arrow_proxy(iter_reference_t<It> &&x) : keep_(std::move(x)) {}
    constexpr const iter_value_t<It> *operator->() const {
      return std::addressof(keep_);
    }

  private:
    iter_value_t<It> keep_;
  };

  constexpr common_iterator()
    requires default_initializable<It>
  = default;
  constexpr common_iterator(It it) : it_(std::move(it)) {}
  constexpr common_iterator(Sent sent)
      : sent_(std::move(sent)), at_end_(true) {}
  template <class It2, class Sent2>
    requires convertible_to<const It2 &, It> &&
                 convertible_to<const Sent2 &, Sent>
  constexpr common_iterator(const common_iterator<It2, Sent2> &x)
      : it_(x.it_), sent_(x.sent_), at_end_(x.at_end_) {}

  constexpr decltype(auto) operator*() { return *it_; }
  constexpr decltype(auto) operator*() const
    requires __detail::__dereferenceable<const It>
  {
    return *it_;
  }
  constexpr auto operator->() const
    requires __detail::__common_iter_has_arrow<It>
  {
    if constexpr (is_pointer_v<It> || requires { it_.operator->(); }) {
      return it_;
    } else if constexpr (is_reference_v<iter_reference_t<It>>) {
      auto &&value = *it_;
      return std::addressof(value);
    } else {
      return __arrow_proxy(*it_);
    }
  }

  constexpr common_iterator &operator++() {
    ++it_;
    return *this;
  }
  constexpr decltype(auto) operator++(int) {
    if constexpr (forward_iterator<It>) {
      common_iterator old = *this;
      ++it_;
      return old;
    } else {
      return it_++;
    }
  }

  template <class It2, sentinel_for<It> Sent2>
    requires sentinel_for<Sent, It2>
  friend constexpr bool operator==(const common_iterator &x,
                                   const common_iterator<It2, Sent2> &y) {
    if (x.at_end_ != y.at_end_) {
      return x.at_end_ ? y.it_ == x.sent_ : x.it_ == y.sent_;
    }
    if constexpr (equality_comparable_with<It, It2>) {
      return x.at_end_ || x.it_ == y.it_;
    } else {
      return true;
    }
  }

  template <sized_sentinel_for<It> It2, sized_sentinel_for<It> Sent2>
    requires sized_sentinel_for<Sent, It2>
  friend constexpr iter_difference_t<It2>
  operator-(const common_iterator &x, const common_iterator<It2, Sent2> &y) {
    if (x.at_end_) {
      return y.at_end_ ? 0 : x.sent_ - y.it_;
    }
    return y.at_end_ ? x.it_ - y.sent_ : x.it_ - y.it_;
  }

  friend constexpr iter_rvalue_reference_t<It>
  iter_move(const common_iterator &it)
    requires input_iterator<It>
  {
    return ranges::iter_move(it.it_);
  }
  template <indirectly_swappable<It> It2, class Sent2>
  friend constexpr void iter_swap(const common_iterator &x,
                                  const common_iterator<It2, Sent2> &y) {
    ranges::iter_swap(x.it_, y.it_);
  }

private:
  template <input_or_output_iterator It2, sentinel_for<It2> Sent2>
    requires(!same_as<It2, Sent2>) && copyable<It2>
  friend class common_iterator;

  It it_ = It();
  Sent sent_ = Sent();
  bool at_end_ = false;
};

template <class It, class Sent>
struct incrementable_traits<common_iterator<It, Sent>> {
  using difference_type = iter_difference_t<It>;
};

template <class It, class Sent> struct __cpp2rust_common_pointer {
  using type = void;
};
template <class It, class Sent>
  requires __detail::__common_iter_has_arrow<It>
struct __cpp2rust_common_pointer<It, Sent> {
  using type =
      decltype(std::declval<const common_iterator<It, Sent> &>().operator->());
};
template <class It> struct __cpp2rust_common_category {
  using type = input_iterator_tag;
};
template <class It>
  requires derived_from<typename iterator_traits<It>::iterator_category,
                        forward_iterator_tag>
struct __cpp2rust_common_category<It> {
  using type = forward_iterator_tag;
};

template <input_iterator It, class Sent>
struct iterator_traits<common_iterator<It, Sent>> {
  using iterator_concept =
      conditional_t<forward_iterator<It>, forward_iterator_tag,
                    input_iterator_tag>;
  using iterator_category = typename __cpp2rust_common_category<It>::type;
  using value_type = iter_value_t<It>;
  using difference_type = iter_difference_t<It>;
  using pointer = typename __cpp2rust_common_pointer<It, Sent>::type;
  using reference = iter_reference_t<It>;
};
#endif
} // namespace std

#endif
