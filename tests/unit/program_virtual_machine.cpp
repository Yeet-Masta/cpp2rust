// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <algorithm>
#include <array>
#include <bitset>
#include <cstdint>
#include <cstdio>
#include <functional>
#include <iomanip>
#include <iostream>
#include <map>
#include <memory>
#include <sstream>
#include <stdexcept>
#include <string>
#include <typeindex>
#include <typeinfo>
#include <vector>
enum class Op : std::uint8_t {
  Push,
  Add,
  Sub,
  Mul,
  Jmp,
  Jz,
  Load,
  Store,
  Print,
  Call,
  Ret,
  Halt
};
std::ostream &operator<<(std::ostream &os, Op o) {
  static constexpr const char *n[] = {"push",  "add",  "sub",  "mul",
                                      "jmp",   "jz",   "load", "store",
                                      "print", "call", "ret",  "halt"};
  return os << n[static_cast<int>(o)];
}
struct Insn {
  Op op;
  std::int32_t arg = 0;
};
class VmError : public std::runtime_error {
  size_t pc_;

public:
  VmError(const std::string &m, size_t pc)
      : std::runtime_error(m + " at " + std::to_string(pc)), pc_(pc) {}
  size_t pc() const noexcept { return pc_; }
};
class Vm {
  std::vector<std::int64_t> st_;
  std::vector<size_t> calls_;
  std::array<std::int64_t, 8> mem_{};
  std::ostream &out_;
  using Handler = void (Vm::*)(std::int32_t);
  static const std::array<Handler, 12> table_;
  size_t pc_ = 0;
  bool run_ = true;
  std::int64_t pop() {
    if (st_.empty())
      throw VmError("underflow", pc_);
    auto v = st_.back();
    st_.pop_back();
    return v;
  }
  template <class F> void bin(std::int32_t) {
    auto b = pop(), a = pop();
    st_.push_back(F{}(a, b));
  }
  void push(std::int32_t a) { st_.push_back(a); }
  void jmp(std::int32_t a) { pc_ = a; }
  void jz(std::int32_t a) {
    if (!pop())
      pc_ = a;
  }
  void load(std::int32_t a) { st_.push_back(mem_.at(a)); }
  void store(std::int32_t a) { mem_.at(a) = pop(); }
  void print(std::int32_t) { out_ << pop() << ' '; }
  void call(std::int32_t a) {
    calls_.push_back(pc_);
    pc_ = a;
  }
  void ret(std::int32_t) {
    pc_ = calls_.back();
    calls_.pop_back();
  }
  void halt(std::int32_t) { run_ = false; }

public:
  explicit Vm(std::ostream &o) : out_(o) {}
  void exec(const std::vector<Insn> &p) {
    for (pc_ = 0, run_ = true; run_ && pc_ < p.size();) {
      auto [op, arg] = p[pc_++];
      (this->*table_[static_cast<size_t>(op)])(arg);
    }
  }
};
const std::array<Vm::Handler, 12> Vm::table_ = {&Vm::push,
                                                &Vm::bin<std::plus<>>,
                                                &Vm::bin<std::minus<>>,
                                                &Vm::bin<std::multiplies<>>,
                                                &Vm::jmp,
                                                &Vm::jz,
                                                &Vm::load,
                                                &Vm::store,
                                                &Vm::print,
                                                &Vm::call,
                                                &Vm::ret,
                                                &Vm::halt};
std::vector<Insn> assemble(std::istream &in) {
  std::map<std::string, Op> ops;
  for (int i = 0; i <= int(Op::Halt); ++i) {
    std::ostringstream os;
    os << Op(i);
    ops[os.str()] = Op(i);
  }
  std::map<std::string, int> labels;
  std::vector<std::pair<size_t, std::string>> fix;
  std::vector<Insn> p;
  std::string line;
  int no = 0;
  while (std::getline(in, line)) {
    ++no;
    if (auto c = line.find(';'); c != line.npos)
      line.erase(c);
    std::istringstream ls(line);
    std::string w;
    if (!(ls >> w))
      continue;
    if (w.back() == ':') {
      labels[w.substr(0, w.size() - 1)] = int(p.size());
      continue;
    }
    auto it = ops.find(w);
    if (it == ops.end())
      throw std::invalid_argument("line " + std::to_string(no) + ": " + w);
    Insn in{it->second};
    if (std::string a; ls >> a) {
      size_t used = 0;
      try {
        in.arg = std::stoi(a, &used, 0);
      } catch (std::invalid_argument &) {
        fix.emplace_back(p.size(), a);
      }
    }
    p.push_back(in);
  }
  for (auto &[i, l] : fix)
    p[i].arg = labels.at(l);
  return p;
}
class Registry {
  std::map<std::type_index, std::function<std::string(const void *)>> f_;

public:
  template <class T, class F> Registry &reg(F f) {
    f_[typeid(T)] = [f](const void *p) {
      return f(*static_cast<const T *>(p));
    };
    return *this;
  }
  template <class T> std::string show(const T &t) const {
    auto it = f_.find(typeid(T));
    return it == f_.end() ? "?" : it->second(&t);
  }
};
uint32_t crc(const std::string &s) {
  static const auto t = [] {
    std::array<uint32_t, 256> a{};
    for (uint32_t i = 0; i < 256; ++i) {
      uint32_t c = i;
      for (int k = 0; k < 8; ++k)
        c = c & 1 ? 0xEDB88320u ^ (c >> 1) : c >> 1;
      a[i] = c;
    }
    return a;
  }();
  uint32_t c = ~0u;
  for (unsigned char ch : s)
    c = t[(c ^ ch) & 0xFF] ^ (c >> 8);
  return ~c;
}
int main() {
  std::istringstream src(R"(
  push 5
  store 0        ; n
  push 1
  store 1
loop: 
  load 0
  jz done
  load 1
  load 0
  mul
  store 1
  load 0
  push 0x1
  sub
  store 0
  jmp loop
done:
  load 1
  print
  call f
  halt
f:
  push 7
  print
  ret
)");
  auto p = assemble(src);
  std::ostringstream out;
  Vm vm(out);
  vm.exec(p);
  std::cout << p.size() << ' ' << out.str() << p[0].op << p.back().op << '\n';
  try {
    vm.exec({{Op::Add}});
  } catch (const VmError &e) {
    std::cout << e.what() << ' ' << e.pc() << '\n';
  }
  try {
    std::istringstream bad("push 1\nfoo");
    assemble(bad);
  } catch (const std::exception &e) {
    std::cout << e.what() << '\n';
  }
  Registry r;
  r.reg<int>([](int i) {
     return "int " + std::to_string(i);
   }).reg<std::string>([](const std::string &s) { return '"' + s + '"'; });
  std::cout << r.show(4) << r.show(std::string("s")) << r.show(2.0) << '\n';
  std::cout << std::hex << std::setw(8) << std::setfill('0') << crc("123456789")
            << std::dec << ' ' << std::bitset<8>(0xA5) << '\n';
}
