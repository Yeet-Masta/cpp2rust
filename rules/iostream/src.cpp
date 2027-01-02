// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <iostream>
#include <string>

using t1 = std::basic_ostream<char>;
using t2 = std::basic_ostream<char> &;
using t3 = std::basic_ostream<char> *;
using t4 = std::basic_istream<char>;
using t5 = std::basic_istream<char> &;
using t6 = std::basic_istream<char> *;
using t7 = std::basic_iostream<char>;
using t8 = std::basic_iostream<char> &;
using t9 = std::basic_iostream<char> *;
using t10 = std::basic_ios<char>;
using t11 = std::basic_ios<char> &;
using t12 = std::basic_ios<char> *;
using t13 = std::ios_base;
using t14 = std::ios_base &;
using t15 = std::ios_base *;

#if defined(__linux__)
using t20 = std::_Ios_Openmode;
using t21 = std::_Ios_Fmtflags;
using t22 = std::_Ios_Iostate;
using t23 = std::_Ios_Seekdir;
using t24 = std::fpos<std::mbstate_t>;
#endif

std::ostream &f1() { return std::cout; }

std::ostream &f2() { return std::cerr; }

std::ostream &f3() { return std::clog; }

std::istream &f4() { return std::cin; }

std::ostream &f5(std::ostream &a0, bool a1) { return a0 << a1; }

std::ostream &f6(std::ostream &a0, short a1) { return a0 << a1; }

std::ostream &f7(std::ostream &a0, unsigned short a1) { return a0 << a1; }

std::ostream &f8(std::ostream &a0, int a1) { return a0 << a1; }

std::ostream &f9(std::ostream &a0, unsigned int a1) { return a0 << a1; }

std::ostream &f10(std::ostream &a0, long a1) { return a0 << a1; }

std::ostream &f11(std::ostream &a0, unsigned long a1) { return a0 << a1; }

std::ostream &f12(std::ostream &a0, long long a1) { return a0 << a1; }

std::ostream &f13(std::ostream &a0, unsigned long long a1) { return a0 << a1; }

std::ostream &f14(std::ostream &a0, float a1) { return a0 << a1; }

std::ostream &f15(std::ostream &a0, double a1) { return a0 << a1; }

std::ostream &f16(std::ostream &a0, long double a1) { return a0 << a1; }

std::ostream &f17(std::ostream &a0, char a1) { return a0 << a1; }

std::ostream &f18(std::ostream &a0, signed char a1) { return a0 << a1; }

std::ostream &f19(std::ostream &a0, unsigned char a1) { return a0 << a1; }

std::ostream &f20(std::ostream &a0, const char *a1) { return a0 << a1; }

std::ostream &f21(std::ostream &a0, const signed char *a1) { return a0 << a1; }

std::ostream &f22(std::ostream &a0, const unsigned char *a1) {
  return a0 << a1;
}

std::ostream &f23(std::ostream &a0, const void *a1) { return a0 << a1; }

std::ostream &f24(std::ostream &a0, const std::string &a1) { return a0 << a1; }

std::ostream &f25(std::ostream &a0) { return a0 << std::hex; }

std::ostream &f26(std::ostream &a0) { return a0 << std::dec; }

std::ostream &f27(std::ostream &a0) { return a0 << std::oct; }

std::ostream &f28(std::ostream &a0) { return a0 << std::fixed; }

std::ostream &f29(std::ostream &a0) { return a0 << std::scientific; }

std::ostream &f30(std::ostream &a0) { return a0 << std::hexfloat; }

std::ostream &f31(std::ostream &a0) { return a0 << std::defaultfloat; }

std::ostream &f32(std::ostream &a0) { return a0 << std::left; }

std::ostream &f33(std::ostream &a0) { return a0 << std::right; }

std::ostream &f34(std::ostream &a0) { return a0 << std::internal; }

std::ostream &f35(std::ostream &a0) { return a0 << std::boolalpha; }

std::ostream &f36(std::ostream &a0) { return a0 << std::noboolalpha; }

std::ostream &f37(std::ostream &a0) { return a0 << std::showpos; }

std::ostream &f38(std::ostream &a0) { return a0 << std::noshowpos; }

std::ostream &f39(std::ostream &a0) { return a0 << std::showbase; }

std::ostream &f40(std::ostream &a0) { return a0 << std::noshowbase; }

std::ostream &f41(std::ostream &a0) { return a0 << std::showpoint; }

std::ostream &f42(std::ostream &a0) { return a0 << std::noshowpoint; }

std::ostream &f43(std::ostream &a0) { return a0 << std::uppercase; }

std::ostream &f44(std::ostream &a0) { return a0 << std::nouppercase; }

std::ostream &f45(std::ostream &a0) { return a0 << std::skipws; }

std::ostream &f46(std::ostream &a0) { return a0 << std::noskipws; }

std::ostream &f47(std::ostream &a0) { return a0 << std::unitbuf; }

std::ostream &f48(std::ostream &a0) { return a0 << std::nounitbuf; }

std::istream &f49(std::istream &a0) { return a0 >> std::hex; }

std::istream &f50(std::istream &a0) { return a0 >> std::dec; }

std::istream &f51(std::istream &a0) { return a0 >> std::oct; }

std::istream &f52(std::istream &a0) { return a0 >> std::fixed; }

std::istream &f53(std::istream &a0) { return a0 >> std::scientific; }

std::istream &f54(std::istream &a0) { return a0 >> std::hexfloat; }

std::istream &f55(std::istream &a0) { return a0 >> std::defaultfloat; }

std::istream &f56(std::istream &a0) { return a0 >> std::left; }

std::istream &f57(std::istream &a0) { return a0 >> std::right; }

std::istream &f58(std::istream &a0) { return a0 >> std::internal; }

std::istream &f59(std::istream &a0) { return a0 >> std::boolalpha; }

std::istream &f60(std::istream &a0) { return a0 >> std::noboolalpha; }

std::istream &f61(std::istream &a0) { return a0 >> std::showpos; }

std::istream &f62(std::istream &a0) { return a0 >> std::noshowpos; }

std::istream &f63(std::istream &a0) { return a0 >> std::showbase; }

std::istream &f64(std::istream &a0) { return a0 >> std::noshowbase; }

std::istream &f65(std::istream &a0) { return a0 >> std::showpoint; }

std::istream &f66(std::istream &a0) { return a0 >> std::noshowpoint; }

std::istream &f67(std::istream &a0) { return a0 >> std::uppercase; }

std::istream &f68(std::istream &a0) { return a0 >> std::nouppercase; }

std::istream &f69(std::istream &a0) { return a0 >> std::skipws; }

std::istream &f70(std::istream &a0) { return a0 >> std::noskipws; }

std::istream &f71(std::istream &a0) { return a0 >> std::unitbuf; }

std::istream &f72(std::istream &a0) { return a0 >> std::nounitbuf; }

std::ostream &f73(std::ostream &a0) { return a0 << std::endl; }

std::ostream &f74(std::ostream &a0) { return a0 << std::flush; }

std::ostream &f75(std::ostream &a0) { return a0 << std::ends; }

std::ostream &f76(std::ostream &a0) { return std::endl(a0); }

std::istream &f77(std::istream &a0) { return a0 >> std::ws; }

std::istream &f78(std::istream &a0, bool &a1) { return a0 >> a1; }

std::istream &f79(std::istream &a0, short &a1) { return a0 >> a1; }

std::istream &f80(std::istream &a0, unsigned short &a1) { return a0 >> a1; }

std::istream &f81(std::istream &a0, int &a1) { return a0 >> a1; }

std::istream &f82(std::istream &a0, unsigned int &a1) { return a0 >> a1; }

std::istream &f83(std::istream &a0, long &a1) { return a0 >> a1; }

std::istream &f84(std::istream &a0, unsigned long &a1) { return a0 >> a1; }

std::istream &f85(std::istream &a0, long long &a1) { return a0 >> a1; }

std::istream &f86(std::istream &a0, unsigned long long &a1) { return a0 >> a1; }

std::istream &f87(std::istream &a0, float &a1) { return a0 >> a1; }

std::istream &f88(std::istream &a0, double &a1) { return a0 >> a1; }

std::istream &f89(std::istream &a0, long double &a1) { return a0 >> a1; }

std::istream &f90(std::istream &a0, char &a1) { return a0 >> a1; }

std::istream &f91(std::istream &a0, signed char &a1) { return a0 >> a1; }

std::istream &f92(std::istream &a0, unsigned char &a1) { return a0 >> a1; }

std::istream &f93(std::istream &a0, std::string &a1) { return a0 >> a1; }

std::istream &f94(std::istream &a0, std::string &a1) {
  return std::getline(a0, a1);
}

std::istream &f95(std::istream &a0, std::string &a1, char a2) {
  return std::getline(a0, a1, a2);
}

std::ostream &f96(std::ostream &a0, char a1) { return a0.put(a1); }

std::ostream &f97(std::ostream &a0, const char *a1, std::streamsize a2) {
  return a0.write(a1, a2);
}

std::ostream &f98(std::ostream &a0) { return a0.flush(); }

int f99(std::istream &a0) { return a0.get(); }

std::istream &f100(std::istream &a0, char &a1) { return a0.get(a1); }

int f101(std::istream &a0) { return a0.peek(); }

std::istream &f102(std::istream &a0) { return a0.unget(); }

std::istream &f103(std::istream &a0, char a1) { return a0.putback(a1); }

std::istream &f104(std::istream &a0, std::streamsize a1, int a2) {
  return a0.ignore(a1, a2);
}

std::istream &f189(std::istream &a0) { return a0.ignore(); }

std::istream &f190(std::istream &a0, std::streamsize a1) {
  return a0.ignore(a1);
}

std::istream &f105(std::istream &a0, char *a1, std::streamsize a2) {
  return a0.getline(a1, a2);
}

std::istream &f106(std::istream &a0, char *a1, std::streamsize a2, char a3) {
  return a0.getline(a1, a2, a3);
}

std::istream &f107(std::istream &a0, char *a1, std::streamsize a2) {
  return a0.get(a1, a2);
}

std::istream &f108(std::istream &a0, char *a1, std::streamsize a2, char a3) {
  return a0.get(a1, a2, a3);
}

std::istream &f109(std::istream &a0, char *a1, std::streamsize a2) {
  return a0.read(a1, a2);
}

std::streamsize f110(const std::istream &a0) { return a0.gcount(); }

bool f111(const std::ios &a0) { return a0.good(); }

bool f112(const std::ios &a0) { return a0.eof(); }

bool f113(const std::ios &a0) { return a0.fail(); }

bool f114(const std::ios &a0) { return a0.bad(); }

bool f115(const std::ios &a0) { return a0.operator bool(); }

bool f116(const std::ios &a0) { return !a0; }

char f117(const std::ios &a0) { return a0.fill(); }

char f118(std::ios &a0, char a1) { return a0.fill(a1); }

std::streamsize f119(const std::ios_base &a0) { return a0.width(); }

std::streamsize f120(std::ios_base &a0, std::streamsize a1) {
  return a0.width(a1);
}

std::streamsize f121(const std::ios_base &a0) { return a0.precision(); }

std::streamsize f122(std::ios_base &a0, std::streamsize a1) {
  return a0.precision(a1);
}

bool f123(bool a0) { return std::ios_base::sync_with_stdio(a0); }

std::ostream *f124(std::ios &a0, std::ostream *a1) { return a0.tie(a1); }

#if defined(__linux__)
std::ios_base::openmode f125() { return std::ios_base::app; }

std::ios_base::openmode f126() { return std::ios_base::ate; }

std::ios_base::openmode f127() { return std::ios_base::binary; }

std::ios_base::openmode f128() { return std::ios_base::in; }

std::ios_base::openmode f129() { return std::ios_base::out; }

std::ios_base::openmode f130() { return std::ios_base::trunc; }

std::ios_base::openmode f131(std::ios_base::openmode a0,
                             std::ios_base::openmode a1) {
  return a0 | a1;
}

std::ios_base::openmode f132(std::ios_base::openmode a0,
                             std::ios_base::openmode a1) {
  return a0 & a1;
}

std::ios_base::openmode f133(std::ios_base::openmode a0) { return ~a0; }

const std::ios_base::openmode &f134(std::ios_base::openmode &a0,
                                    std::ios_base::openmode a1) {
  return a0 |= a1;
}

std::ios_base::iostate f135() { return std::ios_base::goodbit; }

std::ios_base::iostate f136() { return std::ios_base::badbit; }

std::ios_base::iostate f137() { return std::ios_base::eofbit; }

std::ios_base::iostate f138() { return std::ios_base::failbit; }

std::ios_base::iostate f139(std::ios_base::iostate a0,
                            std::ios_base::iostate a1) {
  return a0 | a1;
}

std::ios_base::iostate f140(std::ios_base::iostate a0,
                            std::ios_base::iostate a1) {
  return a0 & a1;
}

std::ios_base::iostate f141(std::ios_base::iostate a0) { return ~a0; }

const std::ios_base::iostate &f142(std::ios_base::iostate &a0,
                                   std::ios_base::iostate a1) {
  return a0 |= a1;
}

std::ios_base::fmtflags f143() { return std::ios_base::boolalpha; }

std::ios_base::fmtflags f144() { return std::ios_base::dec; }

std::ios_base::fmtflags f145() { return std::ios_base::fixed; }

std::ios_base::fmtflags f146() { return std::ios_base::hex; }

std::ios_base::fmtflags f147() { return std::ios_base::internal; }

std::ios_base::fmtflags f148() { return std::ios_base::left; }

std::ios_base::fmtflags f149() { return std::ios_base::oct; }

std::ios_base::fmtflags f150() { return std::ios_base::right; }

std::ios_base::fmtflags f151() { return std::ios_base::scientific; }

std::ios_base::fmtflags f152() { return std::ios_base::showbase; }

std::ios_base::fmtflags f153() { return std::ios_base::showpoint; }

std::ios_base::fmtflags f154() { return std::ios_base::showpos; }

std::ios_base::fmtflags f155() { return std::ios_base::skipws; }

std::ios_base::fmtflags f156() { return std::ios_base::unitbuf; }

std::ios_base::fmtflags f157() { return std::ios_base::uppercase; }

std::ios_base::fmtflags f158() { return std::ios_base::adjustfield; }

std::ios_base::fmtflags f159() { return std::ios_base::basefield; }

std::ios_base::fmtflags f160() { return std::ios_base::floatfield; }

std::ios_base::fmtflags f161(std::ios_base::fmtflags a0,
                             std::ios_base::fmtflags a1) {
  return a0 | a1;
}

std::ios_base::fmtflags f162(std::ios_base::fmtflags a0,
                             std::ios_base::fmtflags a1) {
  return a0 & a1;
}

std::ios_base::fmtflags f163(std::ios_base::fmtflags a0) { return ~a0; }

const std::ios_base::fmtflags &f164(std::ios_base::fmtflags &a0,
                                    std::ios_base::fmtflags a1) {
  return a0 |= a1;
}

std::ios_base::seekdir f165() { return std::ios_base::beg; }

std::ios_base::seekdir f166() { return std::ios_base::cur; }

std::ios_base::seekdir f167() { return std::ios_base::end; }

void f168(std::ios &a0, std::ios_base::iostate a1) { return a0.setstate(a1); }

void f169(std::ios &a0, std::ios_base::iostate a1) { return a0.clear(a1); }

std::ios_base::iostate f170(const std::ios &a0) { return a0.rdstate(); }

std::ios_base::fmtflags f171(const std::ios_base &a0) { return a0.flags(); }

std::ios_base::fmtflags f172(std::ios_base &a0, std::ios_base::fmtflags a1) {
  return a0.flags(a1);
}

std::ios_base::fmtflags f173(std::ios_base &a0, std::ios_base::fmtflags a1) {
  return a0.setf(a1);
}

std::ios_base::fmtflags f174(std::ios_base &a0, std::ios_base::fmtflags a1,
                             std::ios_base::fmtflags a2) {
  return a0.setf(a1, a2);
}

void f175(std::ios_base &a0, std::ios_base::fmtflags a1) {
  return a0.unsetf(a1);
}

std::istream &f176(std::istream &a0, std::streamoff a1,
                   std::ios_base::seekdir a2) {
  return a0.seekg(a1, a2);
}

std::ostream &f177(std::ostream &a0, std::streamoff a1,
                   std::ios_base::seekdir a2) {
  return a0.seekp(a1, a2);
}

std::streampos f178(std::istream &a0) { return a0.tellg(); }

std::streampos f179(std::ostream &a0) { return a0.tellp(); }

std::istream &f180(std::istream &a0, std::streampos a1) { return a0.seekg(a1); }

std::ostream &f181(std::ostream &a0, std::streampos a1) { return a0.seekp(a1); }

std::streampos f182(std::streamoff a0) { return std::streampos(a0); }

std::streampos f183() { return std::streampos(); }

std::streamoff f184(const std::streampos &a0) {
  return a0.operator std::streamoff();
}

std::streamoff f185(const std::streampos &a0, const std::streampos &a1) {
  return a0 - a1;
}

std::streampos f186(const std::streampos &a0, std::streamoff a1) {
  return a0 + a1;
}

std::streampos f187(const std::streampos &a0, std::streamoff a1) {
  return a0 - a1;
}

bool f188(const std::streampos &a0, const std::streampos &a1) {
  return a0 == a1;
}

std::streampos &f192(std::streampos &a0, std::streamoff a1) { return a0 += a1; }

std::streampos &f193(std::streampos &a0, std::streamoff a1) { return a0 -= a1; }

#endif
