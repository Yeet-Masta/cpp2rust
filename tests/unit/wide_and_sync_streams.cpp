// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Streams of wide characters, synchronized ones, and the state of a stream.

#include <codecvt>
#include <cstdio>
#include <fstream>
#include <iomanip>
#include <iostream>
#include <iterator>
#include <locale>
#include <sstream>
#include <string>
#include <syncstream>
#include <vector>
struct Tag {
  int v;
};
std::ostream &operator<<(std::ostream &o, const Tag &t) {
  return o << '<' << t.v << '>';
}
struct MyStream : std::ostringstream {
  int n = 5;
  template <class T> MyStream &put2(const T &t) {
    *this << t << t;
    return *this;
  }
};
static int events[3];
void onevent(std::ios_base::event e, std::ios_base &, int i) { events[e] += i; }
struct Kinds : std::ctype<char> {
  static const mask *table() {
    static std::vector<mask> t(classic_table(), classic_table() + table_size);
    t[','] |= space;
    return t.data();
  }
  Kinds() : std::ctype<char>(table()) {}
};
int main() {
  std::wostringstream w;
  w << L"wide " << 12 << L' ' << 2.5 << std::boolalpha << true << "narrow"
    << std::wstring(L"str") << std::hex << 255;
  std::wstring ws = w.str();
  for (wchar_t c : ws)
    std::cout << char(c);
  std::cout << "\n";
  std::wistringstream wi(L"12 abc 3.5");
  int a;
  std::wstring word;
  double d;
  wi >> a >> word >> d;
  std::cout << a << word.size() << d << wi.eof() << "\n";
  {
    std::osyncstream s(std::cout);
    s << "sync " << 1;
    s << "\n";
  }
  {
    MyStream m;
    m.put2(3).put2('x');
    std::cout << m.str() << m.n << "\n";
  }
  {
    std::ostringstream o;
    int i = std::ios_base::xalloc();
    o.iword(i) = 4;
    o.pword(i) = &o;
    o.register_callback(onevent, 3);
    o.imbue(std::locale::classic());
    std::ostringstream p;
    p.copyfmt(o);
    std::cout << p.iword(i) << (p.pword(i) == &o) << "\n";
  }
  std::cout << events[0] << events[1] << events[2] << "\n";
  {
    std::istringstream i("a,b c");
    i.imbue(std::locale(std::locale(), new Kinds));
    std::string x, y, z;
    i >> x >> y >> z;
    std::cout << x << '-' << y << '-' << z << "\n";
  }
  {
    std::istringstream i("1 2 3 4");
    std::vector<int> v{std::istream_iterator<int>(i), {}};
    std::copy(v.begin(), v.end(), std::ostream_iterator<int>(std::cout, ";"));
    std::cout << "\n";
    std::istringstream j("raw\nbytes");
    std::string all{std::istreambuf_iterator<char>(j), {}};
    std::cout << all.size() << "\n";
  }
  {
    std::istringstream i("x 12");
    i.exceptions(std::ios::failbit);
    int n;
    try {
      i >> n;
    } catch (const std::ios_base::failure &e) {
      std::cout << "fail " << i.rdstate() << "\n";
    }
    i.clear();
    std::string s;
    i >> s >> n;
    std::cout << s << n << "\n";
  }
  {
    std::wstring_convert<std::codecvt_utf8<wchar_t>> c;
    std::string u = c.to_bytes(L"h\u00e9\u20ac");
    std::cout << u << ' ' << u.size() << ' ' << c.from_bytes(u).size() << "\n";
  }
  {
    std::wofstream f("test_wide_streams.txt");
    f << L"abc " << 5 << L"\nsecond";
  }
  {
    std::wifstream f("test_wide_streams.txt");
    std::wstring l;
    std::getline(f, l);
    std::cout << l.size();
    std::getline(f, l);
    std::cout << l.size() << f.eof() << "\n";
  }
  {
    std::stringstream s;
    s << "abcdef";
    s.seekp(2);
    s << "XY";
    s.seekg(-2, std::ios::end);
    char b[3] = {};
    s.read(b, 2);
    std::cout << s.str() << b << s.gcount() << "\n";
    s.ignore(5);
    std::cout << s.eof() << s.gcount() << "\n";
  }
  {
    std::istringstream i("line one\nline two\n\nx");
    char b[20];
    i.getline(b, 20);
    std::cout << b << i.gcount();
    i.get(b, 5);
    std::cout << b << i.gcount() << char(i.peek());
    i.ignore(100, '\n');
    i.getline(b, 20);
    std::cout << '[' << b << ']' << i.good();
    char c;
    i.get(c);
    std::cout << c << i.get() << i.fail() << i.eof() << "\n";
  }
  {
    std::string s = "  spaced";
    std::istringstream i(s);
    i >> std::noskipws;
    char c;
    i >> c;
    std::cout << '[' << c << ']';
    i >> std::ws;
    i >> c;
    std::cout << c << i.tellg();
    i.putback('Z');
    i.unget();
    std::cout << i.good() << i.bad() << "\n";
  }
  {
    std::ostringstream o;
    o << (const char *)nullptr;
    std::cout << o.bad() << "\n";
  }
  {
    short sh;
    std::istringstream i("99999 -5 0x");
    i >> sh;
    std::cout << sh << i.fail();
    i.clear();
    unsigned u;
    i >> u;
    std::cout << ' ' << u << i.fail() << "\n";
  }
  {
    std::cout << (void *)0x1234 << ' ' << 'a' << (signed char)'b'
              << (unsigned char)'c' << ' ' << short(-3) << ' ' << 1ull << ' '
              << nullptr << ' ' << 1.0L / 3 << "\n";
    void *p;
    std::istringstream i("0x1f");
    i >> p;
    std::cout << p << "\n";
  }
  {
    std::cout << std::setw(6) << Tag{7} << '|' << std::showpos << 5
              << std::noshowpos << ' ' << std::uppercase << std::hex << 0xabc
              << std::nouppercase << std::dec << ' ' << std::setprecision(3)
              << 3.14159 << ' ' << std::fixed << 2.0 << std::defaultfloat
              << std::setprecision(6) << "\n";
  }
  {
    std::wcout << L"wide console " << 3 << std::endl;
  }
  {
    std::locale l;
    std::cout << std::use_facet<std::numpunct<char>>(l).decimal_point()
              << std::has_facet<std::ctype<wchar_t>>(l)
              << (l == std::locale::classic())
              << std::use_facet<std::collate<char>>(l).compare("a", "a" + 1,
                                                               "b", "b" + 1)
              << "\n";
    try {
      std::locale bad("no_SUCH");
    } catch (const std::runtime_error &e) {
      std::cout << "no locale\n";
    }
  }
  {
    std::filebuf fb;
    std::cout << (fb.open("test_wide_streams.txt", std::ios::in) != nullptr)
              << char(fb.sgetc()) << fb.in_avail()
              << fb.pubseekoff(0, std::ios::end) << "\n";
    std::cout << (fb.close() == &fb) << fb.is_open() << "\n";
  }
  std::remove("test_wide_streams.txt");
  std::cerr << "";
  std::cout << std::flush;
}
