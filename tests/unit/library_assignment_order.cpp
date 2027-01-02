// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Assigned values that change which element of a container is assigned.

#include <cstdio>
#include <map>
#include <memory>
#include <optional>
#include <string>
#include <vector>

static int n = 0;
static int next() { return ++n; }
static std::string str() { return std::to_string(++n); }
static std::vector<std::string> pool(6);
static std::string &slot() {
  printf("[slot%d]", n);
  return pool[n];
}
int main() {
  slot() = str();
  slot() += str();
  printf("%s %s\n", pool[1].c_str(), pool[2].c_str());
  std::map<std::string, std::string> m;
  m[str()] = str();
  m[str()] += str();
  for (auto &[k, v] : m)
    printf("%s=%s ", k.c_str(), v.c_str());
  printf("\n");
  std::map<int, std::vector<int>> mv;
  mv[next()] = {next(), next()};
  for (auto &[k, v] : mv)
    printf("%d:%d,%d ", k, v[0], v[1]);
  printf("\n");
  std::vector<std::unique_ptr<int>> u(3);
  int i = 0;
  u[i++] = std::make_unique<int>(i);
  u[i++] = std::move(u[0]);
  printf("%d %d\n", u[0] == nullptr, *u[1]);
  std::vector<std::optional<int>> o(3);
  i = 0;
  o[i++] = i;
  o[i++] = std::nullopt;
  printf("%d %d\n", *o[0], o[1].has_value());
  std::string *p = &pool[0];
  *p++ = std::to_string(p - &pool[0]);
  *p++ += *p;
  printf("%s|%s\n", pool[0].c_str(), pool[1].c_str());
  std::map<std::string, int> sz;
  sz["a"] = sz.size();
  sz["b"] = sz.size();
  printf("%d %d\n", sz["a"], sz["b"]);
  std::map<std::string, std::string> w;
  w["x"] = std::to_string(w.size());
  printf("%s\n", w["x"].c_str());
}
