#include <cstdint>
#include <iomanip>
#include <iostream>
#include <sstream>
#include <string>
#include <vector>
struct P {
  int x;
  double y;
  friend std::ostream &operator<<(std::ostream &o, const P &p) {
    return o << '(' << p.x << ',' << p.y << ')';
  }
};
std::istream &operator>>(std::istream &i, P &p) {
  char c;
  i >> c >> p.x >> c >> p.y >> c;
  return i;
}
int side() {
  std::cout << "[side]";
  return 3;
}
template <class T> std::string str(const T &t) {
  std::ostringstream o;
  o << t;
  return o.str();
}
int main() {
  std::cout << "a " << 1 << ' ' << 2.5 << ' ' << 1.0 / 3 << ' ' << 1e10 << ' '
            << true << std::endl;
  std::cout << std::hex << 255 << ' ' << std::showbase << 255 << std::dec
            << std::noshowbase << std::setw(5) << 7 << std::left << std::setw(4)
            << 8 << "|" << std::right << "\n";
  std::cout << std::fixed << std::setprecision(2) << 3.14159 << ' '
            << std::scientific << 31415.9 << std::defaultfloat << ' '
            << std::setprecision(6) << 2.0 << "\n";
  std::cout << std::boolalpha << true << false << std::noboolalpha << true
            << std::setfill('*') << std::setw(6) << -42 << std::internal
            << std::setw(6) << -42 << std::setfill(' ') << "\n";
  P p{1, 2.5};
  std::cout << p << P{3, 4} << side() << "\n";
  int8_t i8 = 65;
  uint8_t u8 = 66;
  std::cout << i8 << u8 << (int)i8 << '\n';
  std::ostringstream o;
  o << "n=" << 5 << p;
  std::string s = o.str();
  std::cout << s << s.size() << '\n';
  o.str("");
  o << "z";
  std::cout << o.str() << str(12) << str(P{9, 8}) << "\n";
  std::istringstream in("12 abc 3.5 (7,8.5) x");
  int a;
  std::string w;
  double d;
  P q;
  char c;
  in >> a >> w >> d >> q >> c;
  std::cout << a << w << d << q << c << in.good() << in.eof() << "\n";
  int z = 1;
  if (!(in >> z))
    std::cout << "fail " << in.fail() << in.eof() << z << "\n";
  std::stringstream ss;
  ss << "l1\nl2 a,b,c\n\nend";
  std::string line;
  int n = 0;
  while (std::getline(ss, line)) {
    std::cout << n++ << ':' << line << ';';
  }
  std::cout << '\n';
  std::stringstream cs("a,b,,c");
  std::vector<std::string> parts;
  while (std::getline(cs, line, ','))
    parts.push_back(line);
  for (auto &x : parts)
    std::cout << '<' << x << '>';
  std::cout << parts.size() << std::endl;
  int sum = 0, v;
  std::istringstream nums("1 2 3 4 five");
  while (nums >> v)
    sum += v;
  std::cout << sum << ' ' << nums.eof() << nums.fail();
  nums.clear();
  nums >> w;
  std::cout << w << "\n";
  std::ostream &os = std::cout;
  os << "ref " << std::string("s") << " " << w.c_str() << '\n';
  if (std::cout)
    std::cout << "ok" << std::flush << "\n";
  std::cerr << "err" << 1 << "\n";
  std::cout.put('x').write("hello", 3)
      << std::cout.width() << std::cout.precision() << "\n";
  auto f = std::cout.flags();
  std::cout << std::hex << 16 << ' ';
  std::cout.flags(f);
  std::cout << 16 << "\n";
  std::cout.setf(std::ios::fixed, std::ios::floatfield);
  std::cout.precision(1);
  std::cout << 2.25 << "\n";
  const void *np = nullptr;
  std::cout << np << "\n";
  long long big = -9000000000LL;
  unsigned long ul = ~0ul;
  std::cout << big << ' ' << ul << "\n";
}
