// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Algorithms on iterators of the program.
#include <algorithm>
#include <cstdio>
#include <iterator>
#include <vector>
template <class It> struct Base {
  typedef std::bidirectional_iterator_tag iterator_category;
  typedef typename std::iterator_traits<It>::value_type value_type;
  typedef typename std::iterator_traits<It>::difference_type difference_type;
  typedef typename std::iterator_traits<It>::pointer pointer;
  typedef typename std::iterator_traits<It>::reference reference;
  Base() = default;
  explicit Base(It i) : i_(i) {}
  reference operator*() const { return *i_; }
  It iterator() const { return i_; }
  bool operator==(const Base &o) const { return i_ == o.i_; }
  bool operator!=(const Base &o) const { return i_ != o.i_; }

protected:
  It i_;
};
template <class It> struct Bidi : Base<It> {
  typedef Base<It> base;
  Bidi() = default;
  explicit Bidi(It i) : base(i) {}
  Bidi(const base &i) : base(i.iterator()) {}
  Bidi &operator++() {
    ++base::i_;
    return *this;
  }
  Bidi &operator--() {
    --base::i_;
    return *this;
  }
  Bidi operator++(int) {
    auto r = *this;
    base::i_++;
    return r;
  }
  Bidi operator--(int) {
    auto r = *this;
    base::i_--;
    return r;
  }
};
int main() {
  std::vector<float> v{3, 1, 2, 5, 4}, r(3);
  typedef Bidi<std::vector<float>::iterator> B;
  B e = std::partial_sort_copy(B(v.begin()), B(v.end()), r.begin(), r.end()) ==
                r.end()
            ? B(v.end())
            : B();
  printf("%g %g %g\n", r[0], r[1], r[2]);
  std::reverse(B(v.begin()), e);
  printf("%g\n", v[0]);
  std::sort(v.begin() + 1, v.end());
  std::inplace_merge(B(v.begin()), B(v.begin() + 1), B(v.end()));
  std::next_permutation(B(v.begin()), B(v.end()));
  B c = std::copy_backward(B(r.begin()), B(r.end()), B(v.end()));
  printf("%g %g\n", *c, v[4]);
  typedef std::reverse_iterator<B> R;
  R a = R(B(v.end())), z = R(B(v.begin()));
  for (R i = a; i != z; ++i)
    printf("%g ", *i);
  printf("%d\n", a == z);
  std::partial_sort_copy(a, z, r.begin(), r.end());
  std::reverse(a, z);
  printf("%g %g\n", r[0], v[0]);
  std::stable_sort(v.begin(), v.end());
  printf("%g\n", *std::prev(B(v.end())));
}
