#include <cassert>
#include <cmath>

// The overloads for operands of different types, or of integers, compute with
// the type that both are promoted to.
int main() {
  assert(std::fmod(7, 4.0) == 3 && std::fmod(7, 4) == 3);
  assert(std::hypot(3, 4) == 5 && std::pow(2, 3.0) == 8);
  assert(std::pow(2.0f, 2) == 4 && std::atan2(0, 1.0) == 0);
  assert(std::fmax(1, 2.5) == 2.5 && std::fmin(1.0f, 2.0) == 1);
  return 0;
}
