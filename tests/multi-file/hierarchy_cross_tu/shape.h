#pragma once
struct Shape {
  virtual int area() const = 0;
  virtual ~Shape() {}
};
Shape *make_square(int side);
int use_circle();
