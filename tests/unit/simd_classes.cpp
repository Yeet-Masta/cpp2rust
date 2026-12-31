// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// ADDITIONAL_COMPILE_FLAGS: -mavx2 -mfma -mf16c -mpclmul -mbmi -mlzcnt -msse4.2
#include <array>
#include <cstdint>
#include <cstdio>
#include <vector>
#include <x86intrin.h>
struct Vec8 {
  __m256 v;
  Vec8() : v(_mm256_setzero_ps()) {}
  Vec8(__m256 x) : v(x) {}
  explicit Vec8(float x) : v(_mm256_set1_ps(x)) {}
  friend Vec8 operator+(Vec8 a, Vec8 b) { return _mm256_add_ps(a.v, b.v); }
  friend Vec8 operator*(Vec8 a, Vec8 b) { return _mm256_mul_ps(a.v, b.v); }
  Vec8 &operator+=(Vec8 o) { return *this = *this + o; }
  float sum() const {
    __m128 lo = _mm256_castps256_ps128(v), hi = _mm256_extractf128_ps(v, 1);
    lo = _mm_add_ps(lo, hi);
    lo = _mm_hadd_ps(lo, lo);
    lo = _mm_hadd_ps(lo, lo);
    return _mm_cvtss_f32(lo);
  }
};
template <int N> __m128i rotate(__m128i x) {
  return _mm_or_si128(_mm_slli_epi32(x, N), _mm_srli_epi32(x, 32 - N));
}
static void print(__m128i v) {
  alignas(16) std::uint8_t b[16];
  _mm_store_si128(reinterpret_cast<__m128i *>(b), v);
  for (int x : b)
    std::printf("%02x", x);
  std::puts("");
}
static int count(const std::vector<char> &data, char c) {
  int total = 0;
  std::size_t i = 0;
  const __m256i needle = _mm256_set1_epi8(c);
  for (; i + 32 <= data.size(); i += 32) {
    __m256i block =
        _mm256_loadu_si256(reinterpret_cast<const __m256i *>(&data[i]));
    total += __builtin_popcount(static_cast<unsigned>(
        _mm256_movemask_epi8(_mm256_cmpeq_epi8(block, needle))));
  }
  for (; i < data.size(); ++i)
    total += data[i] == c;
  return total;
}
int main() {
  Vec8 total;
  for (int i = 1; i <= 4; ++i)
    total += Vec8(i) * Vec8(0.5f);
  std::printf("%g\n", total.sum());
  print(rotate<7>(_mm_set1_epi32(0x01020384)));
  std::vector<char> data(100, 'x');
  for (int i = 0; i < 100; i += 7)
    data[i] = 'y';
  std::printf("%d\n", count(data, 'y'));
  std::array<__m128, 2> rows = {_mm_setr_ps(1, 2, 3, 4), _mm_set1_ps(2)};
  rows[0] = _mm_div_ps(rows[0], rows[1]);
  std::printf("%g %g\n", rows[0][1], rows[0][3]);
  std::vector<__m256d> pile(3, _mm256_set1_pd(1.25));
  pile.push_back(
      _mm256_round_pd(pile[0], _MM_FROUND_TO_NEAREST_INT | _MM_FROUND_NO_EXC));
  std::printf("%zu %g %g\n", pile.size(), pile[0][2], pile[3][0]);
  print(_mm_clmulepi64_si128(_mm_set_epi64x(3, 5), _mm_set_epi64x(7, 9), 0x01));
  __m128i half =
      _mm_cvtps_ph(_mm_setr_ps(1, 0.5f, -2, 65504), _MM_FROUND_TO_NEAREST_INT);
  print(half);
  std::printf("%g\n", _mm_cvtph_ps(half)[3]);
  std::printf("%u %u %u %d\n", _lzcnt_u32(1), _tzcnt_u32(8), _blsr_u32(12),
              _bit_scan_reverse(1000));
  std::printf("%x %x %llx\n", _rotl(0x80000001u, 4),
              _rotwl((unsigned short)0x8001, 1), (long long)_bswap64(1));
  int length = _mm_cmpistri(_mm_loadu_si128((const __m128i *)"hello, world!!!"),
                            _mm_set1_epi8('w'), _SIDD_CMP_EQUAL_ANY);
  std::printf("%d %d %d\n", length, _mm_testz_si128(half, _mm_setzero_si128()),
              _mm_comilt_ss(_mm_set_ss(1), _mm_set_ss(2)));
  print(_mm_insert_epi16(_mm_setzero_si128(), 0xffff, 3));
  __m128 sel = _mm_cmp_ps(rows[0], rows[1], _CMP_LT_OQ);
  std::printf("%d %d\n", _mm_movemask_ps(sel), _mm_extract_epi16(half, 3));
  unsigned long long t0 = __rdtsc(), t1 = __rdtsc();
  std::printf("%d\n", t1 >= t0);
  auto twice = [](__m128d x) { return _mm_add_pd(x, x); };
  std::printf("%g\n", _mm_cvtsd_f64(twice(_mm_set1_pd(21))));
  double shifted[2];
  _mm_storeu_pd(shifted,
                _mm_castsi128_pd(_mm_slli_epi64(_mm_set1_epi64x(1), 62)));
  std::printf("%g\n", shifted[0]);
}
