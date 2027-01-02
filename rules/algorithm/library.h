// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Definitions of the standard algorithms that have no translation rule. A call
// to std::f is redirected to the f below with the same template parameters and
// type, which is translated as the code of the program is. Hence, each has the
// template parameters and the signature that the standard gives it. They call
// each other with cpp2rust_library::, as an unqualified call would also find
// the functions of std, and functions with translation rules with std::.
//
// This file is not compiled on its own, but in the namespace cpp2rust_library,
// after its #include lines.
#include <algorithm>
#include <cstdint>
#include <cstdlib>
#include <iterator>
#include <limits>
#include <memory>
#include <new>
#include <numeric>

// [pairs.spec], of an array or a function, that decays, or of a constant.
template <class T1, class T2>
std::pair<typename std::decay<T1>::type, typename std::decay<T2>::type>
make_pair(T1 &&x, T2 &&y) {
  typedef typename std::decay<T1>::type D1;
  typedef typename std::decay<T2>::type D2;
  if constexpr (std::is_same<
                    D1, typename std::remove_cv<typename std::remove_reference<
                            T1>::type>::type>::value &&
                std::is_same<
                    D2, typename std::remove_cv<typename std::remove_reference<
                            T2>::type>::type>::value) {
    return std::pair<D1, D2>(std::forward<T1>(x), std::forward<T2>(y));
  } else if constexpr (std::is_same<D1, typename std::remove_cv<
                                            typename std::remove_reference<
                                                T1>::type>::type>::value) {
    D2 second = y;
    return std::pair<D1, D2>(std::forward<T1>(x), second);
  } else if constexpr (std::is_same<D2, typename std::remove_cv<
                                            typename std::remove_reference<
                                                T2>::type>::type>::value) {
    D1 first = x;
    return std::pair<D1, D2>(first, std::forward<T2>(y));
  } else {
    D1 first = x;
    D2 second = y;
    return std::pair<D1, D2>(first, second);
  }
}

// [func.invoke].
template <class F, class... Args>
typename std::__invoke_result<F, Args...>::type invoke(F &&f, Args &&...args) {
  return std::__invoke(std::forward<F>(f), std::forward<Args>(args)...);
}

// [iterator.operations]
template <class It, class Distance>
void advance_by(It &it, Distance n, std::input_iterator_tag) {
  for (; n > 0; --n) {
    ++it;
  }
}

template <class It, class Distance>
void advance_by(It &it, Distance n, std::bidirectional_iterator_tag) {
  for (; n > 0; --n) {
    ++it;
  }
  for (; n < 0; ++n) {
    --it;
  }
}

template <class It, class Distance>
void advance_by(It &it, Distance n, std::random_access_iterator_tag) {
  it += n;
}

template <class It, class Distance> void advance(It &it, Distance n) {
  cpp2rust_library::advance_by(
      it, n, typename std::iterator_traits<It>::iterator_category());
}

template <class It>
typename std::iterator_traits<It>::difference_type
distance_between(It first, It last, std::input_iterator_tag) {
  typename std::iterator_traits<It>::difference_type n = 0;
  for (; first != last; ++first) {
    ++n;
  }
  return n;
}

template <class It>
typename std::iterator_traits<It>::difference_type
distance_between(It first, It last, std::random_access_iterator_tag) {
  return last - first;
}

template <class It>
typename std::iterator_traits<It>::difference_type distance(It first, It last) {
  return cpp2rust_library::distance_between(
      first, last, typename std::iterator_traits<It>::iterator_category());
}

template <class It>
It next(It it, typename std::iterator_traits<It>::difference_type n) {
  cpp2rust_library::advance(it, n);
  return it;
}

template <class It>
It prev(It it, typename std::iterator_traits<It>::difference_type n) {
  cpp2rust_library::advance(it, -n);
  return it;
}

// [alg.all.of], [alg.any.of], [alg.none.of]
template <class It, class Pred> bool all_of(It first, It last, Pred pred) {
  for (; first != last; ++first) {
    if (!pred(*first)) {
      return false;
    }
  }
  return true;
}

template <class It, class Pred> bool any_of(It first, It last, Pred pred) {
  for (; first != last; ++first) {
    if (pred(*first)) {
      return true;
    }
  }
  return false;
}

template <class It, class Pred> bool none_of(It first, It last, Pred pred) {
  for (; first != last; ++first) {
    if (pred(*first)) {
      return false;
    }
  }
  return true;
}

// [alg.foreach]
template <class It, class Function>
Function for_each(It first, It last, Function f) {
  for (; first != last; ++first) {
    f(*first);
  }
  return f;
}

template <class It, class Size, class Function>
It for_each_n(It first, Size n, Function f) {
  for (Size i = 0; i < n; ++i) {
    f(*first);
    ++first;
  }
  return first;
}

// [alg.find]
// That of a value of the type of the elements has a translation rule.
template <class It, class T>
typename std::enable_if<
    !std::is_same<typename std::iterator_traits<It>::value_type, T>::value ||
        std::is_arithmetic<typename std::iterator_traits<It>::reference>::value,
    It>::type
find(It first, It last, const T &value) {
  while (first != last && !(*first == value)) {
    ++first;
  }
  return first;
}

template <class It, class Pred> It find_if(It first, It last, Pred pred) {
  while (first != last && !pred(*first)) {
    ++first;
  }
  return first;
}

template <class It, class Pred> It find_if_not(It first, It last, Pred pred) {
  while (first != last && pred(*first)) {
    ++first;
  }
  return first;
}

// [alg.find.first.of]
template <class It1, class It2>
It1 find_first_of(It1 first1, It1 last1, It2 first2, It2 last2) {
  for (; first1 != last1; ++first1) {
    for (It2 it = first2; it != last2; ++it) {
      if (*first1 == *it) {
        return first1;
      }
    }
  }
  return last1;
}

template <class It1, class It2, class Pred>
It1 find_first_of(It1 first1, It1 last1, It2 first2, It2 last2, Pred pred) {
  for (; first1 != last1; ++first1) {
    for (It2 it = first2; it != last2; ++it) {
      if (pred(*first1, *it)) {
        return first1;
      }
    }
  }
  return last1;
}

// [alg.adjacent.find]
template <class It> It adjacent_find(It first, It last) {
  if (first == last) {
    return last;
  }
  It next = first;
  ++next;
  while (next != last) {
    if (*first == *next) {
      return first;
    }
    ++first;
    ++next;
  }
  return last;
}

template <class It, class Pred> It adjacent_find(It first, It last, Pred pred) {
  if (first == last) {
    return last;
  }
  It next = first;
  ++next;
  while (next != last) {
    if (pred(*first, *next)) {
      return first;
    }
    ++first;
    ++next;
  }
  return last;
}

// [alg.count]
template <class It, class T>
typename std::iterator_traits<It>::difference_type count(It first, It last,
                                                         const T &value) {
  typename std::iterator_traits<It>::difference_type n = 0;
  for (; first != last; ++first) {
    if (*first == value) {
      ++n;
    }
  }
  return n;
}

template <class It, class Pred>
typename std::iterator_traits<It>::difference_type count_if(It first, It last,
                                                            Pred pred) {
  typename std::iterator_traits<It>::difference_type n = 0;
  for (; first != last; ++first) {
    if (pred(*first)) {
      ++n;
    }
  }
  return n;
}

// [alg.mismatch]
template <class It1, class It2>
std::pair<It1, It2> mismatch(It1 first1, It1 last1, It2 first2) {
  while (first1 != last1 && *first1 == *first2) {
    ++first1;
    ++first2;
  }
  return std::pair<It1, It2>(first1, first2);
}

template <class It1, class It2, class Pred>
std::pair<It1, It2> mismatch(It1 first1, It1 last1, It2 first2, Pred pred) {
  while (first1 != last1 && pred(*first1, *first2)) {
    ++first1;
    ++first2;
  }
  return std::pair<It1, It2>(first1, first2);
}

template <class It1, class It2>
std::pair<It1, It2> mismatch(It1 first1, It1 last1, It2 first2, It2 last2) {
  while (first1 != last1 && first2 != last2 && *first1 == *first2) {
    ++first1;
    ++first2;
  }
  return std::pair<It1, It2>(first1, first2);
}

template <class It1, class It2, class Pred>
std::pair<It1, It2> mismatch(It1 first1, It1 last1, It2 first2, It2 last2,
                             Pred pred) {
  while (first1 != last1 && first2 != last2 && pred(*first1, *first2)) {
    ++first1;
    ++first2;
  }
  return std::pair<It1, It2>(first1, first2);
}

// [alg.equal]
template <class It1, class It2> bool equal(It1 first1, It1 last1, It2 first2) {
  for (; first1 != last1; ++first1) {
    if (!(*first1 == *first2)) {
      return false;
    }
    ++first2;
  }
  return true;
}

template <class It1, class It2, class Pred>
bool equal(It1 first1, It1 last1, It2 first2, Pred pred) {
  for (; first1 != last1; ++first1) {
    if (!pred(*first1, *first2)) {
      return false;
    }
    ++first2;
  }
  return true;
}

template <class It1, class It2>
bool equal(It1 first1, It1 last1, It2 first2, It2 last2) {
  while (first1 != last1 && first2 != last2) {
    if (!(*first1 == *first2)) {
      return false;
    }
    ++first1;
    ++first2;
  }
  return first1 == last1 && first2 == last2;
}

template <class It1, class It2, class Pred>
bool equal(It1 first1, It1 last1, It2 first2, It2 last2, Pred pred) {
  while (first1 != last1 && first2 != last2) {
    if (!pred(*first1, *first2)) {
      return false;
    }
    ++first1;
    ++first2;
  }
  return first1 == last1 && first2 == last2;
}

// [alg.is.permutation]
template <class It1, class It2>
bool is_permutation(It1 first1, It1 last1, It2 first2) {
  It2 last2 = first2;
  for (It1 it = first1; it != last1; ++it) {
    ++last2;
  }
  for (It1 it = first1; it != last1; ++it) {
    long difference = 0;
    for (It1 other = first1; other != last1; ++other) {
      if (*other == *it) {
        ++difference;
      }
    }
    for (It2 other = first2; other != last2; ++other) {
      if (*other == *it) {
        --difference;
      }
    }
    if (difference != 0) {
      return false;
    }
  }
  return true;
}

template <class It1, class It2>
bool is_permutation(It1 first1, It1 last1, It2 first2, It2 last2) {
  long difference = 0;
  for (It1 it = first1; it != last1; ++it) {
    ++difference;
  }
  for (It2 it = first2; it != last2; ++it) {
    --difference;
  }
  if (difference != 0) {
    return false;
  }
  for (It1 it = first1; it != last1; ++it) {
    for (It1 other = first1; other != last1; ++other) {
      if (*other == *it) {
        ++difference;
      }
    }
    for (It2 other = first2; other != last2; ++other) {
      if (*other == *it) {
        --difference;
      }
    }
    if (difference != 0) {
      return false;
    }
  }
  return true;
}

template <class It1, class It2, class Pred>
bool is_permutation(It1 first1, It1 last1, It2 first2, Pred pred) {
  It2 last2 = first2;
  for (It1 it = first1; it != last1; ++it) {
    ++last2;
  }
  long difference = 0;
  for (It1 it = first1; it != last1; ++it) {
    for (It1 other = first1; other != last1; ++other) {
      if (pred(*other, *it)) {
        ++difference;
      }
    }
    for (It2 other = first2; other != last2; ++other) {
      if (pred(*other, *it)) {
        --difference;
      }
    }
    if (difference != 0) {
      return false;
    }
  }
  return true;
}

template <class It1, class It2, class Pred>
bool is_permutation(It1 first1, It1 last1, It2 first2, It2 last2, Pred pred) {
  long difference = 0;
  for (It1 it = first1; it != last1; ++it) {
    ++difference;
  }
  for (It2 it = first2; it != last2; ++it) {
    --difference;
  }
  if (difference != 0) {
    return false;
  }
  for (It1 it = first1; it != last1; ++it) {
    for (It1 other = first1; other != last1; ++other) {
      if (pred(*other, *it)) {
        ++difference;
      }
    }
    for (It2 other = first2; other != last2; ++other) {
      if (pred(*other, *it)) {
        --difference;
      }
    }
    if (difference != 0) {
      return false;
    }
  }
  return true;
}

// [alg.search]
template <class It1, class It2>
It1 search(It1 first, It1 last, It2 s_first, It2 s_last) {
  for (;; ++first) {
    It1 it = first;
    for (It2 s_it = s_first;; ++s_it) {
      if (s_it == s_last) {
        return first;
      }
      if (it == last) {
        return last;
      }
      if (!(*it == *s_it)) {
        break;
      }
      ++it;
    }
  }
}

template <class It1, class It2, class Pred>
It1 search(It1 first, It1 last, It2 s_first, It2 s_last, Pred pred) {
  for (;; ++first) {
    It1 it = first;
    for (It2 s_it = s_first;; ++s_it) {
      if (s_it == s_last) {
        return first;
      }
      if (it == last) {
        return last;
      }
      if (!pred(*it, *s_it)) {
        break;
      }
      ++it;
    }
  }
}

template <class It, class Size, class T>
It search_n(It first, It last, Size n, const T &value) {
  if (n <= 0) {
    return first;
  }
  while (first != last) {
    if (!(*first == value)) {
      ++first;
      continue;
    }
    It start = first;
    Size found = 0;
    while (first != last && *first == value) {
      ++found;
      if (found == n) {
        return start;
      }
      ++first;
    }
  }
  return last;
}

template <class It1, class It2>
It1 find_end(It1 first, It1 last, It2 s_first, It2 s_last) {
  if (s_first == s_last) {
    return last;
  }
  It1 result = last;
  for (;;) {
    It1 found = cpp2rust_library::search(first, last, s_first, s_last);
    if (found == last) {
      return result;
    }
    result = found;
    first = found;
    ++first;
  }
}

template <class It1, class It2, class Pred>
It1 find_end(It1 first, It1 last, It2 s_first, It2 s_last, Pred pred) {
  if (s_first == s_last) {
    return last;
  }
  It1 result = last;
  for (;;) {
    It1 found = cpp2rust_library::search(first, last, s_first, s_last, pred);
    if (found == last) {
      return result;
    }
    result = found;
    first = found;
    ++first;
  }
}

template <class It, class Searcher>
It search(It first, It last, const Searcher &searcher) {
  return searcher(first, last).first;
}

// [alg.copy], [alg.move]
// Those between elements of the same type have a translation rule, unless an
// iterator gives values instead of references. An output iterator has none.
template <class It, class Out>
typename std::enable_if<
    !std::is_same<typename std::iterator_traits<It>::value_type,
                  typename std::iterator_traits<Out>::value_type>::value ||
        std::is_arithmetic<typename std::iterator_traits<It>::reference>::value,
    Out>::type
copy(It first, It last, Out out) {
  for (; first != last; ++first) {
    *out = *first;
    ++out;
  }
  return out;
}

template <class It, class Out, class Pred>
Out copy_if(It first, It last, Out out, Pred pred) {
  for (; first != last; ++first) {
    if (pred(*first)) {
      *out = *first;
      ++out;
    }
  }
  return out;
}

// Not in the standard: whether It is a std::istreambuf_iterator.
template <class It> struct is_streambuf_iterator {
  static const bool value = false;
};
template <class CharT, class Traits>
struct is_streambuf_iterator<std::istreambuf_iterator<CharT, Traits>> {
  static const bool value = true;
};

template <class It, class Size, class Out>
Out copy_n(It first, Size n, Out out) {
  long long count = static_cast<long long>(n);
  if (count <= 0) {
    return out;
  }
  // A std::istream_iterator reads the next element when it is incremented. As
  // libstdc++ does, the characters of a buffer are all consumed.
  for (;;) {
    *out = *first;
    ++out;
    if (--count == 0) {
      if constexpr (is_streambuf_iterator<It>::value) {
        ++first;
      }
      return out;
    }
    ++first;
  }
}

template <class It1, class It2>
It2 copy_backward(It1 first, It1 last, It2 out) {
  while (first != last) {
    *--out = *--last;
  }
  return out;
}

template <class It, class Out> Out move(It first, It last, Out out) {
  for (; first != last; ++first) {
    *out = std::move(*first);
    ++out;
  }
  return out;
}

template <class It1, class It2>
It2 move_backward(It1 first, It1 last, It2 out) {
  while (first != last) {
    *--out = std::move(*--last);
  }
  return out;
}

// [alg.swap]
template <class It1, class It2> void iter_swap(It1 a, It2 b) {
  using std::swap;
  swap(*a, *b);
}

template <class It1, class It2>
It2 swap_ranges(It1 first1, It1 last1, It2 first2) {
  for (; first1 != last1; ++first1) {
    std::iter_swap(first1, first2);
    ++first2;
  }
  return first2;
}

// [alg.transform]
template <class It, class Out, class Op>
Out transform(It first, It last, Out out, Op op) {
  for (; first != last; ++first) {
    *out = op(*first);
    ++out;
  }
  return out;
}

template <class It1, class It2, class Out, class Op>
Out transform(It1 first1, It1 last1, It2 first2, Out out, Op op) {
  for (; first1 != last1; ++first1) {
    *out = op(*first1, *first2);
    ++first2;
    ++out;
  }
  return out;
}

// [alg.replace]
template <class It, class T>
void replace(It first, It last, const T &old_value, const T &new_value) {
  for (; first != last; ++first) {
    if (*first == old_value) {
      *first = new_value;
    }
  }
}

template <class It, class Pred, class T>
void replace_if(It first, It last, Pred pred, const T &new_value) {
  for (; first != last; ++first) {
    if (pred(*first)) {
      *first = new_value;
    }
  }
}

template <class It, class Out, class T>
Out replace_copy(It first, It last, Out out, const T &old_value,
                 const T &new_value) {
  for (; first != last; ++first) {
    if (*first == old_value) {
      *out = new_value;
    } else {
      *out = *first;
    }
    ++out;
  }
  return out;
}

template <class It, class Out, class Pred, class T>
Out replace_copy_if(It first, It last, Out out, Pred pred, const T &new_value) {
  for (; first != last; ++first) {
    if (pred(*first)) {
      *out = new_value;
    } else {
      *out = *first;
    }
    ++out;
  }
  return out;
}

// [alg.fill], [alg.generate]
// That with a value of the type of the elements has a translation rule.
template <class It, class T>
typename std::enable_if<!std::is_same<
    typename std::iterator_traits<It>::value_type, T>::value>::type
fill(It first, It last, const T &value) {
  for (; first != last; ++first) {
    *first = value;
  }
}

template <class Out, class Size, class T>
Out fill_n(Out first, Size n, const T &value) {
  for (long long i = static_cast<long long>(n); i > 0; --i) {
    *first = value;
    ++first;
  }
  return first;
}

template <class It, class Generator>
void generate(It first, It last, Generator gen) {
  for (; first != last; ++first) {
    *first = gen();
  }
}

template <class Out, class Size, class Generator>
Out generate_n(Out first, Size n, Generator gen) {
  for (long long i = static_cast<long long>(n); i > 0; --i) {
    *first = gen();
    ++first;
  }
  return first;
}

// [alg.remove]
template <class It, class T> It remove(It first, It last, const T &value) {
  while (first != last && !(*first == value)) {
    ++first;
  }
  if (first == last) {
    return first;
  }
  It out = first;
  for (++first; first != last; ++first) {
    if (!(*first == value)) {
      *out = std::move(*first);
      ++out;
    }
  }
  return out;
}

template <class It, class Pred> It remove_if(It first, It last, Pred pred) {
  while (first != last && !pred(*first)) {
    ++first;
  }
  if (first == last) {
    return first;
  }
  It out = first;
  for (++first; first != last; ++first) {
    if (!pred(*first)) {
      *out = std::move(*first);
      ++out;
    }
  }
  return out;
}

template <class It, class Out, class T>
Out remove_copy(It first, It last, Out out, const T &value) {
  for (; first != last; ++first) {
    if (!(*first == value)) {
      *out = *first;
      ++out;
    }
  }
  return out;
}

template <class It, class Out, class Pred>
Out remove_copy_if(It first, It last, Out out, Pred pred) {
  for (; first != last; ++first) {
    if (!pred(*first)) {
      *out = *first;
      ++out;
    }
  }
  return out;
}

// [alg.unique]
template <class It, class Pred> It unique(It first, It last, Pred pred) {
  if (first == last) {
    return last;
  }
  It out = first;
  for (++first; first != last; ++first) {
    if (!pred(*out, *first)) {
      ++out;
      if (out != first) {
        *out = std::move(*first);
      }
    }
  }
  ++out;
  return out;
}

// The elements of an input iterator are only there once.
template <class It, class Out, class Pred>
Out unique_copy_of(It first, It last, Out out, Pred pred,
                   std::input_iterator_tag) {
  typename std::iterator_traits<It>::value_type value = *first;
  *out = value;
  ++out;
  for (++first; first != last; ++first) {
    if (!pred(value, *first)) {
      value = *first;
      *out = value;
      ++out;
    }
  }
  return out;
}
template <class It, class Out, class Pred>
Out unique_copy_of(It first, It last, Out out, Pred pred,
                   std::forward_iterator_tag) {
  It kept = first;
  *out = *first;
  ++out;
  for (++first; first != last; ++first) {
    if (!pred(*kept, *first)) {
      kept = first;
      *out = *first;
      ++out;
    }
  }
  return out;
}
struct equal_elements {
  template <class T, class U> bool operator()(T &&a, U &&b) const {
    return std::forward<T>(a) == std::forward<U>(b);
  }
};
template <class It, class Out, class Pred>
Out unique_copy(It first, It last, Out out, Pred pred) {
  if (first == last) {
    return out;
  }
  return cpp2rust_library::unique_copy_of(
      first, last, out, pred,
      typename std::iterator_traits<It>::iterator_category());
}
template <class It, class Out> Out unique_copy(It first, It last, Out out) {
  return cpp2rust_library::unique_copy(first, last, out, equal_elements());
}

// [alg.reverse], [alg.rotate]
template <class It> void reverse(It first, It last) {
  while (first != last) {
    --last;
    if (first == last) {
      return;
    }
    std::iter_swap(first, last);
    ++first;
  }
}

template <class It, class Out> Out reverse_copy(It first, It last, Out out) {
  while (first != last) {
    --last;
    *out = *last;
    ++out;
  }
  return out;
}

template <class It> It rotate(It first, It middle, It last) {
  if (first == middle) {
    return last;
  }
  if (middle == last) {
    return first;
  }
  It write = first;
  It next_read = first;
  for (It read = middle; read != last; ++read) {
    if (write == next_read) {
      next_read = read;
    }
    std::iter_swap(write, read);
    ++write;
  }
  // What remains is rotated too, in a loop, as the ranges may be long.
  const It result = write;
  while (write != next_read) {
    const It next_middle = next_read;
    next_read = write;
    for (It read = next_middle; read != last; ++read) {
      if (write == next_read) {
        next_read = read;
      }
      std::iter_swap(write, read);
      ++write;
    }
  }
  return result;
}

template <class It, class Out>
Out rotate_copy(It first, It middle, It last, Out out) {
  for (It it = middle; it != last; ++it) {
    *out = *it;
    ++out;
  }
  for (; first != middle; ++first) {
    *out = *first;
    ++out;
  }
  return out;
}

// [alg.partitions]
template <class It, class Pred>
bool is_partitioned(It first, It last, Pred pred) {
  while (first != last && pred(*first)) {
    ++first;
  }
  if (first == last) {
    return true;
  }
  for (++first; first != last; ++first) {
    if (pred(*first)) {
      return false;
    }
  }
  return true;
}

template <class It, class Pred> It partition(It first, It last, Pred pred) {
  while (first != last && pred(*first)) {
    ++first;
  }
  if (first == last) {
    return first;
  }
  It it = first;
  for (++it; it != last; ++it) {
    if (pred(*it)) {
      std::iter_swap(first, it);
      ++first;
    }
  }
  return first;
}

// Partitions the halves, and swaps what is between the partition points.
template <class It, class Pred, class Distance>
It partition_halves(It first, It last, Pred &pred, Distance n) {
  if (n == 1) {
    return pred(*first) ? last : first;
  }
  It middle = first;
  std::advance(middle, n / 2);
  It begin = cpp2rust_library::partition_halves(first, middle, pred, n / 2);
  It end = cpp2rust_library::partition_halves(middle, last, pred, n - n / 2);
  return cpp2rust_library::rotate(begin, middle, end);
}

template <class It, class Pred>
It stable_partition(It first, It last, Pred pred) {
  if (first == last) {
    return first;
  }
  return cpp2rust_library::partition_halves(
      first, last, pred, cpp2rust_library::distance(first, last));
}

template <class It, class Out1, class Out2, class Pred>
std::pair<Out1, Out2> partition_copy(It first, It last, Out1 out_true,
                                     Out2 out_false, Pred pred) {
  for (; first != last; ++first) {
    if (pred(*first)) {
      *out_true = *first;
      ++out_true;
    } else {
      *out_false = *first;
      ++out_false;
    }
  }
  return std::pair<Out1, Out2>(out_true, out_false);
}

template <class It, class Pred>
It partition_point(It first, It last, Pred pred) {
  typename std::iterator_traits<It>::difference_type n =
      cpp2rust_library::distance(first, last);
  while (n > 0) {
    typename std::iterator_traits<It>::difference_type half = n / 2;
    It middle = first;
    cpp2rust_library::advance(middle, half);
    if (pred(*middle)) {
      ++middle;
      first = middle;
      n -= half + 1;
    } else {
      n = half;
    }
  }
  return first;
}

// [is.sorted]
template <class It> It is_sorted_until(It first, It last) {
  if (first == last) {
    return last;
  }
  It next = first;
  for (++next; next != last; ++next) {
    if (*next < *first) {
      return next;
    }
    first = next;
  }
  return last;
}

template <class It, class Compare>
It is_sorted_until(It first, It last, Compare comp) {
  if (first == last) {
    return last;
  }
  It next = first;
  for (++next; next != last; ++next) {
    if (comp(*next, *first)) {
      return next;
    }
    first = next;
  }
  return last;
}

template <class It> bool is_sorted(It first, It last) {
  return cpp2rust_library::is_sorted_until(first, last) == last;
}

template <class It, class Compare>
bool is_sorted(It first, It last, Compare comp) {
  return cpp2rust_library::is_sorted_until(first, last, comp) == last;
}

// [alg.binary.search]
template <class It, class T, class Compare>
It lower_bound(It first, It last, const T &value, Compare comp) {
  typename std::iterator_traits<It>::difference_type n =
      cpp2rust_library::distance(first, last);
  while (n > 0) {
    typename std::iterator_traits<It>::difference_type half = n / 2;
    It middle = first;
    cpp2rust_library::advance(middle, half);
    if (comp(*middle, value)) {
      ++middle;
      first = middle;
      n -= half + 1;
    } else {
      n = half;
    }
  }
  return first;
}

template <class It, class T> It lower_bound(It first, It last, const T &value) {
  typename std::iterator_traits<It>::difference_type n =
      cpp2rust_library::distance(first, last);
  while (n > 0) {
    typename std::iterator_traits<It>::difference_type half = n / 2;
    It middle = first;
    cpp2rust_library::advance(middle, half);
    if (*middle < value) {
      ++middle;
      first = middle;
      n -= half + 1;
    } else {
      n = half;
    }
  }
  return first;
}

template <class It, class T, class Compare>
It upper_bound(It first, It last, const T &value, Compare comp) {
  typename std::iterator_traits<It>::difference_type n =
      cpp2rust_library::distance(first, last);
  while (n > 0) {
    typename std::iterator_traits<It>::difference_type half = n / 2;
    It middle = first;
    cpp2rust_library::advance(middle, half);
    if (comp(value, *middle)) {
      n = half;
    } else {
      ++middle;
      first = middle;
      n -= half + 1;
    }
  }
  return first;
}

template <class It, class T> It upper_bound(It first, It last, const T &value) {
  typename std::iterator_traits<It>::difference_type n =
      cpp2rust_library::distance(first, last);
  while (n > 0) {
    typename std::iterator_traits<It>::difference_type half = n / 2;
    It middle = first;
    cpp2rust_library::advance(middle, half);
    if (value < *middle) {
      n = half;
    } else {
      ++middle;
      first = middle;
      n -= half + 1;
    }
  }
  return first;
}

template <class It, class T>
std::pair<It, It> equal_range(It first, It last, const T &value) {
  return std::pair<It, It>(cpp2rust_library::lower_bound(first, last, value),
                           cpp2rust_library::upper_bound(first, last, value));
}

template <class It, class T, class Compare>
std::pair<It, It> equal_range(It first, It last, const T &value, Compare comp) {
  return std::pair<It, It>(
      cpp2rust_library::lower_bound(first, last, value, comp),
      cpp2rust_library::upper_bound(first, last, value, comp));
}

template <class It, class T>
bool binary_search(It first, It last, const T &value) {
  It it = cpp2rust_library::lower_bound(first, last, value);
  return it != last && !(value < *it);
}

template <class It, class T, class Compare>
bool binary_search(It first, It last, const T &value, Compare comp) {
  It it = cpp2rust_library::lower_bound(first, last, value, comp);
  return it != last && !comp(value, *it);
}

// [alg.merge]
template <class It1, class It2, class Out>
Out merge(It1 first1, It1 last1, It2 first2, It2 last2, Out out) {
  while (first1 != last1 || first2 != last2) {
    if (first1 == last1 || (first2 != last2 && *first2 < *first1)) {
      *out = *first2;
      ++first2;
    } else {
      *out = *first1;
      ++first1;
    }
    ++out;
  }
  return out;
}

template <class It1, class It2, class Out, class Compare>
Out merge(It1 first1, It1 last1, It2 first2, It2 last2, Out out, Compare comp) {
  while (first1 != last1 || first2 != last2) {
    if (first1 == last1 || (first2 != last2 && comp(*first2, *first1))) {
      *out = *first2;
      ++first2;
    } else {
      *out = *first1;
      ++first1;
    }
    ++out;
  }
  return out;
}

// Merges n1 and n2 elements without a buffer: the halves of the larger range,
// and the elements of the other one that belong with them.
template <class It, class Distance, class Compare>
void merge_ranges(It first, It middle, It last, Distance n1, Distance n2,
                  Compare &comp) {
  if (n1 == 0 || n2 == 0) {
    return;
  }
  if (n1 + n2 == 2) {
    if (comp(*middle, *first)) {
      std::iter_swap(first, middle);
    }
    return;
  }
  It cut1 = first;
  It cut2 = middle;
  Distance half1 = 0;
  Distance half2 = 0;
  if (n1 > n2) {
    half1 = n1 / 2;
    std::advance(cut1, half1);
    for (Distance n = n2; n > 0;) {
      It it = cut2;
      std::advance(it, n / 2);
      if (comp(*it, *cut1)) {
        half2 += n / 2 + 1;
        cut2 = ++it;
        n -= n / 2 + 1;
      } else {
        n /= 2;
      }
    }
  } else {
    half2 = n2 / 2;
    std::advance(cut2, half2);
    for (Distance n = n1; n > 0;) {
      It it = cut1;
      std::advance(it, n / 2);
      if (!comp(*cut2, *it)) {
        half1 += n / 2 + 1;
        cut1 = ++it;
        n -= n / 2 + 1;
      } else {
        n /= 2;
      }
    }
  }
  It next = cpp2rust_library::rotate(cut1, middle, cut2);
  cpp2rust_library::merge_ranges(first, cut1, next, half1, half2, comp);
  cpp2rust_library::merge_ranges(next, cut2, last, n1 - half1, n2 - half2,
                                 comp);
}

struct LessElements {
  template <class T, class U> bool operator()(T &a, U &b) { return a < b; }
};

template <class It> void inplace_merge(It first, It middle, It last) {
  LessElements comp;
  cpp2rust_library::merge_ranges(first, middle, last,
                                 std::distance(first, middle),
                                 std::distance(middle, last), comp);
}

template <class It, class Compare>
void inplace_merge(It first, It middle, It last, Compare comp) {
  cpp2rust_library::merge_ranges(first, middle, last,
                                 std::distance(first, middle),
                                 std::distance(middle, last), comp);
}

// [alg.set.operations]
template <class It1, class It2>
bool includes(It1 first1, It1 last1, It2 first2, It2 last2) {
  for (; first2 != last2; ++first1) {
    if (first1 == last1 || *first2 < *first1) {
      return false;
    }
    if (!(*first1 < *first2)) {
      ++first2;
    }
  }
  return true;
}

template <class It1, class It2, class Compare>
bool includes(It1 first1, It1 last1, It2 first2, It2 last2, Compare comp) {
  for (; first2 != last2; ++first1) {
    if (first1 == last1 || comp(*first2, *first1)) {
      return false;
    }
    if (!(comp(*first1, *first2))) {
      ++first2;
    }
  }
  return true;
}

template <class It1, class It2, class Out>
Out set_union(It1 first1, It1 last1, It2 first2, It2 last2, Out out) {
  while (first1 != last1 || first2 != last2) {
    if (first1 == last1 || (first2 != last2 && *first2 < *first1)) {
      *out = *first2;
      ++first2;
    } else {
      if (first2 != last2 && !(*first1 < *first2)) {
        ++first2;
      }
      *out = *first1;
      ++first1;
    }
    ++out;
  }
  return out;
}

template <class It1, class It2, class Out, class Compare>
Out set_union(It1 first1, It1 last1, It2 first2, It2 last2, Out out,
              Compare comp) {
  while (first1 != last1 || first2 != last2) {
    if (first1 == last1 || (first2 != last2 && comp(*first2, *first1))) {
      *out = *first2;
      ++first2;
    } else {
      if (first2 != last2 && !(comp(*first1, *first2))) {
        ++first2;
      }
      *out = *first1;
      ++first1;
    }
    ++out;
  }
  return out;
}

template <class It1, class It2, class Out>
Out set_intersection(It1 first1, It1 last1, It2 first2, It2 last2, Out out) {
  while (first1 != last1 && first2 != last2) {
    if (*first1 < *first2) {
      ++first1;
    } else if (*first2 < *first1) {
      ++first2;
    } else {
      *out = *first1;
      ++out;
      ++first1;
      ++first2;
    }
  }
  return out;
}

template <class It1, class It2, class Out, class Compare>
Out set_intersection(It1 first1, It1 last1, It2 first2, It2 last2, Out out,
                     Compare comp) {
  while (first1 != last1 && first2 != last2) {
    if (comp(*first1, *first2)) {
      ++first1;
    } else if (comp(*first2, *first1)) {
      ++first2;
    } else {
      *out = *first1;
      ++out;
      ++first1;
      ++first2;
    }
  }
  return out;
}

template <class It1, class It2, class Out>
Out set_difference(It1 first1, It1 last1, It2 first2, It2 last2, Out out) {
  while (first1 != last1) {
    if (first2 == last2 || *first1 < *first2) {
      *out = *first1;
      ++out;
      ++first1;
    } else if (*first2 < *first1) {
      ++first2;
    } else {
      ++first1;
      ++first2;
    }
  }
  return out;
}

template <class It1, class It2, class Out, class Compare>
Out set_difference(It1 first1, It1 last1, It2 first2, It2 last2, Out out,
                   Compare comp) {
  while (first1 != last1) {
    if (first2 == last2 || comp(*first1, *first2)) {
      *out = *first1;
      ++out;
      ++first1;
    } else if (comp(*first2, *first1)) {
      ++first2;
    } else {
      ++first1;
      ++first2;
    }
  }
  return out;
}

template <class It1, class It2, class Out>
Out set_symmetric_difference(It1 first1, It1 last1, It2 first2, It2 last2,
                             Out out) {
  while (first1 != last1 || first2 != last2) {
    if (first2 == last2 || (first1 != last1 && *first1 < *first2)) {
      *out = *first1;
      ++out;
      ++first1;
    } else if (first1 == last1 || *first2 < *first1) {
      *out = *first2;
      ++out;
      ++first2;
    } else {
      ++first1;
      ++first2;
    }
  }
  return out;
}

template <class It1, class It2, class Out, class Compare>
Out set_symmetric_difference(It1 first1, It1 last1, It2 first2, It2 last2,
                             Out out, Compare comp) {
  while (first1 != last1 || first2 != last2) {
    if (first2 == last2 || (first1 != last1 && comp(*first1, *first2))) {
      *out = *first1;
      ++out;
      ++first1;
    } else if (first1 == last1 || comp(*first2, *first1)) {
      *out = *first2;
      ++out;
      ++first2;
    } else {
      ++first1;
      ++first2;
    }
  }
  return out;
}

// [alg.heap.operations]. The elements are moved as by libstdc++, whose order of
// equal elements a program may show.

// Not in the standard: moves `value` up from `hole`, at most to `top`.
template <class It, class Distance, class T, class Compare>
void heap_rise(It first, Distance hole, Distance top, T &value, Compare comp) {
  while (hole > top) {
    Distance parent = (hole - 1) / 2;
    if (!(comp(first[parent], value))) {
      break;
    }
    first[hole] = std::move(first[parent]);
    hole = parent;
  }
  first[hole] = std::move(value);
}

template <class It, class Distance, class T>
void heap_rise(It first, Distance hole, Distance top, T &value) {
  while (hole > top) {
    Distance parent = (hole - 1) / 2;
    if (!(first[parent] < value)) {
      break;
    }
    first[hole] = std::move(first[parent]);
    hole = parent;
  }
  first[hole] = std::move(value);
}

// Not in the standard: moves the hole down a heap of n, and `value` up from
// there.
template <class It, class Distance, class T, class Compare>
void heap_adjust(It first, Distance hole, Distance n, T &value, Compare comp) {
  Distance top = hole;
  Distance child = 2 * hole + 2;
  while (child < n) {
    if (comp(first[child], first[child - 1])) {
      --child;
    }
    first[hole] = std::move(first[child]);
    hole = child;
    child = 2 * hole + 2;
  }
  if (child == n) {
    first[hole] = std::move(first[child - 1]);
    hole = child - 1;
  }
  cpp2rust_library::heap_rise(first, hole, top, value, comp);
}

template <class It, class Distance, class T>
void heap_adjust(It first, Distance hole, Distance n, T &value) {
  Distance top = hole;
  Distance child = 2 * hole + 2;
  while (child < n) {
    if (first[child] < first[child - 1]) {
      --child;
    }
    first[hole] = std::move(first[child]);
    hole = child;
    child = 2 * hole + 2;
  }
  if (child == n) {
    first[hole] = std::move(first[child - 1]);
    hole = child - 1;
  }
  cpp2rust_library::heap_rise(first, hole, top, value);
}

template <class It, class Compare>
void push_heap(It first, It last, Compare comp) {
  typedef typename std::iterator_traits<It>::difference_type Distance;
  typedef typename std::iterator_traits<It>::value_type T;
  Distance n = last - first;
  if (n > 1) {
    T value = std::move(first[n - 1]);
    cpp2rust_library::heap_rise(first, n - 1, n - n, value, comp);
  }
}

template <class It> void push_heap(It first, It last) {
  typedef typename std::iterator_traits<It>::difference_type Distance;
  typedef typename std::iterator_traits<It>::value_type T;
  Distance n = last - first;
  if (n > 1) {
    T value = std::move(first[n - 1]);
    cpp2rust_library::heap_rise(first, n - 1, n - n, value);
  }
}

template <class It, class Compare>
void pop_heap(It first, It last, Compare comp) {
  typedef typename std::iterator_traits<It>::difference_type Distance;
  typedef typename std::iterator_traits<It>::value_type T;
  Distance n = last - first;
  if (n > 1) {
    T value = std::move(first[n - 1]);
    first[n - 1] = std::move(first[0]);
    cpp2rust_library::heap_adjust(first, n - n, n - 1, value, comp);
  }
}

template <class It> void pop_heap(It first, It last) {
  typedef typename std::iterator_traits<It>::difference_type Distance;
  typedef typename std::iterator_traits<It>::value_type T;
  Distance n = last - first;
  if (n > 1) {
    T value = std::move(first[n - 1]);
    first[n - 1] = std::move(first[0]);
    cpp2rust_library::heap_adjust(first, n - n, n - 1, value);
  }
}

template <class It, class Compare>
void make_heap(It first, It last, Compare comp) {
  typedef typename std::iterator_traits<It>::difference_type Distance;
  typedef typename std::iterator_traits<It>::value_type T;
  Distance n = last - first;
  for (Distance i = n / 2; i > 0;) {
    --i;
    T value = std::move(first[i]);
    cpp2rust_library::heap_adjust(first, i, n, value, comp);
  }
}

template <class It> void make_heap(It first, It last) {
  typedef typename std::iterator_traits<It>::difference_type Distance;
  typedef typename std::iterator_traits<It>::value_type T;
  Distance n = last - first;
  for (Distance i = n / 2; i > 0;) {
    --i;
    T value = std::move(first[i]);
    cpp2rust_library::heap_adjust(first, i, n, value);
  }
}

template <class It, class Compare>
void sort_heap(It first, It last, Compare comp) {
  for (; last - first > 1; --last) {
    cpp2rust_library::pop_heap(first, last, comp);
  }
}

template <class It> void sort_heap(It first, It last) {
  for (; last - first > 1; --last) {
    cpp2rust_library::pop_heap(first, last);
  }
}

template <class It> It is_heap_until(It first, It last) {
  typename std::iterator_traits<It>::difference_type n = last - first;
  for (typename std::iterator_traits<It>::difference_type i = 1; i < n; ++i) {
    if (first[(i - 1) / 2] < first[i]) {
      return first + i;
    }
  }
  return last;
}

template <class It, class Compare>
It is_heap_until(It first, It last, Compare comp) {
  typename std::iterator_traits<It>::difference_type n = last - first;
  for (typename std::iterator_traits<It>::difference_type i = 1; i < n; ++i) {
    if (comp(first[(i - 1) / 2], first[i])) {
      return first + i;
    }
  }
  return last;
}

template <class It> bool is_heap(It first, It last) {
  return cpp2rust_library::is_heap_until(first, last) == last;
}

template <class It, class Compare>
bool is_heap(It first, It last, Compare comp) {
  return cpp2rust_library::is_heap_until(first, last, comp) == last;
}

// [alg.sort]
template <class It, class Compare> void sort(It first, It last, Compare comp) {
  std::stable_sort(first, last, comp);
}

// The rule calls a function with one type. A generic lambda has many.
template <class It, class Compare>
void stable_sort_generic(It first, It last, Compare comp) {
  typedef typename std::iterator_traits<It>::value_type T;
  std::stable_sort(first, last, [&comp](const T &a, const T &b) -> bool {
    return comp(a, b);
  });
}
template <class It> void stable_sort(It first, It last) {
  std::sort(first, last);
}

template <class It> void partial_sort(It first, It middle, It last) {
  typedef typename std::iterator_traits<It>::value_type T;
  cpp2rust_library::make_heap(first, middle);
  for (It it = middle; it != last; ++it) {
    if (*it < *first) {
      T value = std::move(*it);
      *it = std::move(*first);
      cpp2rust_library::heap_adjust(first, middle - middle, middle - first,
                                    value);
    }
  }
  cpp2rust_library::sort_heap(first, middle);
}

template <class It, class Compare>
void partial_sort(It first, It middle, It last, Compare comp) {
  typedef typename std::iterator_traits<It>::value_type T;
  cpp2rust_library::make_heap(first, middle, comp);
  for (It it = middle; it != last; ++it) {
    if (comp(*it, *first)) {
      T value = std::move(*it);
      *it = std::move(*first);
      cpp2rust_library::heap_adjust(first, middle - middle, middle - first,
                                    value, comp);
    }
  }
  cpp2rust_library::sort_heap(first, middle, comp);
}

template <class It, class Out>
Out partial_sort_copy(It first, It last, Out out, Out out_last) {
  Out middle = out;
  for (; first != last && middle != out_last; ++first) {
    *middle = *first;
    ++middle;
  }
  if (middle == out) {
    return middle;
  }
  typedef typename std::iterator_traits<Out>::value_type T;
  cpp2rust_library::make_heap(out, middle);
  for (; first != last; ++first) {
    if (*first < *out) {
      T value = *first;
      cpp2rust_library::heap_adjust(out, middle - middle, middle - out, value);
    }
  }
  cpp2rust_library::sort_heap(out, middle);
  return middle;
}

template <class It, class Out, class Compare>
Out partial_sort_copy(It first, It last, Out out, Out out_last, Compare comp) {
  Out middle = out;
  for (; first != last && middle != out_last; ++first) {
    *middle = *first;
    ++middle;
  }
  if (middle == out) {
    return middle;
  }
  typedef typename std::iterator_traits<Out>::value_type T;
  cpp2rust_library::make_heap(out, middle, comp);
  for (; first != last; ++first) {
    if (comp(*first, *out)) {
      T value = *first;
      cpp2rust_library::heap_adjust(out, middle - middle, middle - out, value,
                                    comp);
    }
  }
  cpp2rust_library::sort_heap(out, middle, comp);
  return middle;
}

template <class It>
void nth_element(It first, [[maybe_unused]] It nth, It last) {
  std::sort(first, last);
}

template <class It, class Compare>
void nth_element(It first, [[maybe_unused]] It nth, It last, Compare comp) {
  std::stable_sort(first, last, comp);
}

// [alg.min.max]
template <class T, class Compare>
const T &min(const T &a, const T &b, Compare comp) {
  return comp(b, a) ? b : a;
}

template <class T, class Compare>
const T &max(const T &a, const T &b, Compare comp) {
  return comp(a, b) ? b : a;
}

template <class T> T min(std::initializer_list<T> list) {
  const T *result = list.begin();
  for (const T *it = list.begin(); it != list.end(); ++it) {
    if (*it < *result) {
      result = it;
    }
  }
  return *result;
}

template <class T> T max(std::initializer_list<T> list) {
  const T *result = list.begin();
  for (const T *it = list.begin(); it != list.end(); ++it) {
    if (*result < *it) {
      result = it;
    }
  }
  return *result;
}

template <class T, class Compare>
T min(std::initializer_list<T> list, Compare comp) {
  const T *result = list.begin();
  for (const T *it = list.begin(); it != list.end(); ++it) {
    if (comp(*it, *result)) {
      result = it;
    }
  }
  return *result;
}

template <class T, class Compare>
T max(std::initializer_list<T> list, Compare comp) {
  const T *result = list.begin();
  for (const T *it = list.begin(); it != list.end(); ++it) {
    if (comp(*result, *it)) {
      result = it;
    }
  }
  return *result;
}

template <class T>
std::pair<const T &, const T &> minmax(const T &a, const T &b) {
  if (b < a) {
    return std::pair<const T &, const T &>(b, a);
  }
  return std::pair<const T &, const T &>(a, b);
}

template <class T, class Compare>
std::pair<const T &, const T &> minmax(const T &a, const T &b, Compare comp) {
  if (comp(b, a)) {
    return std::pair<const T &, const T &>(b, a);
  }
  return std::pair<const T &, const T &>(a, b);
}

template <class T, class Compare>
std::pair<T, T> minmax(std::initializer_list<T> list, Compare comp) {
  std::pair<const T *, const T *> result =
      std::minmax_element(list.begin(), list.end(), comp);
  return std::pair<T, T>(*result.first, *result.second);
}

template <class T> std::pair<T, T> minmax(std::initializer_list<T> list) {
  std::pair<const T *, const T *> result =
      std::minmax_element(list.begin(), list.end());
  return std::pair<T, T>(*result.first, *result.second);
}

template <class T> const T &clamp(const T &value, const T &low, const T &high) {
  return value < low ? low : high < value ? high : value;
}

template <class T, class Compare>
const T &clamp(const T &value, const T &low, const T &high, Compare comp) {
  return comp(value, low) ? low : comp(high, value) ? high : value;
}

template <class It> It min_element(It first, It last) {
  if (first == last) {
    return last;
  }
  It result = first;
  for (++first; first != last; ++first) {
    if (*first < *result) {
      result = first;
    }
  }
  return result;
}

template <class It, class Compare>
It min_element(It first, It last, Compare comp) {
  if (first == last) {
    return last;
  }
  It result = first;
  for (++first; first != last; ++first) {
    if (comp(*first, *result)) {
      result = first;
    }
  }
  return result;
}

template <class It, class Compare>
It max_element(It first, It last, Compare comp) {
  if (first == last) {
    return last;
  }
  It result = first;
  for (++first; first != last; ++first) {
    if (comp(*result, *first)) {
      result = first;
    }
  }
  return result;
}

template <class It, class Compare>
std::pair<It, It> minmax_element(It first, It last, Compare comp) {
  It low = first;
  It high = first;
  if (first == last) {
    return std::pair<It, It>(low, high);
  }
  ++first;
  if (first == last) {
    return std::pair<It, It>(low, high);
  }
  if (comp(*first, *low)) {
    low = first;
  } else {
    high = first;
  }
  for (++first; first != last; ++first) {
    It next = first;
    ++next;
    if (next == last) {
      if (comp(*first, *low)) {
        low = first;
      } else if (!(comp(*first, *high))) {
        high = first;
      }
      break;
    }
    // At most three comparisons for two elements.
    if (comp(*next, *first)) {
      if (comp(*next, *low)) {
        low = next;
      }
      if (!(comp(*first, *high))) {
        high = first;
      }
    } else {
      if (comp(*first, *low)) {
        low = first;
      }
      if (!(comp(*next, *high))) {
        high = next;
      }
    }
    first = next;
  }
  return std::pair<It, It>(low, high);
}

template <class It> std::pair<It, It> minmax_element(It first, It last) {
  It low = first;
  It high = first;
  if (first == last) {
    return std::pair<It, It>(low, high);
  }
  ++first;
  if (first == last) {
    return std::pair<It, It>(low, high);
  }
  if (*first < *low) {
    low = first;
  } else {
    high = first;
  }
  for (++first; first != last; ++first) {
    It next = first;
    ++next;
    if (next == last) {
      if (*first < *low) {
        low = first;
      } else if (!(*first < *high)) {
        high = first;
      }
      break;
    }
    // At most three comparisons for two elements.
    if (*next < *first) {
      if (*next < *low) {
        low = next;
      }
      if (!(*first < *high)) {
        high = first;
      }
    } else {
      if (*first < *low) {
        low = first;
      }
      if (!(*next < *high)) {
        high = next;
      }
    }
    first = next;
  }
  return std::pair<It, It>(low, high);
}

// [alg.lex.comparison]
template <class It1, class It2>
bool lexicographical_compare(It1 first1, It1 last1, It2 first2, It2 last2) {
  for (; first2 != last2; ++first1) {
    if (first1 == last1 || *first1 < *first2) {
      return true;
    }
    if (*first2 < *first1) {
      return false;
    }
    ++first2;
  }
  return false;
}

template <class It1, class It2, class Compare>
bool lexicographical_compare(It1 first1, It1 last1, It2 first2, It2 last2,
                             Compare comp) {
  for (; first2 != last2; ++first1) {
    if (first1 == last1 || comp(*first1, *first2)) {
      return true;
    }
    if (comp(*first2, *first1)) {
      return false;
    }
    ++first2;
  }
  return false;
}

#if __cplusplus >= 202002L
template <class It1, class It2, class Compare>
constexpr auto lexicographical_compare_three_way(It1 first1, It1 last1,
                                                 It2 first2, It2 last2,
                                                 Compare comp)
    -> decltype(comp(*first1, *first2)) {
  for (; first1 != last1 && first2 != last2; ++first1) {
    auto order = comp(*first1, *first2);
    if (order != 0) {
      return order;
    }
    ++first2;
  }
  return first1 != last1   ? std::strong_ordering::greater
         : first2 != last2 ? std::strong_ordering::less
                           : std::strong_ordering::equal;
}

template <class It1, class It2>
constexpr auto lexicographical_compare_three_way(It1 first1, It1 last1,
                                                 It2 first2, It2 last2) {
  return cpp2rust_library::lexicographical_compare_three_way(
      first1, last1, first2, last2, std::compare_three_way());
}
#endif

// [alg.permutation.generators]
template <class It> bool next_permutation(It first, It last) {
  if (first == last) {
    return false;
  }
  It i = last;
  --i;
  while (i != first) {
    It next = i;
    --i;
    if (*i < *next) {
      It j = last;
      --j;
      while (!(*i < *j)) {
        --j;
      }
      std::iter_swap(i, j);
      cpp2rust_library::reverse(next, last);
      return true;
    }
  }
  cpp2rust_library::reverse(first, last);
  return false;
}

template <class It, class Compare>
bool next_permutation(It first, It last, Compare comp) {
  if (first == last) {
    return false;
  }
  It i = last;
  --i;
  while (i != first) {
    It next = i;
    --i;
    if (comp(*i, *next)) {
      It j = last;
      --j;
      while (!(comp(*i, *j))) {
        --j;
      }
      std::iter_swap(i, j);
      cpp2rust_library::reverse(next, last);
      return true;
    }
  }
  cpp2rust_library::reverse(first, last);
  return false;
}

template <class It> bool prev_permutation(It first, It last) {
  if (first == last) {
    return false;
  }
  It i = last;
  --i;
  while (i != first) {
    It next = i;
    --i;
    if (*next < *i) {
      It j = last;
      --j;
      while (!(*j < *i)) {
        --j;
      }
      std::iter_swap(i, j);
      cpp2rust_library::reverse(next, last);
      return true;
    }
  }
  cpp2rust_library::reverse(first, last);
  return false;
}

template <class It, class Compare>
bool prev_permutation(It first, It last, Compare comp) {
  if (first == last) {
    return false;
  }
  It i = last;
  --i;
  while (i != first) {
    It next = i;
    --i;
    if (comp(*next, *i)) {
      It j = last;
      --j;
      while (!(comp(*j, *i))) {
        --j;
      }
      std::iter_swap(i, j);
      cpp2rust_library::reverse(next, last);
      return true;
    }
  }
  cpp2rust_library::reverse(first, last);
  return false;
}

// [numeric.ops]
template <class It, class T> T accumulate(It first, It last, T init) {
  for (; first != last; ++first) {
    init = std::move(init) + *first;
  }
  return init;
}

template <class It, class T, class Op>
T accumulate(It first, It last, T init, Op op) {
  for (; first != last; ++first) {
    init = op(std::move(init), *first);
  }
  return init;
}

template <class It, class T> T reduce(It first, It last, T init) {
  for (; first != last; ++first) {
    init = std::move(init) + *first;
  }
  return init;
}

template <class It>
typename std::iterator_traits<It>::value_type reduce(It first, It last) {
  typename std::iterator_traits<It>::value_type sum{};
  for (; first != last; ++first) {
    sum = std::move(sum) + *first;
  }
  return sum;
}

template <class It, class T, class Op>
T reduce(It first, It last, T init, Op op) {
  for (; first != last; ++first) {
    init = op(std::move(init), *first);
  }
  return init;
}

template <class It1, class It2, class T>
T transform_reduce(It1 first1, It1 last1, It2 first2, T init) {
  for (; first1 != last1; ++first1) {
    init = std::move(init) + *first1 * *first2;
    ++first2;
  }
  return init;
}

template <class It1, class It2, class T, class Op1, class Op2>
T transform_reduce(It1 first1, It1 last1, It2 first2, T init, Op1 op1,
                   Op2 op2) {
  for (; first1 != last1; ++first1) {
    init = op1(std::move(init), op2(*first1, *first2));
    ++first2;
  }
  return init;
}

template <class It, class T, class Op1, class Op2>
T transform_reduce(It first, It last, T init, Op1 op1, Op2 op2) {
  for (; first != last; ++first) {
    init = op1(std::move(init), op2(*first));
  }
  return init;
}

template <class It, class Out, class T, class Op1, class Op2>
Out transform_exclusive_scan(It first, It last, Out out, T init, Op1 op1,
                             Op2 op2) {
  for (; first != last; ++first) {
    T sum = init;
    // The input may be the output.
    init = op1(std::move(init), op2(*first));
    *out = std::move(sum);
    ++out;
  }
  return out;
}

template <class It, class Out, class Op1, class Op2, class T>
Out transform_inclusive_scan(It first, It last, Out out, Op1 op1, Op2 op2,
                             T init) {
  for (; first != last; ++first) {
    init = op1(std::move(init), op2(*first));
    *out = init;
    ++out;
  }
  return out;
}

template <class It, class Out, class Op1, class Op2>
Out transform_inclusive_scan(It first, It last, Out out, Op1 op1, Op2 op2) {
  if (first == last) {
    return out;
  }
  typename std::iterator_traits<It>::value_type sum = op2(*first);
  *out = sum;
  ++out;
  for (++first; first != last; ++first) {
    sum = op1(std::move(sum), op2(*first));
    *out = sum;
    ++out;
  }
  return out;
}

template <class It, class Out, class T, class Op>
Out exclusive_scan(It first, It last, Out out, T init, Op op) {
  for (; first != last; ++first) {
    T sum = init;
    init = op(std::move(init), *first);
    *out = std::move(sum);
    ++out;
  }
  return out;
}

template <class It, class Out, class T>
Out exclusive_scan(It first, It last, Out out, T init) {
  for (; first != last; ++first) {
    T sum = init;
    init = std::move(init) + *first;
    *out = std::move(sum);
    ++out;
  }
  return out;
}

template <class It, class Out, class Op, class T>
Out inclusive_scan(It first, It last, Out out, Op op, T init) {
  for (; first != last; ++first) {
    init = op(std::move(init), *first);
    *out = init;
    ++out;
  }
  return out;
}

template <class It, class Out, class Op>
Out inclusive_scan(It first, It last, Out out, Op op) {
  if (first == last) {
    return out;
  }
  typename std::iterator_traits<It>::value_type sum = *first;
  *out = sum;
  ++out;
  for (++first; first != last; ++first) {
    sum = op(std::move(sum), *first);
    *out = sum;
    ++out;
  }
  return out;
}

template <class It, class Out> Out inclusive_scan(It first, It last, Out out) {
  if (first == last) {
    return out;
  }
  typename std::iterator_traits<It>::value_type sum = *first;
  *out = sum;
  ++out;
  for (++first; first != last; ++first) {
    sum = std::move(sum) + *first;
    *out = sum;
    ++out;
  }
  return out;
}

template <class It1, class It2, class T>
T inner_product(It1 first1, It1 last1, It2 first2, T init) {
  for (; first1 != last1; ++first1) {
    init = std::move(init) + *first1 * *first2;
    ++first2;
  }
  return init;
}

template <class It1, class It2, class T, class Op1, class Op2>
T inner_product(It1 first1, It1 last1, It2 first2, T init, Op1 op1, Op2 op2) {
  for (; first1 != last1; ++first1) {
    init = op1(std::move(init), op2(*first1, *first2));
    ++first2;
  }
  return init;
}

template <class It, class Out> Out partial_sum(It first, It last, Out out) {
  if (first == last) {
    return out;
  }
  typename std::iterator_traits<It>::value_type sum = *first;
  *out = sum;
  ++out;
  for (++first; first != last; ++first) {
    sum = std::move(sum) + *first;
    *out = sum;
    ++out;
  }
  return out;
}

template <class It, class Out, class Op>
Out partial_sum(It first, It last, Out out, Op op) {
  if (first == last) {
    return out;
  }
  typename std::iterator_traits<It>::value_type sum = *first;
  *out = sum;
  ++out;
  for (++first; first != last; ++first) {
    sum = op(std::move(sum), *first);
    *out = sum;
    ++out;
  }
  return out;
}

template <class It, class Out>
Out adjacent_difference(It first, It last, Out out) {
  if (first == last) {
    return out;
  }
  typename std::iterator_traits<It>::value_type previous = *first;
  *out = previous;
  ++out;
  for (++first; first != last; ++first) {
    typename std::iterator_traits<It>::value_type value = *first;
    *out = value - previous;
    previous = std::move(value);
    ++out;
  }
  return out;
}

template <class It, class Out, class Op>
Out adjacent_difference(It first, It last, Out out, Op op) {
  if (first == last) {
    return out;
  }
  typename std::iterator_traits<It>::value_type previous = *first;
  *out = previous;
  ++out;
  for (++first; first != last; ++first) {
    typename std::iterator_traits<It>::value_type value = *first;
    *out = op(value, std::move(previous));
    previous = std::move(value);
    ++out;
  }
  return out;
}

template <class It, class T> void iota(It first, It last, T value) {
  for (; first != last; ++first) {
    *first = value;
    ++value;
  }
}

template <class M, class N>
typename std::common_type<M, N>::type gcd(M m, N n) {
  using T = typename std::common_type<M, N>::type;
  T a = m < 0 ? -static_cast<T>(m) : static_cast<T>(m);
  T b = n < 0 ? -static_cast<T>(n) : static_cast<T>(n);
  while (b != 0) {
    T rest = a % b;
    a = b;
    b = rest;
  }
  return a;
}

// The extensions of libstdc++.
template <class T> constexpr T __lg(T n) {
  return 63 - __builtin_clzll(static_cast<unsigned long long>(n));
}
template <class T> T __gcd(T m, T n) {
  while (n != 0) {
    T rest = m % n;
    m = n;
    n = rest;
  }
  return m;
}

template <class M, class N>
typename std::common_type<M, N>::type lcm(M m, N n) {
  using T = typename std::common_type<M, N>::type;
  if (m == 0 || n == 0) {
    return 0;
  }
  T a = m < 0 ? -static_cast<T>(m) : static_cast<T>(m);
  T b = n < 0 ? -static_cast<T>(n) : static_cast<T>(n);
  return a / cpp2rust_library::gcd(a, b) * b;
}

// Swaps the elements of libstdc++, for the numbers of g.
template <class Iterator, class Generator>
void shuffle(Iterator first, Iterator last, Generator &&g) {
  typedef typename std::remove_reference<Generator>::type G;
  typedef typename std::common_type<typename G::result_type, std::size_t>::type
      Uint;
  if (first == last) {
    return;
  }
  const Uint size = static_cast<Uint>(last - first);
  const Uint generated =
      static_cast<Uint>(G::max()) - static_cast<Uint>(G::min());
  Uint i = 1;
  if (generated / size >= size) {
    if (size % 2 == 0) {
      const Uint j = std::__random_up_to<Uint>(g, 1);
      std::iter_swap(first + i, first + j);
      ++i;
    }
    // Two numbers are made of a generated one.
    while (i < size) {
      const Uint x = std::__random_up_to<Uint>(g, (i + 1) * (i + 2) - 1);
      std::iter_swap(first + i, first + x / (i + 2));
      ++i;
      std::iter_swap(first + i, first + x % (i + 1));
      ++i;
    }
    return;
  }
  for (; i < size; ++i) {
    std::iter_swap(first + i, first + std::__random_up_to<Uint>(g, i));
  }
}

template <class It, class Size, class T, class Predicate>
It search_n(It first, It last, Size n, const T &value, Predicate predicate) {
  if (n <= 0) {
    return first;
  }
  It start = first;
  Size found = 0;
  for (; first != last; ++first) {
    if (!predicate(*first, value)) {
      found = 0;
      continue;
    }
    if (found == 0) {
      start = first;
    }
    ++found;
    if (found == n) {
      return start;
    }
  }
  return last;
}

// The elements that libstdc++ chooses.
template <class It, class Out, class Distance, class Generator>
Out sample_of(It first, It last, std::forward_iterator_tag, Out out,
              std::output_iterator_tag, Distance n, Generator &&g) {
  typedef typename std::remove_reference<Generator>::type G;
  typedef typename std::common_type<
      typename G::result_type,
      typename std::make_unsigned<Distance>::type>::type Uint;
  Uint rest = static_cast<Uint>(std::distance(first, last));
  Uint count = static_cast<Uint>(n) < rest ? static_cast<Uint>(n) : rest;
  if (rest == 0) {
    return out;
  }
  const Uint generated =
      static_cast<Uint>(G::max()) - static_cast<Uint>(G::min());
  if (generated / rest >= rest) {
    // Two numbers are made of a generated one.
    while (count != 0 && rest >= 2) {
      const Uint x = std::__random_up_to<Uint>(g, rest * (rest - 1) - 1);
      const Uint numbers[] = {x / (rest - 1), x % (rest - 1)};
      for (const Uint number : numbers) {
        --rest;
        if (count != 0 && number < count) {
          *out = *first;
          ++out;
          --count;
        }
        ++first;
      }
    }
  }
  for (; count != 0; ++first) {
    --rest;
    if (std::__random_up_to<Uint>(g, rest) < count) {
      *out = *first;
      ++out;
      --count;
    }
  }
  return out;
}
template <class It, class Out, class Distance, class Generator>
Out sample_of(It first, It last, std::input_iterator_tag, Out out,
              std::random_access_iterator_tag, Distance n, Generator &&g) {
  typedef typename std::remove_reference<Generator>::type G;
  typedef typename std::common_type<
      typename G::result_type,
      typename std::make_unsigned<Distance>::type>::type Uint;
  Distance size = 0;
  for (; first != last && size != n; ++first) {
    out[size] = *first;
    ++size;
  }
  for (Distance i = size; first != last; ++first, ++i) {
    const Distance k = static_cast<Distance>(
        std::__random_up_to<Uint>(g, static_cast<Uint>(i)));
    if (k < n) {
      out[k] = *first;
    }
  }
  return out + size;
}
template <class It, class Out, class Distance, class Generator>
Out sample(It first, It last, Out out, Distance n, Generator &&g) {
  typedef typename std::iterator_traits<It>::iterator_category from;
  typedef typename std::iterator_traits<Out>::iterator_category to;
  if constexpr (std::is_base_of<std::forward_iterator_tag, from>::value) {
    return cpp2rust_library::sample_of(first, last, from(), out,
                                       std::output_iterator_tag(), n, g);
  } else {
    return cpp2rust_library::sample_of(first, last, from(), out, to(), n, g);
  }
}

template <class It> void random_shuffle(It first, It last) {
  if (first == last) {
    return;
  }
  for (It it = first + 1; it != last; ++it) {
    It other = first + rand() % ((it - first) + 1);
    if (it != other) {
      std::iter_swap(it, other);
    }
  }
}
template <class It, class Generator>
void random_shuffle(It first, It last, Generator &&g) {
  if (first == last) {
    return;
  }
  for (It it = first + 1; it != last; ++it) {
    It other = first + g((it - first) + 1);
    if (it != other) {
      std::iter_swap(it, other);
    }
  }
}

// [numeric.ops.midpoint]
template <class T> T midpoint(T a, T b) noexcept {
  if constexpr (std::is_integral<T>::value) {
    typedef typename std::make_unsigned<T>::type U;
    const bool down = a > b;
    const U distance =
        down ? static_cast<U>(static_cast<U>(a) - static_cast<U>(b))
             : static_cast<U>(static_cast<U>(b) - static_cast<U>(a));
    const U half = static_cast<U>(distance / 2);
    return static_cast<T>(down ? static_cast<U>(static_cast<U>(a) - half)
                               : static_cast<U>(static_cast<U>(a) + half));
  } else {
    const T low = std::numeric_limits<T>::min() * 2;
    const T high = std::numeric_limits<T>::max() / 2;
    const T size_a = a < 0 ? -a : a;
    const T size_b = b < 0 ? -b : b;
    if (size_a <= high && size_b <= high) {
      return (a + b) / 2;
    }
    if (size_a < low) {
      return a + b / 2;
    }
    if (size_b < low) {
      return a / 2 + b;
    }
    return a / 2 + b / 2;
  }
}
template <class T> T *midpoint(T *a, T *b) noexcept { return a + (b - a) / 2; }

// [ptr.align]
template <class = void>
void *align(size_t alignment, size_t size, void *&pointer,
            size_t &space) noexcept {
  const size_t rest = reinterpret_cast<uintptr_t>(pointer) % alignment;
  const size_t padding = rest == 0 ? 0 : alignment - rest;
  if (space < size || space - size < padding) {
    return nullptr;
  }
  space -= padding;
  pointer = static_cast<char *>(pointer) + padding;
  return pointer;
}
template <size_t N, class T> T *assume_aligned(T *pointer) noexcept {
  return pointer;
}

// [depr.temporary.buffer]
template <class T>
std::pair<T *, ptrdiff_t> get_temporary_buffer(ptrdiff_t n) noexcept {
  if (n <= 0) {
    return std::pair<T *, ptrdiff_t>(nullptr, 0);
  }
  return std::pair<T *, ptrdiff_t>(
      static_cast<T *>(::operator new(static_cast<size_t>(n) * sizeof(T))), n);
}
template <class T> void return_temporary_buffer(T *pointer) {
  ::operator delete(pointer);
}

// [alloc.errors]
inline std::new_handler &current_new_handler() {
  static std::new_handler handler = nullptr;
  return handler;
}
template <class = void>
std::new_handler set_new_handler(std::new_handler handler) noexcept {
  std::new_handler old = current_new_handler();
  current_new_handler() = handler;
  return old;
}
template <class = void> std::new_handler get_new_handler() noexcept {
  return current_new_handler();
}
