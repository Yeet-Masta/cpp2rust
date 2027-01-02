// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// A parser and an interpreter with closures.

#include <cmath>
#include <cstdio>
#include <map>
#include <memory>
#include <sstream>
#include <stdexcept>
#include <string>
#include <string_view>
#include <variant>
#include <vector>

struct Value;
struct Env;
struct Node;
using NodeP = std::unique_ptr<Node>;
struct Closure {
  const Node *body;
  std::vector<std::string> params;
  std::shared_ptr<Env> env;
};
struct Value {
  std::variant<std::monostate, double, std::string, std::shared_ptr<Closure>> v;
  Value() = default;
  Value(double d) : v(d) {}
  Value(std::string s) : v(std::move(s)) {}
  Value(std::shared_ptr<Closure> c) : v(std::move(c)) {}
  bool truthy() const {
    return !std::holds_alternative<std::monostate>(v) &&
           !(std::get_if<double>(&v) && *std::get_if<double>(&v) == 0);
  }
  friend std::ostream &operator<<(std::ostream &o, const Value &x) {
    std::visit(
        [&](const auto &a) {
          using T = std::decay_t<decltype(a)>;
          if constexpr (std::is_same_v<T, std::monostate>)
            o << "nil";
          else if constexpr (std::is_same_v<T, std::shared_ptr<Closure>>)
            o << "fn/" << a->params.size();
          else
            o << a;
        },
        x.v);
    return o;
  }
};
struct Env : std::enable_shared_from_this<Env> {
  std::map<std::string, Value, std::less<>> vars;
  std::shared_ptr<Env> up;
  explicit Env(std::shared_ptr<Env> u = nullptr) : up(std::move(u)) {}
  Value &at(std::string_view n) {
    for (Env *e = this; e; e = e->up.get())
      if (auto it = e->vars.find(n); it != e->vars.end())
        return it->second;
    throw std::runtime_error("undefined " + std::string(n));
  }
  std::shared_ptr<Env> child() {
    return std::make_shared<Env>(shared_from_this());
  }
};
struct Node {
  virtual ~Node() = default;
  virtual Value eval(Env &) const = 0;
};
struct Num : Node {
  double d;
  explicit Num(double d) : d(d) {}
  Value eval(Env &) const override { return d; }
};
struct Str : Node {
  std::string s;
  explicit Str(std::string s) : s(std::move(s)) {}
  Value eval(Env &) const override { return s; }
};
struct Var : Node {
  std::string n;
  explicit Var(std::string n) : n(std::move(n)) {}
  Value eval(Env &e) const override { return e.at(n); }
};
struct List : Node {
  std::vector<NodeP> c;
  Value eval(Env &e) const override;
};
struct Parser {
  std::string_view s;
  void ws() {
    while (!s.empty() && (s[0] == ' ' || s[0] == '\n'))
      s.remove_prefix(1);
  }
  NodeP parse() {
    ws();
    if (s.empty())
      throw std::runtime_error("eof");
    if (s[0] == '(') {
      s.remove_prefix(1);
      auto l = std::make_unique<List>();
      for (ws(); !s.empty() && s[0] != ')'; ws())
        l->c.push_back(parse());
      if (s.empty())
        throw std::runtime_error("unclosed");
      s.remove_prefix(1);
      return l;
    }
    if (s[0] == '"') {
      auto e = s.find('"', 1);
      auto r = std::make_unique<Str>(std::string(s.substr(1, e - 1)));
      s.remove_prefix(e + 1);
      return r;
    }
    auto e = s.find_first_of(" ()\n");
    std::string t(s.substr(0, e));
    s.remove_prefix(t.size());
    char *end;
    double d = std::strtod(t.c_str(), &end);
    if (*end == 0)
      return std::make_unique<Num>(d);
    return std::make_unique<Var>(std::move(t));
  }
};
static double num(const Value &v) {
  if (auto *d = std::get_if<double>(&v.v))
    return *d;
  throw std::runtime_error("not a number");
}
Value List::eval(Env &e) const {
  if (c.empty())
    return {};
  if (auto *v = dynamic_cast<const Var *>(c[0].get())) {
    const auto &n = v->n;
    if (n == "def")
      return e.vars[dynamic_cast<const Var &>(*c.at(1)).n] = c.at(2)->eval(e);
    if (n == "if")
      return c.at(1)->eval(e).truthy() ? c.at(2)->eval(e)
             : c.size() > 3            ? c[3]->eval(e)
                                       : Value();
    if (n == "fn") {
      auto cl = std::make_shared<Closure>();
      for (auto &p : static_cast<const List &>(*c.at(1)).c)
        cl->params.push_back(dynamic_cast<const Var &>(*p).n);
      cl->body = c.at(2).get();
      cl->env = e.shared_from_this();
      return cl;
    }
    if (n == "do") {
      Value r;
      for (std::size_t i = 1; i < c.size(); ++i)
        r = c[i]->eval(e);
      return r;
    }
    static const std::map<std::string, double (*)(double, double)> ops{
        {"+", [](double a, double b) { return a + b; }},
        {"-", [](double a, double b) { return a - b; }},
        {"*", [](double a, double b) { return a * b; }},
        {"<", [](double a, double b) { return double(a < b); }},
        {"pow", [](double a, double b) { return std::pow(a, b); }}};
    if (auto it = ops.find(n); it != ops.end()) {
      double r = num(c.at(1)->eval(e));
      for (std::size_t i = 2; i < c.size(); ++i)
        r = it->second(r, num(c[i]->eval(e)));
      return r;
    }
    if (n == "str") {
      std::ostringstream o;
      for (std::size_t i = 1; i < c.size(); ++i)
        o << c[i]->eval(e);
      return o.str();
    }
  }
  Value f = c[0]->eval(e);
  auto *cl = std::get_if<std::shared_ptr<Closure>>(&f.v);
  if (!cl)
    throw std::runtime_error("not callable");
  auto env = (*cl)->env->child();
  for (std::size_t i = 0; i < (*cl)->params.size(); ++i)
    env->vars[(*cl)->params[i]] = c.at(i + 1)->eval(e);
  return (*cl)->body->eval(*env);
}
int main() {
  auto g = std::make_shared<Env>();
  std::vector<NodeP> keep;
  for (const char *src :
       {"(def fact (fn (n) (if (< n 2) 1 (* n (fact (- n 1))))))", "(fact 10)",
        "(do (def add (fn (a) (fn (b) (+ a b)))) ((add 3) 4))",
        "(str \"x=\" (pow 2 10) \" \" fact)", "(nope)", "(1 2)", "(+ 1 \"a\")",
        "(", "(if 0 1)", "(def)"}) {
    std::ostringstream o;
    try {
      Parser p{src};
      keep.push_back(p.parse());
      o << keep.back()->eval(*g);
    } catch (const std::out_of_range &) {
      o << "arity";
    } catch (const std::bad_cast &) {
      o << "cast";
    } catch (const std::runtime_error &e) {
      o << "error: " << e.what();
    }
    printf("%s\n", o.str().c_str());
  }
  g->vars.clear();
}
