// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Functions of C that get a copy of the buffers of the program.

#define _GNU_SOURCE
#include <arpa/inet.h>
#include <fcntl.h>
#include <ftw.h>
#include <grp.h>
#include <iconv.h>
#include <math.h>
#include <net/if.h>
#include <netdb.h>
#include <pthread.h>
#include <pwd.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <strings.h>
#include <sys/resource.h>
#include <sys/sendfile.h>
#include <sys/socket.h>
#include <sys/stat.h>
#include <sys/uio.h>
#include <sys/wait.h>
#include <termios.h>
#include <time.h>
#include <unistd.h>

static int files, directories, deepest, sizes;

static int visit(const char *path, const struct stat *st, int kind,
                 struct FTW *at) {
  if (kind == FTW_F) {
    // The order of the files isn't defined.
    files++;
    sizes += (int)st->st_size * (path[at->base] == 'a' ? 1 : 100);
  } else {
    directories++;
  }
  if (at->level > deepest)
    deepest = at->level;
  return 0;
}

static int count_files(const char *path, const struct stat *st, int kind) {
  (void)path;
  (void)st;
  return kind == FTW_F && ++files == 2 ? 7 : 0;
}

static void write_file(const char *path, const char *text) {
  FILE *f = fopen(path, "w");
  fputs(text, f);
  fclose(f);
}

static void numbers(void) {
  unsigned short seed[3] = {1, 2, 3};
  double a = erand48(seed);
  long b = nrand48(seed), c = jrand48(seed);
  printf("%.6f %ld %ld %d\n", a, b, c, seed[0]);
  unsigned short params[7] = {1, 2, 3, 4, 5, 6, 7};
  lcong48(params);
  printf("%ld\n", lrand48());
  double s, k;
  sincos(0.5, &s, &k);
  int sign;
  double g = lgamma_r(-0.5, &sign);
  printf("%.6f %.6f %.6f %d %d\n", s, k, g, sign, finite(1.0));
  double load[3];
  printf("%d\n", getloadavg(load, 3));
  printf("%s\n", l64a(123456));
}

static void strings(void) {
  char text[] = "swap-them-all!";
  char out[16] = {0};
  swab(text, out, 14);
  printf("%s\n", out);
  printf("%s %s\n", index(text, '-'), rindex(text, '-'));
  *index(text, '-') = '+';
  printf("%s %d\n", text, index(text, '?') == NULL);
  iconv_t cd = iconv_open("UTF-16LE", "UTF-8");
  char in[] = "h\xc3\xa9!";
  char wide[16];
  char *from = in, *to = wide;
  size_t left = strlen(in), room = sizeof wide;
  size_t n = iconv(cd, &from, &left, &to, &room);
  printf("%zu %zu %zu %d %d\n", n, left, room, (int)(from - in),
         (int)(to - wide));
  for (int i = 0; i < 6; ++i)
    printf("%02x ", wide[i] & 0xff);
  printf("%d\n", iconv_close(cd));
  printf("%d\n", iconv_open("no-such-set", "UTF-8") == (iconv_t)-1);
}

static void network(void) {
  struct in_addr a;
  printf("%d ", inet_aton("10.1.2.3", &a));
  printf("%s\n", inet_ntoa(a));
  char name[IF_NAMESIZE];
  printf("%s %s\n", if_indextoname(1, name), name);
  printf("%s\n", gai_strerror(EAI_NONAME));
  struct sockaddr_in sa;
  memset(&sa, 0, sizeof sa);
  sa.sin_family = AF_INET;
  sa.sin_port = htons(8080);
  sa.sin_addr = a;
  char host[64], service[16];
  int e = getnameinfo((struct sockaddr *)&sa, sizeof sa, host, sizeof host,
                      service, sizeof service, NI_NUMERICHOST | NI_NUMERICSERV);
  printf("%d %s %s\n", e, host, service);
  struct hostent *h = gethostbyname("127.0.0.1");
  printf("%s %d %d\n", h->h_name, h->h_length, h->h_addr_list[1] == NULL);
  memcpy(&a, h->h_addr_list[0], h->h_length);
  printf("%s\n", inet_ntoa(a));
}

static void files_and_ids(void) {
  char dir[] = "/tmp/gn1-XXXXXX";
  mkdtemp(dir);
  char path[64], other[64], link[64], buf[64];
  snprintf(path, sizeof path, "%s/a", dir);
  write_file(path, "hello, world");
  snprintf(other, sizeof other, "%s/d", dir);
  mkdir(other, 0700);
  snprintf(other, sizeof other, "%s/d/b", dir);
  write_file(other, "bb");
  nftw(dir, visit, 8, FTW_PHYS);
  printf("%d %d %d %d\n", files, directories, deepest, sizes);
  files = 0;
  printf("%d\n", ftw(dir, count_files, 8));
  int from = open(path, O_RDONLY), to = open(other, O_RDWR | O_TRUNC);
  off_t at = 7;
  printf("%zd %d\n", sendfile(to, from, &at, 100), (int)at);
  loff_t in = 0;
  printf("%zd %d\n", copy_file_range(from, &in, to, NULL, 5, 0), (int)in);
  printf("%.*s\n", (int)pread(to, buf, sizeof buf, 0), buf);
  close(from);
  close(to);
  snprintf(link, sizeof link, "%s/l", dir);
  symlink("target", link);
  ssize_t n = readlinkat(AT_FDCWD, link, buf, sizeof buf);
  printf("%.*s\n", (int)n, buf);
  FILE *f = fopen(path, "r+");
  flockfile(f);
  int c = getc_unlocked(f);
  putc_unlocked('!', stdout);
  putchar_unlocked(c);
  funlockfile(f);
  size_t m = fread_unlocked(buf, 1, 4, f);
  printf(" %zu %.4s\n", m, buf);
  fclose(f);
  f = fopen(path, "w+");
  setlinebuf(f);
  putw(123456789, f);
  rewind(f);
  printf("%d\n", getw(f));
  fclose(f);
  unlink(path);
  unlink(other);
  unlink(link);
  snprintf(other, sizeof other, "%s/d", dir);
  rmdir(other);
  printf("%d\n", rmdir(dir));
  uid_t r, e, s;
  printf("%d %d\n", getresuid(&r, &e, &s), r == getuid() && e == geteuid());
  struct passwd pw, *found;
  char big[1024];
  printf("%d %s %d\n", getpwnam_r("root", &pw, big, sizeof big, &found),
         found->pw_name, (int)pw.pw_uid);
  printf("%d %d\n", getpwnam_r("root", &pw, big, 3, &found), found == NULL);
  struct group gr, *g;
  printf("%d %s %d\n", getgrgid_r(0, &gr, big, sizeof big, &g), g->gr_name,
         gr.gr_mem != NULL);
  int users = 0;
  setpwent();
  while (getpwent())
    users++;
  endpwent();
  printf("%d\n", users > 0);
}

static void processes(void) {
  pid_t child = vfork();
  if (child == 0)
    _exit(3);
  int status;
  struct rusage use;
  printf("%d ", wait4(child, &status, 0, &use) == child);
  printf("%d %d\n", WEXITSTATUS(status), use.ru_maxrss > 0);
  time_t t = 86400;
  char text[32];
  struct tm tm;
  printf("%s", asctime_r(gmtime_r(&t, &tm), text));
  setenv("TZ", "UTC", 1);
  tzset();
  printf("%s", ctime_r(&t, text));
  pthread_setname_np(pthread_self(), "worker");
  char name[16];
  printf("%d %s\n", pthread_getname_np(pthread_self(), name, sizeof name),
         name);
  struct termios tio;
  memset(&tio, 0xff, sizeof tio);
  cfmakeraw(&tio);
  cfsetispeed(&tio, B9600);
  printf("%d %d\n", (tio.c_lflag & ECHO) != 0, cfgetispeed(&tio) == B9600);
}

int main(void) {
  numbers();
  strings();
  network();
  files_and_ids();
  processes();
  return 0;
}
