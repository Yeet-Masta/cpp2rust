#include <cstdio>
#include <string>
#include <vector>
struct Shape {
  std::string name;
  Shape(std::string n) : name(n) {
    printf("S(%s) ", name.c_str());
    hello();
  }
  virtual ~Shape() {
    printf("~S(%s) ", name.c_str());
    hello();
  }
  virtual void hello() const { printf("shape "); }
  virtual double area() const = 0;
  virtual double scaled(double k) const { return area() * k; }
  double twice() const { return scaled(2); }
};
struct Sq : Shape {
  double s;
  Sq(double s) : Shape("sq"), s(s) { hello(); }
  ~Sq() override { printf("~Sq "); }
  void hello() const override { printf("sq%.0f ", s); }
  double area() const override { return s * s; }
};
struct Cube : Sq {
  std::vector<int> v;
  Cube(double s) : Sq(s), v(3, 1) {}
  double area() const override { return 6 * Sq::area(); }
  double scaled(double k) const override { return Shape::scaled(k) + v.size(); }
  void hello() const final { printf("cube "); }
};
struct Printer {
  int n = 0;
  virtual void print(const char *s) { printf("[%s%d] ", s, n++); }
  virtual ~Printer() = default;
};
struct Both : Printer, Sq {
  Both() : Sq(2) {}
  void print(const char *s) override {
    Printer::print(s);
    printf("both%.0f ", area());
  }
  double area() const override { return 42; }
};
int main() {
  {
    Shape *p[3] = {new Sq(2), new Cube(3), new Both};
    printf("\n");
    for (auto *q : p) {
      printf("%.0f %.0f %.0f ", q->area(), q->scaled(3), q->twice());
      q->hello();
    }
    printf("\n");
    for (auto *q : p) {
      delete q;
    }
    printf("\n");
  }
  {
    Both b;
    Printer &p = b;
    p.print("x");
    Printer *pp = &b;
    pp->print("y");
    Shape &s = b;
    printf("%.0f ", s.twice());
    Both *bb = dynamic_cast<Both *>(&s);
    bb->print("z");
    printf("%d ", dynamic_cast<Cube *>(&s) == nullptr);
    Printer *side = dynamic_cast<Printer *>(&s);
    side->print("w");
    Sq &sq = dynamic_cast<Sq &>(p);
    printf("%.0f ", sq.s);
  }
  printf("\n");
  {
    std::vector<Shape *> v;
    for (int i = 1; i < 4; i++)
      v.push_back(i % 2 ? new Cube(i) : new Sq(i));
    double t = 0;
    for (size_t i = 0; i < v.size(); i++) {
      t += v[i]->area();
      if (auto *c = dynamic_cast<Cube *>(v[i]))
        t += c->v.size();
    }
    printf("%.0f\n", t);
    for (auto s : v)
      delete s;
  }
  printf("\n");
  {
    Printer *p = new Both;
    p->print("d");
    delete p;
  }
  printf("\n");
  {
    Sq a(1);
    Cube c(5);
    a = c;
    Shape &r = a;
    printf("%.0f ", r.area());
    Sq cp = c;
    Shape &r2 = cp;
    printf("%.0f ", r2.area());
    r.hello();
  }
  printf("\n");
}
