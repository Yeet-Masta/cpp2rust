// ADDITIONAL_COMPILE_FLAGS: -std=c++20

// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstdio>
#include <format>
template <class... A> void bad(std::string_view f, A... a) {
  try {
    std::string s = std::vformat(f, std::make_format_args(a...));
    printf("%s: no error %s\n", f.data(), s.c_str());
  } catch (const std::format_error &e) {
    printf("%s: [%s]\n", f.data(), e.what());
  }
}
int main() {
  bad("{:{}}", 1, -1);
  bad("{:{}}", 1, "a");
  bad("{:c}", 1000);
  bad("{:+}", true);
  bad("{:#}", 'a');
  bad("{:.99999f}", 1.0);
  bad("{x}", 1);
  bad("{:", 1);
  bad("{:5", 1);
  bad("{0", 1);
  bad("{:00}", 1);
  bad("{:{", 1);
  bad("a}b");
  bad("{ }", 1);
  bad("{0:{1}}", 1);
  bad("{:{1}}", 1, 2);
  bad("{0:{}}", 1, 2);
  bad("{01}", 1);
  bad("{:.{}}", "abc", 2.0);
  bad("{", 1);
  bad("{:L}", "a");
  bad("{:{:}}", 1, 2);
  bad("{:0<5}", 1);
  bad("{:}}", 1);
  bad("{:}<5}", 1);
  bad("{:{<5}", 1);
  bad("{99999999}", 1);
  bad("{:é}", 1);
  bad("{:5s", "a");
  bad("{0:", "a");
  bad("{1}", 1);
}
