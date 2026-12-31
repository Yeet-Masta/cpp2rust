// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// A small expression language: tokenizer, recursive descent parser, visitor,
// exceptions, smart pointers.
#include <cctype>
#include <cmath>
#include <functional>
#include <iomanip>
#include <iostream>
#include <map>
#include <memory>
#include <sstream>
#include <stdexcept>
#include <string>
#include <utility>
#include <vector>
namespace lang {
enum class Tok { Num, Id, Op, LParen, RParen, Comma, End };
struct Token {
  Tok kind;
  std::string text;
  double value = 0;
};
class SyntaxError : public std::runtime_error {
public:
  SyntaxError(const std::string &m, size_t at)
      : std::runtime_error(m + " at " + std::to_string(at)), at_(at) {}
  size_t at() const noexcept { return at_; }

private:
  size_t at_;
};
class Lexer {
public:
  explicit Lexer(std::string s) : src_(std::move(s)) {}
  Token next() {
    while (pos_ < src_.size() && std::isspace((unsigned char)src_[pos_]))
      ++pos_;
    if (pos_ == src_.size())
      return {Tok::End, ""};
    char c = src_[pos_];
    if (std::isdigit((unsigned char)c) || c == '.') {
      size_t used = 0;
      double v = std::stod(src_.substr(pos_), &used);
      auto t = src_.substr(pos_, used);
      pos_ += used;
      return {Tok::Num, t, v};
    }
    if (std::isalpha((unsigned char)c)) {
      size_t b = pos_;
      while (pos_ < src_.size() && std::isalnum((unsigned char)src_[pos_]))
        ++pos_;
      return {Tok::Id, src_.substr(b, pos_ - b)};
    }
    ++pos_;
    switch (c) {
    case '(':
      return {Tok::LParen, "("};
    case ')':
      return {Tok::RParen, ")"};
    case ',':
      return {Tok::Comma, ","};
    case '+':
    case '-':
    case '*':
    case '/':
    case '^':
    case '=':
      return {Tok::Op, std::string(1, c)};
    default:
      throw SyntaxError(std::string("bad character '") + c + "'", pos_ - 1);
    }
  }
  size_t pos() const { return pos_; }

private:
  std::string src_;
  size_t pos_ = 0;
};
struct Num;
struct Var;
struct Bin;
struct Call;
struct Assign;
struct Visitor {
  virtual ~Visitor() = default;
  virtual void visit(const Num &) = 0;
  virtual void visit(const Var &) = 0;
  virtual void visit(const Bin &) = 0;
  virtual void visit(const Call &) = 0;
  virtual void visit(const Assign &) = 0;
};
struct Expr {
  virtual ~Expr() = default;
  virtual void accept(Visitor &) const = 0;
};
using ExprPtr = std::unique_ptr<Expr>;
template <class D> struct Node : Expr {
  void accept(Visitor &v) const override {
    v.visit(static_cast<const D &>(*this));
  }
};
struct Num : Node<Num> {
  double v;
  explicit Num(double v) : v(v) {}
};
struct Var : Node<Var> {
  std::string n;
  explicit Var(std::string n) : n(std::move(n)) {}
};
struct Bin : Node<Bin> {
  char op;
  ExprPtr l, r;
  Bin(char op, ExprPtr l, ExprPtr r)
      : op(op), l(std::move(l)), r(std::move(r)) {}
};
struct Call : Node<Call> {
  std::string f;
  std::vector<ExprPtr> args;
  Call(std::string f, std::vector<ExprPtr> a)
      : f(std::move(f)), args(std::move(a)) {}
};
struct Assign : Node<Assign> {
  std::string n;
  ExprPtr e;
  Assign(std::string n, ExprPtr e) : n(std::move(n)), e(std::move(e)) {}
};
class Parser {
public:
  explicit Parser(const std::string &s) : lex_(s) { advance(); }
  ExprPtr parse() {
    auto e = expr(0);
    if (cur_.kind != Tok::End)
      throw SyntaxError("unexpected '" + cur_.text + "'", lex_.pos());
    return e;
  }

private:
  static int prec(const std::string &op) {
    static const std::map<std::string, int> p{{"=", 1}, {"+", 2}, {"-", 2},
                                              {"*", 3}, {"/", 3}, {"^", 4}};
    auto it = p.find(op);
    return it == p.end() ? -1 : it->second;
  }
  void advance() { cur_ = lex_.next(); }
  ExprPtr expr(int min) {
    auto lhs = unary();
    while (cur_.kind == Tok::Op && prec(cur_.text) > min) {
      auto op = cur_.text;
      int p = prec(op);
      advance();
      bool right = op == "^" || op == "=";
      auto rhs = expr(right ? p - 1 : p);
      if (op == "=") {
        auto *v = dynamic_cast<Var *>(lhs.get());
        if (!v)
          throw SyntaxError("cannot assign", lex_.pos());
        lhs = std::make_unique<Assign>(v->n, std::move(rhs));
      } else
        lhs = std::make_unique<Bin>(op[0], std::move(lhs), std::move(rhs));
    }
    return lhs;
  }
  ExprPtr unary() {
    if (cur_.kind == Tok::Op && cur_.text == "-") {
      advance();
      return std::make_unique<Bin>('-', std::make_unique<Num>(0), expr(3));
    }
    return primary();
  }
  ExprPtr primary() {
    Token t = cur_;
    advance();
    switch (t.kind) {
    case Tok::Num:
      return std::make_unique<Num>(t.value);
    case Tok::Id: {
      if (cur_.kind != Tok::LParen)
        return std::make_unique<Var>(t.text);
      advance();
      std::vector<ExprPtr> args;
      if (cur_.kind != Tok::RParen)
        for (;;) {
          args.push_back(expr(0));
          if (cur_.kind != Tok::Comma)
            break;
          advance();
        }
      if (cur_.kind != Tok::RParen)
        throw SyntaxError("expected )", lex_.pos());
      advance();
      return std::make_unique<Call>(t.text, std::move(args));
    }
    case Tok::LParen: {
      auto e = expr(0);
      if (cur_.kind != Tok::RParen)
        throw SyntaxError("expected )", lex_.pos());
      advance();
      return e;
    }
    default:
      throw SyntaxError("expected an expression", lex_.pos());
    }
  }
  Lexer lex_;
  Token cur_;
};
struct Eval : Visitor {
  std::map<std::string, double> &env;
  std::map<std::string, std::function<double(const std::vector<double> &)>> fns;
  double out = 0;
  explicit Eval(std::map<std::string, double> &e) : env(e) {
    fns["max"] = [](auto &a) {
      double m = a.at(0);
      for (double x : a)
        m = std::max(m, x);
      return m;
    };
    fns["sqrt"] = [](auto &a) { return std::sqrt(a.at(0)); };
  }
  double eval(const Expr &e) {
    e.accept(*this);
    return out;
  }
  void visit(const Num &n) override { out = n.v; }
  void visit(const Var &v) override {
    auto it = env.find(v.n);
    if (it == env.end())
      throw std::out_of_range("undefined " + v.n);
    out = it->second;
  }
  void visit(const Bin &b) override {
    double l = eval(*b.l), r = eval(*b.r);
    switch (b.op) {
    case '+':
      out = l + r;
      break;
    case '-':
      out = l - r;
      break;
    case '*':
      out = l * r;
      break;
    case '/':
      if (r == 0)
        throw std::domain_error("division by zero");
      out = l / r;
      break;
    case '^':
      out = std::pow(l, r);
    }
  }
  void visit(const Call &c) override {
    std::vector<double> a;
    a.reserve(c.args.size());
    for (auto &x : c.args)
      a.push_back(eval(*x));
    auto f = fns.find(c.f);
    if (f == fns.end())
      throw std::out_of_range("no function " + c.f);
    out = f->second(a);
  }
  void visit(const Assign &a) override { env[a.n] = eval(*a.e); }
};
struct Printer : Visitor {
  std::ostringstream os;
  void visit(const Num &n) override { os << n.v; }
  void visit(const Var &v) override { os << v.n; }
  void visit(const Bin &b) override {
    os << '(' << b.op << ' ';
    b.l->accept(*this);
    os << ' ';
    b.r->accept(*this);
    os << ')';
  }
  void visit(const Call &c) override {
    os << c.f << '[';
    const char *sep = "";
    for (const auto &a : c.args) {
      os << sep;
      a->accept(*this);
      sep = ", ";
    }
    os << ']';
  }
  void visit(const Assign &a) override {
    os << a.n << " := ";
    a.e->accept(*this);
  }
};
} // namespace lang
int main() {
  std::map<std::string, double> env{{"pi", 3.14159}};
  for (std::string line :
       {"1 + 2 * 3", "x = y = 2 ^ 3 ^ 2 / 4", "max(x, 3, -y) - sqrt(16)",
        "-(2 + pi) * 2", "1 / (x - y)", "foo + 1", "bar(1)", "3 $ 4", "(1 + 2",
        "4 = 5", "max()"}) {
    std::cout << std::left << std::setw(26) << line << " => ";
    try {
      auto e = lang::Parser(line).parse();
      lang::Printer p;
      e->accept(p);
      std::cout << p.os.str() << " = ";
      std::cout << std::setprecision(6) << lang::Eval(env).eval(*e) << '\n';
    } catch (const lang::SyntaxError &e) {
      std::cout << "syntax error: " << e.what() << " [" << e.at() << "]\n";
    } catch (const std::out_of_range &e) {
      std::cout << "range\n";
    } catch (const std::exception &e) {
      std::cout << "error: " << e.what() << '\n';
    }
  }
  for (auto &[k, v] : env)
    std::cout << k << '=' << v << ';';
  std::cout << '\n';
}
