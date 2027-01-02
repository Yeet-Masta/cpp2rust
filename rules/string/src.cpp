// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <iterator>
#include <streambuf>
#include <string>

using t1 = std::string;
using t4 = std::basic_string<char>;
typedef std::string::size_type t3;
using t5 = std::string::reference;
using t6 = std::string::const_reference;
typedef std::string::value_type t7;

std::string f1(const std::string &s, std::size_t pos, std::size_t count) {
  return s.substr(pos, count);
}

std::size_t f2(const std::string &s) { return s.size(); }

std::string f3(const std::string &a, const char *b) { return a + b; }

std::string &f4(std::string &s, const char *p, std::size_t n) {
  return s.append(p, n);
}

const char *f5(const std::string &s) { return s.c_str(); }

std::string f7(const char *s, std::size_t n) { return std::string(s, n); }

std::string f9(std::size_t n, char ch) { return std::string(n, ch); }

std::string f10(const char *s) { return std::string(s); }

const char *f11(const std::string &o) { return o.data(); }

std::string::iterator f12(std::string &s) { return s.begin(); }

void f13(std::string &s, std::size_t n) { return s.resize(n); }

std::string &f14(std::string &s, std::size_t pos, std::size_t count,
                 const char *p, std::size_t n) {
  return s.replace(pos, count, p, n);
}

std::string::iterator f15(std::string &s) { return s.end(); }

std::size_t f16(const std::string &s, const char *chars) {
  return s.find_last_of(chars);
}

std::string f17(std::string &&a0, const char *a1) { return std::move(a0) + a1; }

bool f18(const std::string &a, const char *b) { return a == b; }

std::size_t f19(const std::string &s) { return s.length(); }

std::string &f21(std::string &s, std::size_t n, char c) {
  return s.append(n, c);
}

bool f22(const std::string &s) { return s.empty(); }

std::string f23() { return std::string(); }

void f24(std::string &o) { return o.clear(); }

void f41(std::string &o, char c) { return o.push_back(c); }

void f25(std::string &o) { return o.shrink_to_fit(); }

char &f26(std::string &o, std::size_t idx) { return o.at(idx); }

std::string f27(const std::string &o) { return std::string(o); }

std::string f28(std::string &&o) { return std::string(std::move(o)); }

std::string &f29(std::string &dst, const std::string &src) { return dst = src; }

std::string &f30(std::string &dst, std::string &&src) {
  return dst = std::move(src);
}

std::size_t f32(const std::string &a0, const char *a1, std::size_t a2) {
  return a0.find(a1, a2);
}

std::string f33(int v) { return std::to_string(v); }

std::string f34(long v) { return std::to_string(v); }

std::string f35(long long v) { return std::to_string(v); }

std::string f36(unsigned v) { return std::to_string(v); }

std::string f37(unsigned long v) { return std::to_string(v); }

std::string f38(unsigned long long v) { return std::to_string(v); }

std::size_t f42() { return std::string::npos; }

std::string f43(const std::string &a, const std::string &b) { return a + b; }

std::string f44(std::string &&a, const std::string &b) {
  return std::move(a) + b;
}

std::string f45(const std::string &a, std::string &&b) {
  return a + std::move(b);
}

std::string f46(std::string &&a, std::string &&b) {
  return std::move(a) + std::move(b);
}

std::string f47(const char *a, const std::string &b) { return a + b; }

std::string f48(const char *a, std::string &&b) { return a + std::move(b); }

std::string f49(const std::string &a, char b) { return a + b; }

std::string f50(std::string &&a, char b) { return std::move(a) + b; }

std::string f51(char a, const std::string &b) { return a + b; }

std::string f52(char a, std::string &&b) { return a + std::move(b); }

std::string &f53(std::string &s, const std::string &t) { return s += t; }

std::string &f54(std::string &s, const char *t) { return s += t; }

std::string &f55(std::string &s, char c) { return s += c; }

std::string &f56(std::string &s, const std::string &t) { return s.append(t); }

std::string &f57(std::string &s, const char *t) { return s.append(t); }

std::string &f58(std::string &s, const char *t) { return s = t; }

std::string &f59(std::string &s, char c) { return s = c; }

bool f60(const std::string &a, const std::string &b) { return a == b; }

int f61(const std::string &a, const std::string &b) { return a.compare(b); }

int f62(const std::string &a, const char *b) { return a.compare(b); }

std::size_t f63(const std::string &s, char c, std::size_t pos) {
  return s.find(c, pos);
}

std::size_t f64(const std::string &s, const std::string &t, std::size_t pos) {
  return s.find(t, pos);
}

std::size_t f65(const std::string &s, char c, std::size_t pos) {
  return s.rfind(c, pos);
}

std::size_t f66(const std::string &s, const std::string &t, std::size_t pos) {
  return s.rfind(t, pos);
}

std::size_t f67(const std::string &s, const char *t, std::size_t pos) {
  return s.rfind(t, pos);
}

void f68(std::string &s) { return s.pop_back(); }

char &f69(std::string &s) { return s.back(); }

const char &f70(const std::string &s) { return s.back(); }

char &f71(std::string &s) { return s.front(); }

const char &f72(const std::string &s) { return s.front(); }

std::string &f73(std::string &s, std::size_t pos, std::size_t n) {
  return s.erase(pos, n);
}

std::string &f74(std::string &s, std::size_t pos, const std::string &t) {
  return s.insert(pos, t);
}

std::string &f75(std::string &s, std::size_t pos, const char *t) {
  return s.insert(pos, t);
}

void f76(std::string &s, std::size_t n) { return s.reserve(n); }

std::string::const_iterator f84(const std::string &s) { return s.begin(); }

std::string::const_iterator f85(const std::string &s) { return s.end(); }

std::string::const_iterator f86(const std::string &s) { return s.cbegin(); }

std::string::const_iterator f87(const std::string &s) { return s.cend(); }

std::string f88(const std::allocator<char> &a0) { return std::string(a0); }

std::string f89(const std::string &a0, const std::allocator<char> &a1) {
  return std::string(a0, a1);
}

std::string f90(std::string &&a0, const std::allocator<char> &a1) {
  return std::string(std::move(a0), a1);
}

std::size_t f91(const std::string &s) { return s.capacity(); }

void f92(std::string &s) { return s.reserve(); }
