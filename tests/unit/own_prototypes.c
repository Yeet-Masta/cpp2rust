// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

int printf(const char *, ...);
int sprintf(char *, const char *, ...);
int atoi(const char *);
int rand(void);
void exit(int);
void qsort(void *, unsigned long, unsigned long,
           int (*)(const void *, const void *));
int toupper(int);
double pow(double, double);
extern int memcmp(const void *, const void *, unsigned long);
static int cmp(const void *a, const void *b) {
  return *(const int *)a - *(const int *)b;
}
int main(void) {
  char b[20];
  int v[] = {3, 1, 2};
  qsort(v, 3, sizeof v[0], cmp);
  sprintf(b, "%d%d%d", v[0], v[1], v[2]);
  printf("%s %d %c %g %d\n", b, atoi(b) + 1, toupper('a'), pow(2, 10),
         memcmp(b, "123", 3));
  exit(rand() < 0);
}
