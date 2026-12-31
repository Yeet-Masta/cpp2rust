// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <deque>
#include <forward_list>
#include <iostream>
#include <list>
#include <map>
#include <memory_resource>
#include <set>
#include <string>
#include <unordered_map>
#include <vector>
struct Counting : std::pmr::memory_resource {
  int live = 0, total = 0;
  std::size_t bytes = 0;
  std::pmr::memory_resource *up = std::pmr::new_delete_resource();
  void *do_allocate(std::size_t n, std::size_t a) override {
    ++live;
    ++total;
    bytes += n;
    return up->allocate(n, a);
  }
  void do_deallocate(void *p, std::size_t n, std::size_t a) override {
    --live;
    bytes -= n;
    up->deallocate(p, n, a);
  }
  bool do_is_equal(const memory_resource &o) const noexcept override {
    return this == &o;
  }
};
int main() {
  Counting c;
  {
    std::pmr::vector<int> v(&c);
    for (int i = 0; i < 20; i++)
      v.push_back(i);
    std::cout << v.size() << ' ' << c.live << (c.total > 0)
              << (v.get_allocator().resource() == &c) << '\n';
    std::pmr::vector<int> w = v;
    std::cout << (w.get_allocator().resource() ==
                  std::pmr::get_default_resource())
              << w[19] << '\n';
    std::pmr::string s("a string that is long enough to be allocated", &c);
    std::cout << s << c.live << '\n';
    std::pmr::list<std::pmr::string> l(&c);
    l.emplace_back("another string that is long enough to allocate");
    l.push_back(s);
    std::cout << l.front().get_allocator().resource()->is_equal(c)
              << l.back().size()
              << (l.back().get_allocator() == s.get_allocator()) << '\n';
    std::pmr::map<int, std::pmr::string> m(&c);
    m[1] = "one";
    m.emplace(2, "two");
    m.try_emplace(3, "three");
    m.insert({4, std::pmr::string("four")});
    for (auto &[k, x] : m)
      std::cout << k << x << (x.get_allocator().resource() == &c);
    std::cout << '\n';
    std::pmr::unordered_map<std::pmr::string, int> u(&c);
    u["x"] = 5;
    ++u["x"];
    std::cout << u["x"] << u.size()
              << u.begin()->first.get_allocator().resource()->is_equal(c)
              << '\n';
    std::pmr::deque<int> d({1, 2, 3}, &c);
    d.push_front(0);
    std::cout << d.size() << d[3] << '\n';
    std::pmr::set<int> t({3, 1, 2}, &c);
    std::cout << *t.begin() << t.size() << '\n';
    std::pmr::forward_list<int> f({3, 1}, &c);
    std::cout << f.front() << '\n';
    std::pmr::vector<std::pmr::string> vs(&c);
    vs.emplace_back("in a vector, a string that is long");
    vs.push_back("x");
    std::cout << (vs[0].get_allocator().resource() == &c)
              << (vs[1].get_allocator().resource() == &c) << vs[0] << '\n';
    std::pmr::list<int> l1({1, 2}, &c), l2({3});
    l2 = std::move(l1);
    std::cout << l2.size() << (l2.get_allocator().resource() == &c) << '\n';
  }
  std::cout << c.live << c.bytes << '\n';
  char buf[512];
  std::pmr::monotonic_buffer_resource mono(buf, sizeof buf,
                                           std::pmr::null_memory_resource());
  {
    std::pmr::vector<int> v(&mono);
    for (int i = 0; i < 10; i++)
      v.push_back(i * i);
    std::cout << v[9] << '\n';
    try {
      v.reserve(1000);
    } catch (const std::bad_alloc &) {
      std::cout << "bad\n";
    }
  }
  {
    std::pmr::monotonic_buffer_resource m2(&c);
    std::pmr::list<int> l(&m2);
    for (int i = 0; i < 100; i++)
      l.push_back(i);
    std::cout << l.size() << (c.live > 0) << '\n';
  }
  std::cout << c.live << '\n';
  {
    std::pmr::unsynchronized_pool_resource pool(&c);
    void *p = pool.allocate(24), *q = pool.allocate(10000);
    std::pmr::map<int, int> m(&pool);
    for (int i = 0; i < 100; i++)
      m[i] = i;
    m.clear();
    pool.deallocate(p, 24);
    pool.deallocate(q, 10000);
    std::cout << (c.live > 0) << '\n';
    pool.release();
    std::cout << c.live << '\n';
  }
  {
    std::pmr::synchronized_pool_resource pool;
    std::pmr::polymorphic_allocator<int> a(&pool);
    int *p = a.allocate(3);
    a.construct(p, 7);
    std::cout << *p << '\n';
    a.deallocate(p, 3);
  }
  auto *old = std::pmr::set_default_resource(&c);
  {
    std::pmr::vector<char> v(100);
    std::cout << c.live << '\n';
  }
  std::pmr::set_default_resource(old);
  std::cout << c.live << '\n';
}
