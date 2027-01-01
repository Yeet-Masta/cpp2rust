// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Facets that are used without a stream.
#include <cstdio>
#include <iostream>
#include <locale>
#include <sstream>
#include <stdexcept>

static void facets() {
  std::locale l = std::locale::classic();
  std::cout << l.name() << std::endl;
  auto &ct = std::use_facet<std::ctype<char>>(l);
  printf("%c %d\n", ct.toupper('a'), ct.is(std::ctype_base::digit, '4'));
  auto &np = std::use_facet<std::numpunct<char>>(l);
  printf("%c %s\n", np.decimal_point(), np.truename().c_str());
  printf("%d\n", std::has_facet<std::collate<char>>(l));
  std::ostringstream o;
  o.imbue(l);
  std::use_facet<std::num_put<char>>(l).put(std::ostreambuf_iterator<char>(o),
                                            o, ' ', 42L);
  std::cout << o.str() << std::endl;
}

int main() { facets(); }
