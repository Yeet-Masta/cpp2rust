// ADDITIONAL_COMPILE_FLAGS: -std=c++23
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <array>
#include <iostream>
#include <mdspan>
#include <vector>
template <class M> void show(const char *name, const M &m) {
  std::cout << name << ": " << m.extent(0) << 'x' << m.extent(1) << " size "
            << m.size() << " strides " << m.stride(0) << ',' << m.stride(1)
            << ' ' << m.is_exhaustive() << '\n';
  for (std::size_t i = 0; i < static_cast<std::size_t>(m.extent(0)); ++i) {
    for (std::size_t j = 0; j < static_cast<std::size_t>(m.extent(1)); ++j)
      std::cout << m[i, j] << ' ';
    std::cout << '\n';
  }
}
struct Doubled {
  typedef Doubled offset_policy;
  typedef const int element_type;
  typedef int reference;
  typedef const int *data_handle_type;
  int access(const int *p, std::size_t i) const { return p[i] * 2; }
  const int *offset(const int *p, std::size_t i) const { return p + i; }
};
int main() {
  std::vector<int> v(24);
  for (int i = 0; i < 24; ++i)
    v[i] = i;
  std::mdspan a(v.data(), 4, 6);
  show("right", a);
  a[1, 2] = 100;
  std::cout << v[8] << '\n';
  std::mdspan<int, std::extents<int, 3, std::dynamic_extent>> b(v.data(), 8);
  show("mixed", b);
  std::cout << b.rank_dynamic() << b.static_extent(0) << sizeof(int) << '\n';
  std::mdspan<int, std::dextents<int, 2>, std::layout_left> c(v.data(), 3, 4);
  show("left", c);
  std::layout_stride::mapping<std::dextents<std::size_t, 2>> map(
      std::dextents<std::size_t, 2>(2, 3), std::array<std::size_t, 2>{12, 2});
  std::mdspan d(v.data(), map);
  show("stride", d);
  std::cout << map.required_span_size() << '\n';
  std::mdspan e(static_cast<const int *>(v.data()),
                std::layout_left::mapping<std::extents<int, 2, 2>>(),
                Doubled());
  show("doubled", e);
  int raw[5] = {5, 4, 3, 2, 1};
  std::mdspan f(raw);
  std::cout << f.extent(0) << f[1] << f.static_extent(0) << '\n';
  std::mdspan<const int, std::dextents<int, 2>> g = b;
  std::cout << (g[std::array{2, 1}]) << (g.extents() == b.extents()) << '\n';
  std::mdspan<int, std::extents<int, 2, 3, 4>> h(v.data());
  std::cout << h[1, 2, 3] << ' ' << h.stride(0) << h.stride(1) << h.stride(2)
            << '\n';
  std::extents<int, 2, std::dynamic_extent> x(7);
  std::extents y(3, 4);
  std::cout << x.extent(1) << y.rank() << (std::extents<int, 2, 7>() == x)
            << '\n';
  std::mdspan<int, std::dextents<int, 2>> empty;
  std::cout << empty.empty() << (empty.data_handle() == nullptr) << '\n';
  std::mdspan<int, std::extents<int>> zero(v.data());
  std::cout << zero[] << zero.size() << '\n';
}
