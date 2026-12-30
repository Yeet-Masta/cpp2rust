// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <algorithm>
#include <chrono>
#include <cstdio>
#include <filesystem>
#include <fstream>
#include <iostream>
#include <string>
#include <unistd.h>
#include <vector>

namespace fs = std::filesystem;
static void write(const fs::path &p, const std::string &s) {
  std::ofstream o(p);
  o << s;
}
static std::string read(const fs::path &p) {
  std::ifstream i(p);
  std::string s;
  std::getline(i, s);
  return s;
}
template <class F> void attempt(const char *name, F f) {
  try {
    f();
    std::cout << name << " ok\n";
  } catch (const fs::filesystem_error &e) {
    std::cout << name << ": " << e.what() << " | " << e.code().value() << ' '
              << e.path1() << e.path2() << '\n';
  }
}
static void list(const fs::path &p,
                 fs::directory_options o = fs::directory_options::none) {
  std::vector<std::string> names;
  for (auto it = fs::recursive_directory_iterator(p, o);
       it != fs::recursive_directory_iterator(); ++it) {
    if (it->path().filename() == "skipme")
      it.disable_recursion_pending();
    names.push_back(
        std::to_string(it.depth()) + it->path().lexically_relative(p).string() +
        (it->is_directory() ? "/"
         : it->is_symlink() ? "@"
                            : "") +
        (it->is_regular_file() ? std::to_string(it->file_size()) : ""));
  }
  std::sort(names.begin(), names.end());
  for (auto &n : names)
    std::cout << n << ' ';
  std::cout << '\n';
}
int main() {
  fs::path root = fs::canonical(fs::temp_directory_path()) /
                  ("cpp2rust_filesystem_" + std::to_string(getpid()));
  fs::remove_all(root);
  std::cout << fs::exists(root) << fs::create_directories(root / "a/b/c")
            << fs::create_directories(root / "a/b/c/")
            << fs::create_directory(root / "a") << fs::exists(root)
            << fs::is_directory(root) << '\n';
  fs::current_path(root);
  std::cout << (fs::current_path() == root)
            << fs::absolute("x").lexically_relative(root) << '\n';
  write("f.txt", "hello world");
  write("a/g.txt", "gee");
  write("a/b/h", "");
  fs::create_directory("a/skipme");
  write("a/skipme/z", "zz");
  fs::create_symlink("f.txt", "link");
  fs::create_directory_symlink("a/b", "dlink");
  fs::create_hard_link("f.txt", "hard");
  fs::create_symlink("nowhere", "dangling");
  list(root);
  list(root, fs::directory_options::follow_directory_symlink);
  int n = 0;
  for (const auto &e : fs::directory_iterator(".")) {
    n++;
    if (e.path().filename() == "f.txt")
      std::cout << e << e.path().stem() << e.exists() << '\n';
  }
  std::cout << n << '\n';
  std::cout << fs::file_size("f.txt") << fs::hard_link_count("f.txt")
            << fs::is_symlink("link") << fs::is_regular_file("link")
            << fs::is_symlink("dangling") << fs::exists("dangling")
            << fs::is_empty("a/b/h") << fs::is_empty("a/b/c")
            << fs::is_empty("a") << fs::is_other("/dev/null")
            << fs::is_character_file("/dev/null") << '\n';
  std::cout << fs::read_symlink("link")
            << fs::canonical("a/../link").lexically_relative(root)
            << fs::weakly_canonical("a/zz/../y/q").lexically_relative(root)
            << fs::relative("a/b", "a/skipme") << fs::proximate("f.txt")
            << fs::equivalent("f.txt", "hard")
            << fs::equivalent("f.txt", "a/g.txt") << '\n';
  std::cout << fs::copy_file("f.txt", "copy") << read("copy")
            << fs::copy_file("a/g.txt", "copy", fs::copy_options::skip_existing)
            << fs::copy_file("a/g.txt", "copy",
                             fs::copy_options::overwrite_existing)
            << read("copy") << '\n';
  fs::copy("a", "a2", fs::copy_options::recursive);
  list("a2");
  fs::copy("a", "a3");
  list("a3");
  fs::copy("f.txt", "a3");
  fs::copy("link", "link2", fs::copy_options::copy_symlinks);
  std::cout << fs::read_symlink("link2") << read("a3/f.txt") << '\n';
  fs::copy("a", "a4",
           fs::copy_options::recursive | fs::copy_options::directories_only);
  list("a4");
  fs::rename("copy", "moved");
  fs::resize_file("moved", 2);
  std::cout << fs::exists("copy") << read("moved") << '\n';
  fs::permissions("moved", fs::perms::owner_read | fs::perms::owner_write);
  std::cout << std::oct << (int)fs::status("moved").permissions();
  fs::permissions("moved", fs::perms::group_all, fs::perm_options::add);
  std::cout << ' ' << (int)fs::status("moved").permissions();
  fs::permissions("moved", fs::perms::owner_write, fs::perm_options::remove);
  std::cout << ' ' << (int)fs::status("moved").permissions() << std::dec
            << '\n';
  auto t = fs::last_write_time("moved");
  fs::last_write_time("moved", t - std::chrono::hours(1));
  std::cout << (t - fs::last_write_time("moved") == std::chrono::hours(1))
            << (fs::file_time_type::clock::now() - t < std::chrono::minutes(5))
            << fs::copy_file("moved", "f.txt",
                             fs::copy_options::update_existing)
            << '\n';
  std::error_code ec;
  std::cout << fs::file_size("none", ec) << ec.value() << ec.message()
            << fs::exists("none", ec) << ec.value() << fs::remove("none", ec)
            << fs::remove("moved")
            << (ec == std::errc::no_such_file_or_directory)
            << (fs::status("none", ec).type() == fs::file_type::not_found)
            << ec.value() << '\n';
  attempt("size", [] { fs::file_size("none"); });
  attempt("sizedir", [] { fs::file_size("a"); });
  attempt("copy", [] { fs::copy_file("f.txt", "hard"); });
  attempt("copy2", [] { fs::copy_file("f.txt", "a/g.txt"); });
  attempt("copy3", [] { fs::copy_file("none", "x"); });
  attempt("copy4", [] { fs::copy_file("a", "x"); });
  attempt("copydir", [] { fs::copy("a", "f.txt"); });
  attempt("copysame", [] { fs::copy("f.txt", "f.txt"); });
  attempt("copynone", [] { fs::copy("none", "x"); });
  attempt("copylink",
          [] { fs::copy("f.txt", "sl", fs::copy_options::create_symlinks); });
  attempt("copyhard",
          [] { fs::copy("f.txt", "hl", fs::copy_options::create_hard_links); });
  attempt("rename", [] { fs::rename("none", "x"); });
  attempt("rm", [] { fs::remove("a"); });
  attempt("mkdir", [] { fs::create_directory("no/such"); });
  attempt("mkdir2", [] { fs::create_directory("f.txt"); });
  attempt("mkdirs", [] { fs::create_directories("f.txt/x"); });
  attempt("mkdirs2", [] { fs::create_directories(""); });
  attempt("mkdirs3", [] { fs::create_directories("f.txt"); });
  attempt("mkdirs4", [] { fs::create_directories("n1/../n2/./n3/"); });
  attempt("iter", [] {
    for (auto &e : fs::directory_iterator("none"))
      (void)e;
  });
  attempt("riter", [] { fs::recursive_directory_iterator i("f.txt"); });
  attempt("canon", [] { fs::canonical("none"); });
  attempt("cd", [] { fs::current_path("none"); });
  attempt("abs", [] { fs::absolute(""); });
  attempt("readlink", [] { fs::read_symlink("f.txt"); });
  attempt("empty", [] { fs::is_empty("none"); });
  attempt("equiv", [] { fs::equivalent("none", "f.txt"); });
  attempt("equiv2", [] { fs::equivalent("none", "none2"); });
  attempt("perm", [] { fs::permissions("none", fs::perms::all); });
  attempt("resize", [] { fs::resize_file("none", 3); });
  attempt("time", [] { fs::last_write_time("none"); });
  attempt("sym", [] { fs::create_symlink("x", "f.txt"); });
  attempt("links", [] { fs::hard_link_count("none"); });
  attempt("space", [] { fs::space("none"); });
  attempt("copysym", [] { fs::copy_symlink("f.txt", "q"); });
  auto sp = fs::space("/");
  std::cout << (sp.capacity >= sp.free) << (sp.capacity > 0) << '\n';
  fs::directory_entry e("f.txt");
  std::cout << e.is_regular_file() << e.file_size() << e.path()
            << (e.status().type() == fs::file_type::regular);
  e.assign("a");
  std::cout << e.is_directory() << (e < fs::directory_entry("link"));
  e.replace_filename("link");
  std::cout << e.is_symlink() << '\n';
  auto it = fs::recursive_directory_iterator("a");
  while (it->path().filename() != "z" && it.depth() == 0)
    ++it;
  it.pop();
  std::cout << (it == fs::recursive_directory_iterator() || it.depth() == 0)
            << '\n';
  std::fstream f;
  f.open(root / "f.txt", std::ios::in);
  std::string w;
  f >> w;
  std::cout << w << '\n';
  f.close();
  fs::current_path("/");
  std::cout << fs::remove_all(root) << fs::remove_all(root) << fs::exists(root)
            << '\n';
}
