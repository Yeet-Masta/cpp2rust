// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Indices that read the array whose element they give.
#include <stdio.h>
int s[4] = {0, 1, 2, 3};
static int hash[8], count;
static int get(int i) { return s[i]; }
static void more();
int main(void) {
  int l[4] = {0, 1, 2, 3};
  s[1 + s[1]] = s[1];
  s[s[0]] = 7;
  l[1 + l[1]] = l[1];
  l[l[0]] = 7;
  s[get(1)] = 9;
  s[get(1) & 3] += get(2);
  hash[count++] = count;
  hash[hash[0] + 1] += 5;
  l[l[1]]++;
  for (int i = 0; i < 4; i++)
    printf("%d %d %d\n", s[i], l[i], hash[i]);
  return 0;
}
struct T {
  int k, tab[4], m[3][3];
} t, *tp = &t;
static void more(struct T *q) {
  static int grid[3][3] = {{1, 2, 0}, {0, 1, 2}};
  int boxed[4] = {3, 2, 1, 0}, *bp = boxed;
  grid[grid[0][0]][grid[1][2]] += grid[0][1];
  grid[get(1)][grid[1][2] - 2]++;
  q->tab[q->k + 1] = 5;
  t.tab[t.tab[1] - 3] = t.tab[1];
  t.m[t.k][t.tab[2] - 4]--;
  boxed[bp[3]] = 8;
  boxed[*bp - 7] |= 16;
  --boxed[boxed[3] + 2];
  printf("%d %d %d %d %d\n", grid[1][2], t.tab[1], t.tab[2], t.m[0][1],
         boxed[0] + boxed[1] * 100 + boxed[2] * 10000);
}
__attribute__((constructor)) static void run(void) { more(&t); }
