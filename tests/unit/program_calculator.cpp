// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// A tokenizer, a compiler and a bytecode machine.
// A tokenizer, a bytecode machine and a report writer.
#include <array>
#include <bitset>
#include <cctype>
#include <charconv>
#include <cmath>
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <iomanip>
#include <iostream>
#include <map>
#include <memory>
#include <sstream>
#include <stack>
#include <string>
#include <string_view>
#include <system_error>
#include <unordered_map>
#include <variant>
#include <vector>
using namespace std::literals;
enum class Op : std::uint8_t {
  push,
  add,
  sub,
  mul,
  div,
  pow,
  neg,
  load,
  store,
  call,
  halt
};
struct Instr {
  Op op;
  union {
    double number;
    std::uint32_t slot;
    struct {
      std::uint16_t fn, argc;
    } target;
  };
  static Instr with(double n) {
    Instr i;
    i.op = Op::push;
    i.number = n;
    return i;
  }
  static Instr on(Op op, std::uint32_t s = 0) {
    Instr i;
    i.op = op;
    i.slot = s;
    return i;
  }
};
struct SyntaxError : std::runtime_error {
  std::size_t where;
  SyntaxError(const std::string &what, std::size_t where)
      : std::runtime_error(what + " at " + std::to_string(where)),
        where(where) {}
};
struct Token {
  enum Kind { number, name, op, end } kind;
  std::string_view text;
  double value = 0;
  std::size_t pos = 0;
};
class Lexer {
  std::string_view src_;
  std::size_t pos_ = 0;

public:
  explicit Lexer(std::string_view s) : src_(s) {}
  Token next() {
    while (pos_ < src_.size() && std::isspace((unsigned char)src_[pos_]))
      ++pos_;
    auto start = pos_;
    if (pos_ == src_.size())
      return {Token::end, {}, 0, start};
    char c = src_[pos_];
    if (std::isdigit((unsigned char)c) || c == '.') {
      double v;
      auto [ptr, ec] =
          std::from_chars(src_.data() + pos_, src_.data() + src_.size(), v);
      if (ec != std::errc{})
        throw SyntaxError("bad number", start);
      pos_ = ptr - src_.data();
      return {Token::number, src_.substr(start, pos_ - start), v, start};
    }
    if (std::isalpha((unsigned char)c)) {
      while (pos_ < src_.size() && std::isalnum((unsigned char)src_[pos_]))
        ++pos_;
      return {Token::name, src_.substr(start, pos_ - start), 0, start};
    }
    if ("+-*/^()=,"sv.find(c) == std::string_view::npos)
      throw SyntaxError("unexpected '"s + c + "'", start);
    return {Token::op, src_.substr(pos_++, 1), 0, start};
  }
};
class Machine {
  std::vector<double> globals_;
  std::map<std::string, std::uint32_t, std::less<>> slots_;
  using Fn = double (*)(const double *, int);
  static constexpr std::array<std::pair<std::string_view, Fn>, 3> functions{{
      {"sqrt", [](const double *a, int) { return std::sqrt(a[0]); }},
      {"max",
       [](const double *a, int n) {
         double m = a[0];
         for (int i = 1; i < n; ++i)
           m = a[i] > m ? a[i] : m;
         return m;
       }},
      {"hypot", [](const double *a, int) { return std::hypot(a[0], a[1]); }},
  }};
  struct Compiler {
    Machine &m;
    Lexer lex;
    Token tok;
    std::vector<Instr> code;
    Compiler(Machine &m, std::string_view s) : m(m), lex(s), tok(lex.next()) {}
    bool accept(char c) {
      if (tok.kind != Token::op || tok.text[0] != c)
        return false;
      tok = lex.next();
      return true;
    }
    void expect(char c) {
      if (!accept(c))
        throw SyntaxError("expected '"s + c + '\'', tok.pos);
    }
    static int precedence(const Token &t) {
      if (t.kind != Token::op)
        return 0;
      switch (t.text[0]) {
      case '+':
      case '-':
        return 1;
      case '*':
      case '/':
        return 2;
      case '^':
        return 3;
      default:
        return 0;
      }
    }
    void expression(int min = 1) {
      unary();
      for (int p; (p = precedence(tok)) >= min;) {
        char c = tok.text[0];
        tok = lex.next();
        expression(c == '^' ? p : p + 1);
        static const std::unordered_map<char, Op> ops{{'+', Op::add},
                                                      {'-', Op::sub},
                                                      {'*', Op::mul},
                                                      {'/', Op::div},
                                                      {'^', Op::pow}};
        code.push_back(Instr::on(ops.at(c)));
      }
    }
    void unary() {
      if (accept('-')) {
        expression(3);
        code.push_back(Instr::on(Op::neg));
        return;
      }
      if (accept('(')) {
        expression();
        expect(')');
        return;
      }
      Token t = tok;
      tok = lex.next();
      if (t.kind == Token::number) {
        code.push_back(Instr::with(t.value));
        return;
      }
      if (t.kind != Token::name)
        throw SyntaxError("expected a value", t.pos);
      if (accept('(')) {
        std::uint16_t n = 0;
        do {
          expression();
          ++n;
        } while (accept(','));
        expect(')');
        for (std::size_t i = 0; i < functions.size(); ++i)
          if (functions[i].first == t.text) {
            Instr in;
            in.op = Op::call;
            in.target = {static_cast<std::uint16_t>(i), n};
            code.push_back(in);
            return;
          }
        throw SyntaxError("no function " + std::string(t.text), t.pos);
      }
      if (accept('=')) {
        expression();
        code.push_back(Instr::on(Op::store, m.slot(t.text)));
        return;
      }
      code.push_back(Instr::on(Op::load, m.slot(t.text)));
    }
  };
  std::uint32_t slot(std::string_view name) {
    auto it = slots_.find(name);
    if (it == slots_.end()) {
      it = slots_.emplace(name, globals_.size()).first;
      globals_.push_back(NAN);
    }
    return it->second;
  }

public:
  double run(std::string_view src) {
    Compiler c(*this, src);
    c.expression();
    if (c.tok.kind != Token::end)
      throw SyntaxError("trailing input", c.tok.pos);
    c.code.push_back(Instr::on(Op::halt));
    std::stack<double, std::vector<double>> st;
    auto pop = [&st] {
      double v = st.top();
      st.pop();
      return v;
    };
    for (const Instr *ip = c.code.data();; ++ip) {
      switch (ip->op) {
      case Op::push:
        st.push(ip->number);
        break;
      case Op::add: {
        double b = pop();
        st.top() += b;
        break;
      }
      case Op::sub: {
        double b = pop();
        st.top() -= b;
        break;
      }
      case Op::mul: {
        double b = pop();
        st.top() *= b;
        break;
      }
      case Op::div: {
        double b = pop();
        st.top() /= b;
        break;
      }
      case Op::pow: {
        double b = pop();
        st.top() = std::pow(st.top(), b);
        break;
      }
      case Op::neg:
        st.top() = -st.top();
        break;
      case Op::load:
        st.push(globals_[ip->slot]);
        break;
      case Op::store:
        globals_[ip->slot] = st.top();
        break;
      case Op::call: {
        std::array<double, 8> args;
        for (int i = ip->target.argc; i-- > 0;)
          args[i] = pop();
        st.push(functions[ip->target.fn].second(args.data(), ip->target.argc));
        break;
      }
      case Op::halt:
        return pop();
      }
    }
  }
};
int main() {
  Machine m;
  std::ostringstream report;
  for (auto src : {"1 + 2 * 3"sv, "x = 2 ^ 3 ^ 2"sv, "-x / 4 + sqrt(16)"sv,
                   "max(1, x, 7) - hypot(3, 4)"sv, "y"sv, "1 +"sv, "2 $ 3"sv,
                   "foo(1)"sv, "(1"sv, "1 2"sv, "1e400"sv}) {
    report << std::left << std::setw(28) << src << " = ";
    try {
      report << std::right << std::setw(10) << std::fixed
             << std::setprecision(3) << m.run(src);
    } catch (const SyntaxError &e) {
      report << "error: " << e.what() << " (" << std::hex << std::showbase
             << e.where << std::dec << ")";
    }
    report << '\n';
  }
  std::cout << report.str();
  std::istringstream in(report.str());
  std::string line;
  std::bitset<16> errors;
  for (int i = 0; std::getline(in, line); ++i)
    errors[i] = line.find("error") != std::string::npos;
  std::cout << errors << ' ' << errors.count() << std::endl;
}
