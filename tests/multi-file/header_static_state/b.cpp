#include "h.h"
int b_run() {
  printf("%d %d %d %d %d\n", next(), twice(), shared(), local.bump(),
         tcount<int>());
  return next();
}
const int *b_limit() { return &limit; }
