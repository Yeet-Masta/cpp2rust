// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <iostream>
#include <sstream>
#include <string>

struct Point {
  int x;
  int y;
};

std::ostream &operator<<(std::ostream &out, const Point &p) {
  return out << '(' << p.x << ", " << p.y << ')';
}

struct Line {
  Point points[7];
};

std::ostream &operator<<(std::ostream &out, const Line &line) {
  return out << line.points[0] << "->" << line.points[1] << "->"
             << line.points[2] << "->" << line.points[3] << "->"
             << line.points[4] << "->" << line.points[5] << "->"
             << line.points[6];
}

class Builder {
public:
  Builder &add(int n) {
    total_ = total_ * 2 + n;
    return *this;
  }
  Builder &name(const std::string &name) {
    names_ += name;
    return *this;
  }
  int total() const { return total_; }
  const std::string &names() const { return names_; }

private:
  int total_ = 0;
  std::string names_;
};

// The temporary writes its message when it is destroyed.
class Logger {
public:
  ~Logger() { std::cout << "[" << text_.str() << "]\n"; }
  template <class T> Logger &operator<<(const T &value) {
    text_ << value;
    return *this;
  }

private:
  std::ostringstream text_;
};

struct Noisy {
  int id;
  ~Noisy() { std::cout << '~' << id << ' '; }
};
std::ostream &operator<<(std::ostream &out, const Noisy &noisy) {
  return out << noisy.id << ' ';
}

int next(int &i) { return ++i; }

int main() {
  Line line{{{0, 1}, {2, 3}, {4, 5}, {6, 7}, {8, 9}, {10, 11}, {12, 13}}};
  std::cout << line << '\n';
  int i = 0;
  std::cout << Point{next(i), 0} << ' ' << Point{next(i), 0} << ' '
            << Point{next(i), 0} << ' ' << Point{next(i), 0} << ' '
            << Point{next(i), 0} << ' ' << Point{next(i), 0} << '\n';

  Builder builder;
  builder.add(1).name("a").add(0).name("b").add(1).name("c").add(1).name("d");
  std::cout << builder.total() << builder.names() << '\n';
  if (i == 6)
    builder.add(1).add(1).add(1).add(1).add(1).add(1).add(1).add(1).add(1);
  std::cout << builder.total() << '\n';

  Logger() << 1 << ' ' << "two" << ' ' << 3.5;
  std::cout << Noisy{1} << Noisy{2} << '\n';
  return 0;
}
