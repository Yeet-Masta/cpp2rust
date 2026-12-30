#include <cstdio>
#include <memory>
int main() {
  std::unique_ptr<size_t> u;
  u.reset(new size_t(3));
  printf("%zu ", *u);
  size_t *p = new size_t(4);
  u.reset(p);
  printf("%zu ", *u);
  std::unique_ptr<size_t> v(new size_t(5));
  printf("%zu ", *v);
  std::shared_ptr<size_t> s(new size_t(6));
  s.reset(new size_t(7));
  printf("%zu %ld\n", *s, s.use_count());
  size_t *r = v.release();
  printf("%zu\n", *r);
  delete r;
}
