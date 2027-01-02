// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// An interpreter with closures, exceptions and a tree of unique pointers.

#include <cctype>
#include <cmath>
#include <functional>
#include <iostream>
#include <map>
#include <memory>
#include <optional>
#include <sstream>
#include <stdexcept>
#include <string>
#include <unordered_map>
#include <utility>
#include <variant>
#include <vector>
namespace lox {
enum class Tok { Num, Str, Id, Kw, Op, End };
struct Token {
  Tok kind;
  std::string text;
  double num = 0;
  int line = 1;
};
struct Error : std::runtime_error {
  int line;
  Error(int l, const std::string &m)
      : std::runtime_error("line " + std::to_string(l) + ": " + m), line(l) {}
};
class Lexer {
  const std::string &src;
  size_t pos = 0;
  int line = 1;
  static const std::unordered_map<std::string, bool> kws;

public:
  explicit Lexer(const std::string &s) : src(s) {}
  std::vector<Token> run() {
    std::vector<Token> out;
    for (;;) {
      while (pos < src.size() && std::isspace((unsigned char)src[pos])) {
        if (src[pos] == '\n')
          ++line;
        ++pos;
      }
      if (pos >= src.size()) {
        out.push_back({Tok::End, "", 0, line});
        return out;
      }
      char c = src[pos];
      size_t b = pos;
      if (std::isdigit((unsigned char)c)) {
        size_t len;
        double d = std::stod(src.substr(pos), &len);
        pos += len;
        out.push_back({Tok::Num, src.substr(b, len), d, line});
      } else if (std::isalpha((unsigned char)c) || c == '_') {
        while (pos < src.size() &&
               (std::isalnum((unsigned char)src[pos]) || src[pos] == '_'))
          ++pos;
        auto t = src.substr(b, pos - b);
        out.push_back({kws.count(t) ? Tok::Kw : Tok::Id, t, 0, line});
      } else if (c == '"') {
        ++pos;
        while (pos < src.size() && src[pos] != '"')
          ++pos;
        if (pos == src.size())
          throw Error(line, "unterminated string");
        ++pos;
        out.push_back({Tok::Str, src.substr(b + 1, pos - b - 2), 0, line});
      } else {
        std::string op(1, c);
        ++pos;
        if (pos < src.size() && src[pos] == '=' &&
            std::string("=!<>").find(c) != std::string::npos)
          op += src[pos++];
        out.push_back({Tok::Op, op, 0, line});
      }
    }
  }
};
const std::unordered_map<std::string, bool> Lexer::kws{
    {"fun", true},   {"return", true}, {"if", true},    {"else", true},
    {"while", true}, {"var", true},    {"print", true}, {"nil", true},
    {"true", true},  {"false", true}};
struct Env;
struct Callable;
using Value = std::variant<std::monostate, bool, double, std::string,
                           std::shared_ptr<Callable>>;
struct Interp;
struct Callable {
  virtual ~Callable() = default;
  virtual Value call(Interp &, std::vector<Value> args) = 0;
  virtual size_t arity() const = 0;
};
struct Env : std::enable_shared_from_this<Env> {
  std::map<std::string, Value> vars;
  std::shared_ptr<Env> up;
  explicit Env(std::shared_ptr<Env> u = nullptr) : up(std::move(u)) {}
  Value *find(const std::string &n) {
    for (Env *e = this; e; e = e->up.get())
      if (auto it = e->vars.find(n); it != e->vars.end())
        return &it->second;
    return nullptr;
  }
};
struct Interp {
  std::shared_ptr<Env> env = std::make_shared<Env>();
  std::ostringstream out;
  int depth = 0;
};
struct Expr {
  int line;
  explicit Expr(int l) : line(l) {}
  virtual ~Expr() {}
  virtual Value eval(Interp &) const = 0;
};
using ExprP = std::unique_ptr<Expr>;
struct Return {
  Value v;
};
struct Stmt {
  virtual ~Stmt() {}
  virtual void exec(Interp &) const = 0;
};
using StmtP = std::unique_ptr<Stmt>;
bool truthy(const Value &v) {
  if (std::holds_alternative<std::monostate>(v))
    return false;
  if (auto *b = std::get_if<bool>(&v))
    return *b;
  return true;
}
std::string show(const Value &v) {
  return std::visit(
      [](const auto &x) -> std::string {
        using T = std::decay_t<decltype(x)>;
        if constexpr (std::is_same_v<T, std::monostate>)
          return "nil";
        else if constexpr (std::is_same_v<T, bool>)
          return x ? "true" : "false";
        else if constexpr (std::is_same_v<T, double>) {
          std::ostringstream s;
          s << x;
          return s.str();
        } else if constexpr (std::is_same_v<T, std::string>)
          return x;
        else
          return "<fn " + std::to_string(x->arity()) + ">";
      },
      v);
}
struct Lit : Expr {
  Value v;
  Lit(int l, Value x) : Expr(l), v(std::move(x)) {}
  Value eval(Interp &) const override { return v; }
};
struct Var : Expr {
  std::string n;
  Var(int l, std::string s) : Expr(l), n(std::move(s)) {}
  Value eval(Interp &i) const override {
    if (auto *v = i.env->find(n))
      return *v;
    throw Error(line, "undefined " + n);
  }
};
struct Assign : Expr {
  std::string n;
  ExprP e;
  Assign(int l, std::string s, ExprP x)
      : Expr(l), n(std::move(s)), e(std::move(x)) {}
  Value eval(Interp &i) const override {
    Value v = e->eval(i);
    if (auto *p = i.env->find(n))
      return *p = v;
    throw Error(line, "undefined " + n);
  }
};
struct Bin : Expr {
  std::string op;
  ExprP a, b;
  Bin(int l, std::string o, ExprP x, ExprP y)
      : Expr(l), op(std::move(o)), a(std::move(x)), b(std::move(y)) {}
  Value eval(Interp &i) const override {
    Value x = a->eval(i), y = b->eval(i);
    if (op == "==")
      return x == y;
    if (op == "!=")
      return x != y;
    if (op == "+" && std::holds_alternative<std::string>(x))
      return std::get<std::string>(x) + show(y);
    auto *p = std::get_if<double>(&x), *q = std::get_if<double>(&y);
    if (!p || !q)
      throw Error(line, "numbers expected for " + op);
    static const std::map<std::string, std::function<Value(double, double)>>
        ops{{"+", std::plus<double>()},
            {"-", std::minus<>()},
            {"*", std::multiplies<>()},
            {"/", [](double m, double n) { return m / n; }},
            {"%", [](double m, double n) { return std::fmod(m, n); }},
            {"<", std::less<>()},
            {">", std::greater<>()},
            {"<=", std::less_equal<>()},
            {">=", std::greater_equal<>()}};
    return ops.at(op)(*p, *q);
  }
};
struct Call : Expr {
  ExprP f;
  std::vector<ExprP> args;
  Call(int l, ExprP g, std::vector<ExprP> a)
      : Expr(l), f(std::move(g)), args(std::move(a)) {}
  Value eval(Interp &i) const override {
    Value c = f->eval(i);
    auto *fn = std::get_if<std::shared_ptr<Callable>>(&c);
    if (!fn)
      throw Error(line, "not callable");
    std::vector<Value> vs;
    vs.reserve(args.size());
    for (auto &a : args)
      vs.push_back(a->eval(i));
    if (vs.size() != (*fn)->arity())
      throw Error(line, "arity");
    if (++i.depth > 200)
      throw Error(line, "stack overflow");
    struct D {
      int &d;
      ~D() { --d; }
    } d{i.depth};
    return (*fn)->call(i, std::move(vs));
  }
};
struct Scope {
  Interp &i;
  std::shared_ptr<Env> old;
  Scope(Interp &x, std::shared_ptr<Env> e)
      : i(x), old(std::exchange(x.env, std::move(e))) {}
  ~Scope() { i.env = std::move(old); }
};
struct Block : Stmt {
  std::vector<StmtP> body;
  void exec(Interp &i) const override {
    Scope s(i, std::make_shared<Env>(i.env));
    run(i);
  }
  void run(Interp &i) const {
    for (const auto &s : body)
      s->exec(i);
  }
};
struct Func : Callable {
  std::vector<std::string> ps;
  const Block *body;
  std::shared_ptr<Env> closure;
  Value call(Interp &i, std::vector<Value> args) override {
    auto e = std::make_shared<Env>(closure);
    for (size_t k = 0; k < ps.size(); ++k)
      e->vars[ps[k]] = std::move(args[k]);
    Scope s(i, e);
    try {
      body->run(i);
    } catch (Return &r) {
      return std::move(r.v);
    }
    return {};
  }
  size_t arity() const override { return ps.size(); }
};
struct Native : Callable {
  size_t n;
  std::function<Value(std::vector<Value> &)> f;
  Native(size_t k, std::function<Value(std::vector<Value> &)> g)
      : n(k), f(std::move(g)) {}
  Value call(Interp &, std::vector<Value> a) override { return f(a); }
  size_t arity() const override { return n; }
};
struct ExprS : Stmt {
  ExprP e;
  bool print;
  ExprS(ExprP x, bool p) : e(std::move(x)), print(p) {}
  void exec(Interp &i) const override {
    Value v = e->eval(i);
    if (print)
      i.out << show(v) << '\n';
  }
};
struct VarS : Stmt {
  std::string n;
  ExprP e;
  VarS(std::string s, ExprP x) : n(std::move(s)), e(std::move(x)) {}
  void exec(Interp &i) const override {
    Value v = e ? e->eval(i) : Value();
    i.env->vars[n] = v;
  }
};
struct IfS : Stmt {
  ExprP c;
  StmtP a, b;
  void exec(Interp &i) const override {
    if (truthy(c->eval(i)))
      a->exec(i);
    else if (b)
      b->exec(i);
  }
};
struct WhileS : Stmt {
  ExprP c;
  StmtP a;
  void exec(Interp &i) const override {
    while (truthy(c->eval(i)))
      a->exec(i);
  }
};
struct RetS : Stmt {
  ExprP e;
  void exec(Interp &i) const override {
    throw Return{e ? e->eval(i) : Value()};
  }
};
struct FunS : Stmt {
  std::string n;
  std::vector<std::string> ps;
  std::unique_ptr<Block> body;
  void exec(Interp &i) const override {
    auto f = std::make_shared<Func>();
    f->ps = ps;
    f->body = body.get();
    f->closure = i.env;
    i.env->vars[n] = f;
  }
};
class Parser {
  std::vector<Token> ts;
  size_t p = 0;
  const Token &cur() const { return ts[p]; }
  bool is(const char *s) const {
    return (cur().kind == Tok::Op || cur().kind == Tok::Kw) && cur().text == s;
  }
  bool eat(const char *s) { return is(s) ? (++p, true) : false; }
  void need(const char *s) {
    if (!eat(s))
      throw Error(cur().line,
                  std::string("expected ") + s + " got '" + cur().text + "'");
  }
  std::string id() {
    if (cur().kind != Tok::Id)
      throw Error(cur().line, "name expected");
    return ts[p++].text;
  }
  ExprP prim() {
    const Token t = ts[p++];
    switch (t.kind) {
    case Tok::Num:
      return std::make_unique<Lit>(t.line, t.num);
    case Tok::Str:
      return std::make_unique<Lit>(t.line, t.text);
    case Tok::Id:
      return std::make_unique<Var>(t.line, t.text);
    case Tok::Kw:
      if (t.text == "nil")
        return std::make_unique<Lit>(t.line, Value());
      if (t.text == "true" || t.text == "false")
        return std::make_unique<Lit>(t.line, t.text == "true");
      break;
    case Tok::Op:
      if (t.text == "(") {
        auto e = expr();
        need(")");
        return e;
      }
      if (t.text == "-")
        return std::make_unique<Bin>(
            t.line, "-", std::make_unique<Lit>(t.line, 0.0), postfix());
    default:
      break;
    }
    throw Error(t.line, "unexpected '" + t.text + "'");
  }
  ExprP postfix() {
    auto e = prim();
    while (is("(")) {
      int l = cur().line;
      ++p;
      std::vector<ExprP> as;
      if (!is(")"))
        do
          as.push_back(expr());
        while (eat(","));
      need(")");
      e = std::make_unique<Call>(l, std::move(e), std::move(as));
    }
    return e;
  }
  ExprP bin(int lv) {
    static const std::vector<std::vector<const char *>> ops{
        {"==", "!="}, {"<", ">", "<=", ">="}, {"+", "-"}, {"*", "/", "%"}};
    if (lv == (int)ops.size())
      return postfix();
    auto a = bin(lv + 1);
    for (bool again = true; again;) {
      again = false;
      for (auto *o : ops[lv])
        if (is(o)) {
          int l = ts[p++].line;
          auto b = bin(lv + 1);
          a = std::make_unique<Bin>(l, o, std::move(a), std::move(b));
          again = true;
          break;
        }
    }
    return a;
  }
  ExprP expr() {
    if (cur().kind == Tok::Id && ts[p + 1].kind == Tok::Op &&
        ts[p + 1].text == "=") {
      int l = cur().line;
      auto n = id();
      ++p;
      return std::make_unique<Assign>(l, n, expr());
    }
    return bin(0);
  }
  std::unique_ptr<Block> block() {
    need("{");
    auto b = std::make_unique<Block>();
    while (!eat("}"))
      b->body.push_back(stmt());
    return b;
  }

public:
  explicit Parser(std::vector<Token> t) : ts(std::move(t)) {}
  bool done() const { return cur().kind == Tok::End; }
  StmtP stmt() {
    if (is("{"))
      return block();
    if (eat("var")) {
      auto n = id();
      ExprP e;
      if (eat("="))
        e = expr();
      need(";");
      return std::make_unique<VarS>(n, std::move(e));
    }
    if (eat("print")) {
      auto e = expr();
      need(";");
      return std::make_unique<ExprS>(std::move(e), true);
    }
    if (eat("if")) {
      auto s = std::make_unique<IfS>();
      need("(");
      s->c = expr();
      need(")");
      s->a = stmt();
      if (eat("else"))
        s->b = stmt();
      return s;
    }
    if (eat("while")) {
      auto s = std::make_unique<WhileS>();
      need("(");
      s->c = expr();
      need(")");
      s->a = stmt();
      return s;
    }
    if (eat("return")) {
      auto s = std::make_unique<RetS>();
      if (!is(";"))
        s->e = expr();
      need(";");
      return s;
    }
    if (eat("fun")) {
      auto s = std::make_unique<FunS>();
      s->n = id();
      need("(");
      if (!is(")"))
        do
          s->ps.push_back(id());
        while (eat(","));
      need(")");
      s->body = block();
      return s;
    }
    auto e = expr();
    need(";");
    return std::make_unique<ExprS>(std::move(e), false);
  }
};
std::string run(const std::string &src) {
  Interp in;
  in.env->vars["sqrt"] =
      std::make_shared<Native>(1, [](std::vector<Value> &a) -> Value {
        return std::sqrt(std::get<double>(a[0]));
      });
  std::vector<StmtP> prog;
  try {
    Parser p(Lexer(src).run());
    while (!p.done())
      prog.push_back(p.stmt());
    for (auto &s : prog)
      s->exec(in);
  } catch (const Error &e) {
    in.out << "error: " << e.what() << " @" << e.line << '\n';
  } catch (const std::bad_variant_access &) {
    in.out << "bad type\n";
  }
  return in.out.str();
}
} // namespace lox
int main() {
  for (
      auto *s :
      {R"(fun fib(n) { if (n < 2) return n; return fib(n - 1) + fib(n - 2); } print fib(15); fun counter() { var i = 0; fun inc() { i = i + 1; return i; } return inc; } var c = counter(); c(); c(); print c(); print "n=" + sqrt(2); print counter;)",
       "var i = 0; var s = 0;\nwhile (i < 100) { s = s + i % 7; i = i + 1; "
       "}\nprint s; print nil; print 1 == 1; { var s = \"in\"; print s; } "
       "print s;",
       "print 1 +\n;", "fun f() { return f(); } f();", "var x = \"abc",
       "x = 1;", "print 1 - \"a\";", "print sqrt(\"a\");",
       "print (1 + 2) * 3 - -4 / 8;"})
    std::cout << lox::run(s) << "--\n";
}
