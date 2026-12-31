// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <sstream>
#include <string>

using t1 = std::basic_ostringstream<char>;
using t2 = std::basic_istringstream<char>;
using t3 = std::basic_stringstream<char>;
using t4 = std::basic_stringbuf<char>;

std::ostringstream f1() { return std::ostringstream(); }

std::ostringstream f2(const std::string &a0, std::ios_base::openmode a1) {
  return std::ostringstream(a0, a1);
}

std::ostringstream f3(std::ostringstream &&a0) {
  return std::ostringstream(std::move(a0));
}

std::string f4(const std::ostringstream &a0) { return a0.str(); }

void f5(std::ostringstream &a0, const std::string &a1) { return a0.str(a1); }

std::istringstream f6() { return std::istringstream(); }

std::istringstream f7(const std::string &a0, std::ios_base::openmode a1) {
  return std::istringstream(a0, a1);
}

std::istringstream f8(std::istringstream &&a0) {
  return std::istringstream(std::move(a0));
}

std::string f9(const std::istringstream &a0) { return a0.str(); }

void f10(std::istringstream &a0, const std::string &a1) { return a0.str(a1); }

std::stringstream f11() { return std::stringstream(); }

std::stringstream f12(const std::string &a0, std::ios_base::openmode a1) {
  return std::stringstream(a0, a1);
}

std::stringstream f13(std::stringstream &&a0) {
  return std::stringstream(std::move(a0));
}

std::string f14(const std::stringstream &a0) { return a0.str(); }

void f15(std::stringstream &a0, const std::string &a1) { return a0.str(a1); }

std::stringbuf *f22(const std::ostringstream &a0) { return a0.rdbuf(); }

std::stringbuf *f23(const std::istringstream &a0) { return a0.rdbuf(); }

std::stringbuf *f24(const std::stringstream &a0) { return a0.rdbuf(); }

std::stringbuf f25() { return std::stringbuf(); }

std::stringbuf f26(std::ios_base::openmode a0) { return std::stringbuf(a0); }

std::stringbuf f27(const std::string &a0, std::ios_base::openmode a1) {
  return std::stringbuf(a0, a1);
}

std::string f28(const std::stringbuf &a0) { return a0.str(); }

void f29(std::stringbuf &a0, const std::string &a1) { return a0.str(a1); }

std::ostringstream f30(std::ios_base::openmode a0) {
  return std::ostringstream(a0);
}

std::istringstream f31(std::ios_base::openmode a0) {
  return std::istringstream(a0);
}

std::stringstream f32(std::ios_base::openmode a0) {
  return std::stringstream(a0);
}

std::ostringstream &f33(std::ostringstream &a0, std::ostringstream &&a1) {
  return a0 = std::move(a1);
}

void f34(std::ostringstream &a0, std::ostringstream &a1) { return a0.swap(a1); }

void f35(std::ostringstream &a0, std::ostringstream &a1) {
  return std::swap(a0, a1);
}

std::istringstream &f36(std::istringstream &a0, std::istringstream &&a1) {
  return a0 = std::move(a1);
}

void f37(std::istringstream &a0, std::istringstream &a1) { return a0.swap(a1); }

void f38(std::istringstream &a0, std::istringstream &a1) {
  return std::swap(a0, a1);
}

std::stringstream &f39(std::stringstream &a0, std::stringstream &&a1) {
  return a0 = std::move(a1);
}

void f40(std::stringstream &a0, std::stringstream &a1) { return a0.swap(a1); }

void f41(std::stringstream &a0, std::stringstream &a1) {
  return std::swap(a0, a1);
}

std::stringbuf &f42(std::stringbuf &a0, std::stringbuf &&a1) {
  return a0 = std::move(a1);
}

void f43(std::stringbuf &a0, std::stringbuf &a1) { return a0.swap(a1); }

void f44(std::stringbuf &a0, std::stringbuf &a1) { return std::swap(a0, a1); }
