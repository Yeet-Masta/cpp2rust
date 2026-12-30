// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstdio>
#include <filesystem>
#include <functional>
#include <iostream>
#include <set>
#include <sstream>
#include <string>
#include <unordered_set>
#include <vector>
namespace fs = std::filesystem;
int main() {
  for (const char *s : {"",           "/",
                        "a",          "/a",
                        "a/",         "a/b",
                        "/a/b/c.txt", "a//b",
                        "//a//b//",   "..",
                        ".",          "a/..",
                        "a/../",      "a/./b/../c",
                        "../a",       "../../a/b/..",
                        "/..",        "/../a",
                        "./",         "./a",
                        "a/b/../..",  "a/b/../../..",
                        ".bashrc",    "a.",
                        "a.b.c",      "..a",
                        "dir.d/file", "dir/.hidden.txt",
                        "a/b/.",      "/a/b/../",
                        "a/../..",    "../"}) {
    fs::path p(s);
    std::cout << '[' << s << "] root=" << p.root_path()
              << " rel=" << p.relative_path() << " parent=" << p.parent_path()
              << " name=" << p.filename() << " stem=" << p.stem()
              << " ext=" << p.extension() << " norm=" << p.lexically_normal()
              << ' ' << p.is_absolute() << p.has_root_directory()
              << p.has_relative_path() << p.has_parent_path()
              << p.has_filename() << p.has_stem() << p.has_extension() << " {";
    for (const fs::path &e : p)
      std::cout << e.string() << '|';
    std::cout << "}";
    auto it = p.end();
    while (it != p.begin()) {
      --it;
      std::cout << it->native() << ';';
    }
    std::cout << '\n';
  }
  const char *all[] = {"", "/", "a", "a/", "/b", "b/c", "../x", "."};
  for (auto a : all)
    for (auto b : all) {
      fs::path x(a), y(b);
      std::cout << (x / y) << (x.compare(y) < 0) << (x == y) << (x < y)
                << x.lexically_relative(y) << x.lexically_proximate(y) << ' ';
      std::cout << '\n';
    }
  fs::path p = "/usr/lib/foo.tar.gz";
  std::cout << p.replace_extension(".xz") << p.replace_extension("zip")
            << p.replace_extension() << p.replace_filename("bar")
            << p.remove_filename() << p.replace_filename("z") << '\n';
  p.append("x").concat(".c") += 'c';
  p /= std::string("y");
  p += std::string_view("zz");
  std::cout << p << p.string().size() << '\n';
  std::cout << fs::path("a\"b\\c") << fs::path("sp ace") << '\n';
  std::set<fs::path> set{"b", "a/b", "a", "/a", "a/b/"};
  for (auto &q : set)
    std::cout << q << ' ';
  std::cout << '\n';
  std::unordered_set<fs::path> us{"x", "y", "x"};
  std::cout << us.size() << us.count("y")
            << (std::hash<fs::path>()("a//b") == fs::hash_value("a/b")) << '\n';
  std::string str = p;
  const char *cs = p.c_str();
  std::cout << str << cs << '\n';
  fs::path q = std::move(p);
  std::cout << p.empty() << q << '\n';
  swap(p, q);
  std::cout << p << q << '\n';
  std::istringstream is("\"quoted \\\" name\" plain");
  fs::path r1, r2;
  is >> r1 >> r2;
  std::cout << r1 << r2 << '\n';
  std::vector<fs::path> parts(p.begin(), p.end());
  std::cout << parts.size() << std::distance(p.begin(), p.end()) << '\n';
  std::cout << (fs::path(L"w\u00e9") == fs::path("w\u00e9"))
            << fs::path("w\u00e9").wstring().size() << '\n';
  if (p.has_extension() && p != "foo")
    puts("ok");
}
