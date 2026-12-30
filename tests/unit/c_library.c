// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#define _GNU_SOURCE
#include <ctype.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <strings.h>

static void first(void) { printf("exit 1\n"); }
static void second(void) { printf("exit 2\n"); }

static void strings(void) {
  char text[] = "  one, two,,three  ";
  for (char *t = strtok(text, " ,"); t; t = strtok(NULL, " ,"))
    printf("[%s]", t);
  printf("\n");
  char line[] = "a=1;b=2;;c=3";
  char *rest = NULL;
  for (char *t = strtok_r(line, ";", &rest); t; t = strtok_r(NULL, ";", &rest))
    printf("<%s>", t);
  printf("\n");
  char sep[] = "x,,y";
  char *p = sep;
  char *t;
  while ((t = strsep(&p, ",")) != NULL)
    printf("(%s)", t);
  printf("\n");
  char buf[32];
  char *end = stpcpy(buf, "hello");
  stpcpy(end, " world");
  printf("%s %d\n", buf, (int)(end - buf));
  end = stpncpy(buf, "abc", 6);
  printf("%s %d %d\n", buf, (int)(end - buf), buf[5]);
  printf("%d %d %d\n", (int)strnlen("abcdef", 3), (int)strnlen("ab", 9),
         strcoll("a", "b") < 0);
  printf("%s %s\n", strcasestr("Hello World", "WORLD"),
         strchrnul("abc", 'x')[0] ? "?" : "end");
  printf("%d %d %d\n", strncasecmp("ABC", "abd", 2),
         strncasecmp("ABC", "abd", 3) < 0, strncasecmp("a", "A", 9));
  char *dup = strndup("duplicate", 3);
  printf("%s %s\n", dup, strerror(2));
  free(dup);
  memset(buf, 'z', sizeof buf);
  bzero(buf, 3);
  printf("%d %c %d\n", buf[2], buf[3], bcmp("ab", "ab", 2));
  end = mempcpy(buf, "1234", 4);
  *end = 0;
  printf("%s %s\n", buf, (char *)memmem(buf, 4, "23", 2));
  end = memccpy(buf, "k=v", '=', 3);
  *end = 0;
  printf("%s %d\n", buf, (int)strxfrm(buf, "xyz", sizeof buf));
}

static void numbers(void) {
  printf("%d %ld %lld\n", abs(-5), labs(-6L), llabs(-7LL));
  printf("%g %g\n", atof("2.5e3x"), (double)strtold("0.125", NULL));
  srand(42);
  int a = rand(), b = rand();
  srand(42);
  printf("%d %d %d\n", a == rand(), b == rand(), a);
  srandom(7);
  printf("%ld\n", random());
  srand48(3);
  printf("%g %ld\n", drand48(), lrand48());
  unsigned seed = 9;
  int r = rand_r(&seed);
  printf("%d %u\n", r, seed);
  void *m = NULL;
  if (posix_memalign(&m, 64, 128) == 0) {
    memset(m, 1, 128);
    free(m);
  }
  int *q = aligned_alloc(16, 16 * sizeof(int));
  q[3] = 4;
  printf("%d\n", q[3]);
  free(q);
  div_t d = div(17, 5);
  ldiv_t l = ldiv(-17, 5);
  printf("%d %d %ld %ld\n", d.quot, d.rem, l.quot, l.rem);
}

static void characters(void) {
  const char *s = "aZ5 _\t";
  for (const char *p = s; *p; p++)
    printf("%d%d%d%d%d%d%d%d ", !!isalpha((unsigned char)*p), !!isdigit(*p),
           !!isspace(*p), !!isupper(*p), !!islower(*p), !!ispunct(*p),
           !!isxdigit(*p), !!isprint(*p));
  printf("%c%c %d\n", tolower('Q'), toupper('q'), isalpha('a'));
}

static void scanning(void) {
  int i, n = 0;
  unsigned u;
  long l;
  short h;
  float f;
  double d;
  char w[16], c, set[16];
  int count =
      sscanf("12 0x1f -7 3 2.5 1e-3 word x", "%d %x %ld %hd %f %lf %15s %c", &i,
             &u, &l, &h, &f, &d, w, &c);
  printf("%d: %d %u %ld %d %g %g %s %c\n", count, i, u, l, h, f, d, w, c);
  count = sscanf("key=value;123abc", "%15[^=]=%*[a-z];%3d%n", set, &i, &n);
  printf("%d: %s %d %d\n", count, set, i, n);
  printf("%d %d %d\n", sscanf("", "%d", &i), sscanf("abc", "%d", &i),
         sscanf("5,6", "%d,%d", &i, &n));
  count = sscanf("077 0x10 9", "%i %i %i", &i, &n, (int *)&u);
  printf("%d: %d %d\n", count, i, n);
  printf("%d\n", sscanf("10:20:30", "%d:%d:%*d", &i, &n));
  printf("%d %d\n", sscanf("100%", "%d%%", &i), i);
}

static void files(void) {
  FILE *f = tmpfile();
  fputs("first line\nsecond 42 3.5\n\nlast", f);
  rewind(f);
  char *line = NULL;
  size_t cap = 0;
  ssize_t len;
  while ((len = getline(&line, &cap, f)) != -1)
    printf("%d ", (int)len);
  printf("%s\n", line);
  free(line);
  printf("%d ", feof(f));
  clearerr(f);
  printf("%d\n", feof(f));
  rewind(f);
  int c = fgetc(f);
  ungetc('F', f);
  printf("%c %ld ", c, ftell(f));
  char word[16];
  int i;
  double d;
  int count = fscanf(f, "%15s %*s %15s %d %lf", word, word, &i, &d);
  printf("%d %s %d %g\n", count, word, i, d);
  fpos_t pos;
  fgetpos(f, &pos);
  c = getc(f);
  c = fgetc(f);
  c = fgetc(f);
  putchar(c);
  fsetpos(f, &pos);
  printf(" %d\n", fgetc(f));
  putc('!', f);
  fclose(f);
  FILE *p = popen("echo from shell; exit 3", "r");
  char buf[32];
  fgets(buf, sizeof buf, p);
  int status = pclose(p);
  printf("%s%d\n", buf, status);
  fflush(stdout);
  printf("%d\n", system("exit 2"));
  setenv("CPP2RUST_X", "one", 1);
  setenv("CPP2RUST_X", "two", 0);
  printf("%s ", getenv("CPP2RUST_X"));
  unsetenv("CPP2RUST_X");
  printf("%d\n", getenv("CPP2RUST_X") == NULL);
  fflush(stdout);
  dprintf(1, "direct %d\n", 5);
}

int main(void) {
  atexit(first);
  atexit(second);
  strings();
  numbers();
  characters();
  scanning();
  files();
  return 0;
}
