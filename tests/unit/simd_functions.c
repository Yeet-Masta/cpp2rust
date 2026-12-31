// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// ADDITIONAL_COMPILE_FLAGS: -mavx2 -mfma -mbmi2 -maes -msse4.2 -mpopcnt
#include <immintrin.h>
#include <stdio.h>
#include <string.h>
static void show(const char *name, __m128i v) {
  int a[4];
  _mm_storeu_si128((__m128i *)a, v);
  printf("%s: %d %d %d %d\n", name, a[0], a[1], a[2], a[3]);
}
static float dot(const float *a, const float *b, size_t n) {
  __m128 sum = _mm_setzero_ps();
  size_t i = 0;
  for (; i + 4 <= n; i += 4)
    sum = _mm_add_ps(sum, _mm_mul_ps(_mm_loadu_ps(a + i), _mm_loadu_ps(b + i)));
  __m128 high = _mm_movehl_ps(sum, sum);
  sum = _mm_add_ps(sum, high);
  sum = _mm_add_ss(sum, _mm_shuffle_ps(sum, sum, 1));
  float result = _mm_cvtss_f32(sum);
  for (; i < n; ++i)
    result += a[i] * b[i];
  return result;
}
static size_t length(const char *s) {
  size_t n = 0;
  for (;; n += 16) {
    __m128i chunk = _mm_loadu_si128((const __m128i *)(s + n));
    int mask = _mm_movemask_epi8(_mm_cmpeq_epi8(chunk, _mm_setzero_si128()));
    if (mask)
      return n + (size_t)__builtin_ctz((unsigned)mask);
  }
}
int main(void) {
  float a[10], b[10];
  for (int i = 0; i < 10; ++i)
    a[i] = i, b[i] = 10 - i;
  printf("%g\n", dot(a, b, 10));
  char text[64] = "how long is this text?";
  printf("%zu\n", length(text));
  __m128i v = _mm_set_epi32(4, 3, 2, 1);
  show("v", v);
  show("shuffle", _mm_shuffle_epi32(v, _MM_SHUFFLE(0, 1, 2, 3)));
  int n = 3;
  show("shift", _mm_slli_epi32(v, n));
  show("shift2", _mm_srai_epi32(_mm_set1_epi32(-64), 2));
  show("sum", _mm_add_epi32(v, _mm_set1_epi32(0xFFFFFFFF)));
  show("unpack", _mm_unpacklo_epi16(v, _mm_set1_epi16(1)));
  show("bytes", _mm_slli_si128(v, 4));
  show("max", _mm_max_epi32(v, _mm_set1_epi32(2)));
  show("blend", _mm_blendv_epi8(v, _mm_set1_epi32(9),
                                _mm_cmpgt_epi32(v, _mm_set1_epi32(2))));
  printf("%d %d\n", _mm_extract_epi32(v, 2), _mm_cvtsi128_si32(v));
  __m256i w = _mm256_setr_epi32(1, 2, 3, 4, 5, 6, 7, 8);
  w = _mm256_mullo_epi32(w, w);
  w = _mm256_permutevar8x32_epi32(w, _mm256_setr_epi32(7, 6, 5, 4, 3, 2, 1, 0));
  int out[8];
  _mm256_storeu_si256((__m256i *)out, w);
  for (int i = 0; i < 8; ++i)
    printf("%d ", out[i]);
  puts("");
  __m256d d = _mm256_fmadd_pd(_mm256_set1_pd(2), _mm256_setr_pd(1, 2, 3, 4),
                              _mm256_set1_pd(0.5));
  double r[4];
  _mm256_storeu_pd(r, d);
  printf("%g %g %g %g\n", r[0], r[1], r[2], r[3]);
  int table[16];
  for (int i = 0; i < 16; ++i)
    table[i] = i * 100;
  show("gather", _mm_i32gather_epi32(table, _mm_setr_epi32(3, 1, 15, 7), 4));
  __m128d p = _mm_sqrt_pd(_mm_set_pd(9, 16));
  printf("%g %g %d\n", p[0], _mm_cvtsd_f64(_mm_unpackhi_pd(p, p)),
         _mm_movemask_pd(_mm_cmplt_pd(p, _mm_set1_pd(3.5))));
  printf("%u %d %llu\n", _mm_crc32_u8(0, 65), _mm_popcnt_u32(255),
         _pext_u64(0xf0f0, 0xff00));
  unsigned long long high, low = _mulx_u64(1ull << 63, 6, &high);
  printf("%llu %llu\n", high, low);
  unsigned sum;
  unsigned char carry = _addcarry_u32(1, 0xffffffff, 1, &sum);
  printf("%u %d\n", sum, carry);
  __m128i key = _mm_aesenc_si128(v, _mm_set1_epi8(7));
  show("aes", key);
  show("aligned", _mm_alignr_epi8(v, v, 8));
  float *m = _mm_malloc(64, 32);
  _mm256_store_ps(m, _mm256_set1_ps(1.5f));
  _mm256_maskstore_ps(m, _mm256_setr_epi32(-1, 0, 0, 0, 0, 0, 0, -1),
                      _mm256_setzero_ps());
  printf("%g %g %g\n", m[0], m[1], m[7]);
  _mm_free(m);
  printf("%d\n", __builtin_cpu_supports("sse2") != 0);
  _mm_prefetch(text, _MM_HINT_T0);
  _mm_pause();
  _mm_sfence();
  __m128 r0 = _mm_setr_ps(1, 2, 3, 4), r1 = _mm_setr_ps(5, 6, 7, 8), r2 = r0,
         r3 = r1;
  _MM_TRANSPOSE4_PS(r0, r1, r2, r3);
  printf("%g %g %g\n", r0[1], r1[0], r3[3]);
  return 0;
}
