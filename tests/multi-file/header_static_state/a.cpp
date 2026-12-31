#include "h.h"
int main() {
  next();
  twice();
  shared();
  local.bump();
  tcount<int>();
  int b = b_run();
  printf("%d %d %d %d %d %d %d\n", next(), twice(), b, shared(), local.bump(),
         tcount<int>(), &limit == b_limit());
  return 0;
}
