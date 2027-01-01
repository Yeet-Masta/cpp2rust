// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The captures of a lambda have the names of fields that it uses.
#include <algorithm>
#include <cstddef>
#include <cstdio>
#include <map>
#include <string>
#include <vector>
struct Pair {
  int image_id;
  int sampler_id;
  std::string name;
  int counts[3];
};
struct Outer {
  Pair pair;
  int value;
};
struct Plain {
  int first;
  int value;
};
int main() {
  std::vector<Pair> v = {
      {1, 2, "a", {1, 2, 3}}, {3, 4, "b", {4, 5, 6}}, {3, 5, "c", {7, 8, 9}}};
  int image_id = 3, sampler_id = 5;
  std::string name = "d";
  int counts = 1;
  int value = 7;
  Outer pair{{9, 8, "z", {1, 1, 1}}, 4};
  auto it = std::find_if(v.begin(), v.end(), [=](const Pair &p) {
    return p.image_id == image_id && p.sampler_id == sampler_id;
  });
  std::printf("%s\n", it->name.c_str());
  auto set = [&](Pair &p, Outer &o) {
    p.image_id = image_id++;
    p.name = name + p.name;
    p.counts[counts] = counts;
    o.value += value;
    o.pair.image_id += pair.pair.image_id;
    int *q = &p.sampler_id;
    *q += sampler_id;
    image_id += pair.value;
    return offsetof(Plain, value) + value;
  };
  Outer o{{0, 0, "", {0, 0, 0}}, 0};
  std::printf("%zu %zu\n", set(v[0], o), set(*it, o));
  auto nested = [&, value]() {
    return [&, value](Outer *o) {
      o->value = value;
      o->pair.name += name;
      return [=] { return o->value + value; }();
    }(&o);
  };
  std::printf("%d\n", nested());
  for (auto &p : v)
    std::printf("%d %d %s %d\n", p.image_id, p.sampler_id, p.name.c_str(),
                p.counts[1]);
  std::printf("%d %d %s %d %s\n", o.pair.image_id, o.value, o.pair.name.c_str(),
              image_id, name.c_str());
}
