#include "shape.h"

struct Square : Shape {
  int side;
  explicit Square(int side) : side(side) {}
  int area() const override { return side * side; }
};

struct Circle : Shape {
  int radius = 2;
  int area() const override { return 3 * radius * radius; }
};

Shape *make_square(int side) { return new Square(side); }

int use_circle() {
  Shape *shape = new Circle();
  int area = dynamic_cast<Square *>(shape) ? -1 : shape->area();
  delete shape;
  return area;
}
