#include <algorithm>
#include <array>
#include <cassert>
#include <iterator>
#include <string>
#include <vector>

int main() {
  std::vector<int> v{1, 2, 3, 4};
  int digits = 0;
  for (auto it = v.rbegin(); it != v.rend(); ++it) {
    digits = digits * 10 + *it;
  }
  assert(digits == 4321 && *(v.crbegin() + 1) == 3 && v.rbegin()[2] == 2);
  assert(v.rend() - v.rbegin() == 4 && v.rbegin() < v.rend());
  *v.rbegin() = 9;
  assert(v.back() == 9);

  // The base is the element after the one that the iterator points to.
  auto found = std::find(v.rbegin(), v.rend(), 2);
  assert(*found == 2 && *found.base() == 3);
  std::sort(v.rbegin(), v.rend());
  assert(v.front() == 9 && v.back() == 1);

  std::string s = "abc";
  assert(std::string(s.rbegin(), s.rend()) == "cba");
  const std::string constant = "xyz";
  assert(*constant.rbegin() == 'z' && *std::prev(constant.crend()) == 'x');

  int numbers[] = {1, 2, 3};
  assert(*std::rbegin(numbers) == 3 &&
         std::rend(numbers) - std::rbegin(numbers) == 3);
  std::array<int, 3> array{4, 5, 6};
  assert(*array.rbegin() == 6 && *std::rbegin(array) == 6);
  auto reversed = std::make_reverse_iterator(numbers + 2);
  assert(*reversed == 2);
  return 0;
}
