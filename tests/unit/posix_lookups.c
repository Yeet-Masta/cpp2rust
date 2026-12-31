// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Search trees, tables, directories, users and options.

#define _GNU_SOURCE
#include <dirent.h>
#include <errno.h>
#include <fcntl.h>
#include <grp.h>
#include <pwd.h>
#include <search.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/random.h>
#include <sys/stat.h>
#include <syslog.h>
#include <unistd.h>
static int cmp(const void *a, const void *b) {
  return *(const int *)a - *(const int *)b;
}
static void show(const void *node, VISIT v, int depth) {
  if (v == postorder || v == leaf)
    printf("%d ", **(int *const *)node);
  (void)depth;
}
static void drop(void *p) { free(p); }
static void trees(void) {
  void *root = NULL;
  int keys[] = {5, 2, 9, 2, 7};
  for (int i = 0; i < 5; i++) {
    int *k = malloc(sizeof *k);
    *k = keys[i];
    int **n = tsearch(k, &root, cmp);
    if (*n != k) {
      printf("dup %d\n", **n);
      free(k);
    }
  }
  twalk(root, show);
  puts("");
  int x = 9;
  int **f = tfind(&x, &root, cmp);
  printf("%d\n", f ? **f : -1);
  int *old = *f;
  printf("%d\n", tdelete(&x, &root, cmp) != NULL);
  free(old);
  printf("%d\n", tfind(&x, &root, cmp) == NULL);
  twalk(root, show);
  puts("");
  tdestroy(root, drop);
}
struct node {
  struct node *next, *prev;
  int v;
};
static void lists(void) {
  struct node a = {0, 0, 1}, b = {0, 0, 2}, c = {0, 0, 3};
  insque(&a, NULL);
  insque(&c, &a);
  insque(&b, &a);
  for (struct node *n = &a; n; n = n->next)
    printf("%d ", n->v);
  remque(&b);
  printf("%d %d\n", a.next->v, c.prev->v);
}
static void tables(void) {
  char *names[] = {"one", "two", "three"};
  hcreate(10);
  for (long i = 0; i < 3; i++) {
    ENTRY e = {names[i], (void *)(i + 1)};
    if (!hsearch(e, ENTER))
      puts("full");
  }
  ENTRY q = {"two", NULL};
  ENTRY *r = hsearch(q, FIND);
  printf("%s %ld\n", r->key, (long)r->data);
  q.key = "four";
  printf("%d ", hsearch(q, FIND) == NULL);
  printf("%d\n", errno == ESRCH);
  hdestroy();
}
static int only_txt(const struct dirent *d) {
  const char *e = strrchr(d->d_name, '.');
  return e && !strcmp(e, ".txt");
}
static int reverse(const struct dirent **a, const struct dirent **b) {
  return strcmp((*b)->d_name, (*a)->d_name);
}
static void dirs(void) {
  char dir[] = "/tmp/dirXXXXXX";
  if (!mkdtemp(dir) || chdir(dir))
    return;
  const char *n[] = {"b.txt", "a.txt", "c.log"};
  for (int i = 0; i < 3; i++)
    close(creat(n[i], 0600));
  struct dirent **l;
  int k = scandir(".", &l, only_txt, alphasort);
  for (int i = 0; i < k; i++) {
    printf("%s ", l[i]->d_name);
    free(l[i]);
  }
  free(l);
  puts("");
  k = scandir(".", &l, only_txt, reverse);
  for (int i = 0; i < k; i++) {
    printf("%s ", l[i]->d_name);
    free(l[i]);
  }
  free(l);
  k = scandir(".", &l, NULL, alphasort);
  printf("%d ", k);
  for (int i = 0; i < k; i++)
    free(l[i]);
  free(l);
  printf("%d ", scandir("/nonexistent", &l, NULL, NULL));
  printf("%d\n", errno == ENOENT);
  DIR *d = opendir(".");
  int c = 0;
  while (readdir(d))
    c++;
  rewinddir(d);
  while (readdir(d))
    c++;
  printf("%d\n", c);
  closedir(d);
  for (int i = 0; i < 3; i++)
    unlink(n[i]);
  if (chdir("/"))
    return;
  rmdir(dir);
}
static void users(void) {
  struct group *g = getgrgid(0);
  printf("%s %u %d\n", g->gr_name, g->gr_gid, g->gr_mem != NULL);
  printf("%d ", getgrnam("root")->gr_gid);
  printf("%d\n", getgrnam("no-such-group") == NULL);
  printf("%s ", getpwnam("root")->pw_dir);
  printf("%d\n", getpwnam("no-such-user") == NULL);
  gid_t gs[64];
  int n = getgroups(0, NULL);
  printf("%d\n", n == getgroups(64, gs));
}
static void strings(void) {
  char b[8];
  printf("%zu %s\n", strlcpy(b, "abcdefghij", sizeof b), b);
  strcpy(b, "ab");
  printf("%zu %s\n", strlcat(b, "cdefghij", sizeof b), b);
  int p, s;
  char t[32];
  strcpy(t, ecvt(-3.14159, 4, &p, &s));
  printf("%s %d %d\n", t, p, s != 0);
  strcpy(t, fcvt(1234.5, 2, &p, &s));
  printf("%s %d %d\n", t, p, s);
  printf("%s %s\n", gcvt(0.1, 6, t), "x");
  static char e[] = "PV=1=2";
  putenv(e);
  printf("%s\n", getenv("PV"));
  putenv("PV");
  printf("%d\n", getenv("PV") == NULL);
  char o[] = "ro,size=10,bad=1";
  char *op = o, *v;
  char *const tk[] = {"ro", "size", NULL};
  while (*op) {
    int i = getsubopt(&op, tk, &v);
    printf("%d %s\n", i, v ? v : "-");
  }
}
static void system_(void) {
  char b[64];
  printf("%d ", ttyname(0) == NULL || 1);
  printf("%s\n", ctermid(b));
  printf("%d %s\n", confstr(_CS_PATH, b, sizeof b) == strlen(b) + 1, b);
  char *cwd = get_current_dir_name();
  printf("%s\n", cwd);
  free(cwd);
  unsigned char r[16] = {0};
  printf("%zd %d\n", getrandom(r, 16, 0), getentropy(r, 16));
  openlog("probe", LOG_PID, LOG_USER);
  syslog(LOG_INFO, "%s %d %m", "x", 3);
  closelog();
  int fd = open("/dev/null", O_RDWR);
  printf("%d ", dup3(fd, 20, O_CLOEXEC));
  printf("%d\n", fcntl(20, F_GETFD));
  close(20);
  close(fd);
}
int main(void) {
  trees();
  lists();
  tables();
  dirs();
  users();
  strings();
  system_();
  return 0;
}
