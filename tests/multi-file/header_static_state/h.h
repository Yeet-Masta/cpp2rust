#pragma once
#include <cstdio>
static int counter = 0;
static int next() { return ++counter; }
static int twice() { return next() + next(); }
namespace {
struct Local {
  int v = 0;
  int bump() { return ++v; }
};
Local local;
} // namespace
template <class T> static T tcount() {
  static T n = 0;
  return ++n;
}
inline int shared() {
  static int n = 0;
  return ++n;
}
const int limit = 10;
int b_run();
const int *b_limit();
