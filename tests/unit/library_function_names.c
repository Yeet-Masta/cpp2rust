// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Functions whose names have the type, their long double versions, and the
// system databases.
#define _GNU_SOURCE
#include <arpa/inet.h>
#include <complex.h>
#include <errno.h>
#include <grp.h>
#include <inttypes.h>
#include <locale.h>
#include <malloc.h>
#include <math.h>
#include <netdb.h>
#include <pwd.h>
#include <search.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include <ulimit.h>
#include <wchar.h>
#include <wctype.h>
static void visit(const void *node, VISIT which, void *closure) {
  if (which == postorder || which == leaf)
    *(int *)closure += **(int *const *)node;
}
static int cmp(const void *a, const void *b) {
  return *(const int *)a - *(const int *)b;
}
int main(void) {
  /* names with the type in them */
  _Float64 a = 0.5;
  _Float32 b = 0.25f;
  _Float32x c = 2;
  _Float64x d = 9;
  printf("%g %g %g %g\n", (double)sinf64(0) + cosf64(a) * 0, (double)sqrtf32(b),
         (double)powf32x(c, 3), (double)sqrtf64x(d));
  printf("%g %g %g\n", (double)fabsf64x(-3), (double)f32addf64(1.5, 2),
         (double)strtof64x("2.5", NULL));
  printf("%.4f %.4f %.4f\n", (double)j0l(1.0L), (double)gammal(5.0L),
         (double)roundevenl(2.5L));
  int sign;
  printf("%.4f %d %d\n", (double)lgammal_r(-0.5L, &sign), sign, finitel(1.0L));
  printf("%g %g %g %g %g\n", daddl(1, 2), dmull(3, 4), ddivl(1, 4), dsqrtl(16),
         dfmal(2, 3, 4));
  double complex z = clog10(100);
  printf("%g %g\n", creal(z), cimag(z));
  float complex w = csqrtf32(-4);
  printf("%g %g\n", crealf(w), cimagf(w));
  long double (*pointer)(long double) = fabsf64x;
  printf("%g %d\n", (double)pointer(-7), pointer == fabsl);
  /* wide */
  wchar_t *end;
  locale_t loc = newlocale(LC_ALL_MASK, "C", 0);
  printf("%ld %lu %g %d\n", wcstol_l(L"12x", &end, 10, loc),
         wcstoul_l(L"ff", NULL, 16, loc), wcstod_l(L"1.5", NULL, loc),
         *end == L'x');
  printf("%jd %ju %lld\n", wcstoimax(L"-5", NULL, 10),
         wcstoumax(L"5", NULL, 10), wcstoq(L"77", NULL, 10));
  printf("%d %d\n", *wcschrnul(L"abc", L'z') == 0,
         *wcschrnul(L"abc", L'b') == L'b');
  printf("%d\n", towctrans_l(L'a', wctrans_l("toupper", loc), loc) == L'A');
  struct tm tm = {0};
  printf("%d ", *strptime_l("2024-03-05", "%Y-%m-%d", &tm, loc) == 0);
  printf("%d %d %d\n", tm.tm_year, tm.tm_mon, tm.tm_mday);
  wchar_t text[20];
  printf("%zu %ls\n", wcsftime_l(text, 20, L"%Y", &tm, loc), text);
  freelocale(loc);
  /* numbers */
  imaxdiv_t q = imaxdiv(-17, 5);
  printf("%jd %jd\n", q.quot, q.rem);
  int dec, neg;
  printf("%s ", qecvt(3.25L, 4, &dec, &neg));
  printf("%d %d\n", dec, neg);
  char buf[40];
  printf("%s\n", qgcvt(2.5L, 5, buf));
  /* memory */
  char *m = memalign(64, 100);
  printf("%d %d\n", (int)((uintptr_t)m % 64), malloc_usable_size(m) >= 100);
  m[99] = 1;
  free(m);
  m = valloc(10);
  printf("%d\n", (int)((uintptr_t)m % 4096));
  free(m);
  m = pvalloc(10);
  m[4095] = 2;
  free(m);
  /* addresses */
  struct in_addr address = inet_makeaddr(0x7f, 0x000102);
  printf("%s %x %x\n", inet_ntoa(address), inet_lnaof(address),
         inet_netof(address));
  address = inet_makeaddr(0xc0a801, 7);
  printf("%s %x %x\n", inet_ntoa(address), inet_lnaof(address),
         inet_netof(address));
  /* databases */
  struct hostent host, *hp;
  int error;
  char space[2048];
  int r = gethostbyname_r("localhost", &host, space, sizeof space, &hp, &error);
  printf("%d %s %d\n", r, hp->h_name, hp->h_addrtype == AF_INET);
  hp = gethostbyname2("127.0.0.1", AF_INET);
  printf("%s %d\n", hp->h_name, hp->h_addr_list[0][0]);
  struct in_addr home = {htonl(INADDR_LOOPBACK)};
  hp = gethostbyaddr(&home, sizeof home, AF_INET);
  printf("%d\n", hp && hp->h_length == 4);
  struct servent serv, *sp;
  r = getservbyname_r("http", "tcp", &serv, space, sizeof space, &sp);
  if (sp)
    printf("%d %s %d\n", r, sp->s_name, ntohs(sp->s_port));
  else
    printf("no services\n");
  r = getservbyname_r("no-such", "tcp", &serv, space, sizeof space, &sp);
  printf("%d\n", sp == NULL);
  struct protoent proto, *pp;
  r = getprotobynumber_r(6, &proto, space, sizeof space, &pp);
  if (pp)
    printf("%d %s\n", r, pp->p_name);
  else
    printf("no protocols\n");
  setprotoent(0);
  int n = 0;
  while ((pp = getprotoent()))
    ++n;
  printf("%d\n", n);
  endprotoent();
  struct rpcent *rp = getrpcbynumber(100000);
  printf("%s\n", rp ? rp->r_name : "none");
  struct netent *np = getnetbyname("loopback");
  printf("%s\n", np ? np->n_name : "none");
  /* users */
  FILE *f = tmpfile();
  fputs("# no\nalice:x:1:2:A:/home/a:/bin/sh\nbad\nbob:x:3:4::/:/bin/false\n",
        f);
  rewind(f);
  struct passwd *pw = fgetpwent(f);
  printf("%s %d %s\n", pw->pw_name, pw->pw_uid, pw->pw_dir);
  struct passwd user;
  r = fgetpwent_r(f, &user, space, sizeof space, &pw);
  printf("%d %s %s\n", r, pw->pw_name, user.pw_shell);
  r = fgetpwent_r(f, &user, space, sizeof space, &pw);
  printf("%d %d\n", r == ENOENT, pw == NULL);
  fclose(f);
  f = tmpfile();
  char *members[] = {"x", "y", NULL};
  struct group g = {"wheel", "*", 10, members};
  printf("%d\n", putgrent(&g, f));
  rewind(f);
  fgets(buf, 40, f);
  printf("%s", buf);
  rewind(f);
  struct group *gp = fgetgrent(f);
  printf("%s %d %s %s\n", gp->gr_name, gp->gr_gid, gp->gr_mem[0],
         gp->gr_mem[1]);
  fclose(f);
  setpwent();
  r = getpwent_r(&user, space, sizeof space, &pw);
  printf("%d %s\n", r, user.pw_name);
  endpwent();
  struct group group;
  setgrent();
  r = getgrent_r(&group, space, sizeof space, &gp);
  printf("%d %s\n", r, group.gr_name);
  endgrent();
  /* tables */
  struct hsearch_data table = {0};
  printf("%d\n", hcreate_r(5, &table));
  char keys[9][4];
  ENTRY item, *found;
  for (int i = 0; i < 8; ++i) {
    sprintf(keys[i], "k%d", i);
    item.key = keys[i];
    item.data = &keys[i];
    int ok = hsearch_r(item, ENTER, &found, &table);
    printf("%d%s", ok, ok ? " " : errno == ENOMEM ? " full " : "?");
  }
  item.key = "k3";
  printf("\n%d ", hsearch_r(item, FIND, &found, &table));
  printf("%s\n", *(char (*)[4])found->data);
  item.key = "no";
  printf("%d %d\n", hsearch_r(item, FIND, &found, &table), errno == ESRCH);
  hdestroy_r(&table);
  void *root = NULL;
  int values[] = {5, 1, 9, 3}, sum = 0;
  for (int i = 0; i < 4; ++i)
    tsearch(&values[i], &root, cmp);
  twalk_r(root, visit, &sum);
  printf("%d\n", sum);
  printf("%d %d\n", ulimit(UL_GETFSIZE) > 0, ulimit(99) == -1);
}
