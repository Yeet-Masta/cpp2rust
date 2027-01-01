// ADDITIONAL_COMPILE_FLAGS: -march=icelake-client
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The functions of AVX-512 that take pointers.
#include <immintrin.h>
#include <stdio.h>
#include <string.h>
static int ints[256];
static float floats[64];
static double doubles[64];
static unsigned char mem[1024] __attribute__((aligned(64)));
static unsigned long long hash(const void *p, unsigned long n) {
  const unsigned char *b = p;
  unsigned long long h = 1469598103934665603ull;
  for (unsigned long i = 0; i < n; ++i) {
    h ^= b[i];
    h *= 1099511628211ull;
  }
  return h;
}
#define SHOW(name, v)                                                          \
  do {                                                                         \
    __typeof__(v) x_ = (v);                                                    \
    printf("%s %llx\n", name, hash(&x_, sizeof x_));                           \
  } while (0)
static __m512i I5(int k) {
  __m512i v;
  memcpy(&v, ints + k * 3, 64);
  return v;
}
static __m256i I2(int k) {
  __m256i v;
  memcpy(&v, ints + k * 5 + 1, 32);
  return v;
}
static __m128i I1(int k) {
  __m128i v;
  memcpy(&v, ints + k * 7 + 2, 16);
  return v;
}
static __m512 F5(int k) {
  __m512 v;
  memcpy(&v, floats + k * 3, 64);
  return v;
}
static __m256 F2(int k) {
  __m256 v;
  memcpy(&v, floats + k * 5 + 1, 32);
  return v;
}
static __m128 F1(int k) {
  __m128 v;
  memcpy(&v, floats + k * 7 + 2, 16);
  return v;
}
static __m512d D5(int k) {
  __m512d v;
  memcpy(&v, doubles + k * 3, 64);
  return v;
}
static __m256d D2(int k) {
  __m256d v;
  memcpy(&v, doubles + k * 5 + 1, 32);
  return v;
}
static __m128d D1(int k) {
  __m128d v;
  memcpy(&v, doubles + k * 7 + 2, 16);
  return v;
}
static void init(void) {
  unsigned x = 12345;
  for (int i = 0; i < 256; ++i) {
    x = x * 1664525u + 1013904223u;
    ints[i] = (int)(x ^ x >> 13);
  }
  for (int i = 0; i < 64; ++i) {
    floats[i] = (float)(ints[i] % 2000) / 16.0f;
    doubles[i] = (double)(ints[i + 64] % 3000) / 32.0;
  }
  for (int i = 0; i < 1024; ++i)
    mem[i] = (unsigned char)(ints[i & 255] >> (i & 15));
}
static unsigned char out[1024] __attribute__((aligned(64)));
static int small32[32];
static long long small64[32];
static void clear(void) { memset(out, 0x5a, sizeof out); }
static void init2(void) {
  init();
  for (int i = 0; i < 32; ++i) {
    small32[i] = (i * 7) % 19;
    small64[i] = (i * 5) % 23;
  }
}
#define OUT(name) printf("%s %llx\n", name, hash(out, sizeof out))
static void part0(void) {
  SHOW("_mm512_loadu_si512", _mm512_loadu_si512((void *)(mem + 67)));
  SHOW("_mm512_maskz_loadu_pd",
       _mm512_maskz_loadu_pd((__mmask8)0xb5, (void *)(mem + 67)));
  SHOW("_mm_load_epi32", _mm_load_epi32((void *)(mem + 64)));
  SHOW("_mm_maskz_load_pd",
       _mm_maskz_load_pd((__mmask8)0xb5, (void *)(mem + 64)));
  clear();
  _mm_storeu_epi8((void *)(out + 67), I1(1));
  OUT("_mm_storeu_epi8");
  clear();
  _mm256_mask_storeu_epi8((void *)(out + 67), 0x9a6b57c4u, I2(2));
  OUT("_mm256_mask_storeu_epi8");
  clear();
  _mm512_mask_store_pd((void *)(out + 64), (__mmask8)0xb6, D5(2));
  OUT("_mm512_mask_store_pd");
  clear();
  _mm512_store_epi64((void *)(out + 64), I5(1));
  OUT("_mm512_store_epi64");
  clear();
  _mm512_mask_cvtsepi64_storeu_epi8((void *)(out + 67), (__mmask8)0xb6, I5(2));
  OUT("_mm512_mask_cvtsepi64_storeu_epi8");
  clear();
  _mm_mask_cvtusepi64_storeu_epi8((void *)(out + 67), (__mmask8)0xb6, I1(2));
  OUT("_mm_mask_cvtusepi64_storeu_epi8");
  clear();
  _mm_mask_cvtepi16_storeu_epi8((void *)(out + 67), (__mmask8)0xb6, I1(2));
  OUT("_mm_mask_cvtepi16_storeu_epi8");
  clear();
  SHOW("_kortest_mask32_u8", _kortest_mask32_u8(0x9a6b57c3u, 0x9a6b57c4u, out));
  OUT("_kortest_mask32_u8");
  SHOW("_load_mask16", _load_mask16((__mmask16 *)(mem + 8)));
  clear();
  _store_mask8((__mmask8 *)(out + 8), (__mmask8)0xb6);
  OUT("_store_mask8");
  clear();
  _mm512_stream_ps((void *)(out + 64), F5(1));
  OUT("_mm512_stream_ps");
  SHOW("_mm512_stream_load_si512",
       _mm512_stream_load_si512((void *)(mem + 64)));
  SHOW(
      "_mm512_mask_expandloadu_ps",
      _mm512_mask_expandloadu_ps(F5(0), (__mmask16)0xa6b6, (void *)(mem + 67)));
  clear();
  _mm256_mask_compressstoreu_epi32((void *)(out + 67), (__mmask8)0xb6, I2(2));
  OUT("_mm256_mask_compressstoreu_epi32");
  clear();
  SHOW("_ktest_mask8_u8", _ktest_mask8_u8((__mmask8)0xb5, (__mmask8)0xb6, out));
  OUT("_ktest_mask8_u8");
  SHOW("_mm_mmask_i64gather_epi32",
       _mm_mmask_i64gather_epi32(I1(0), (__mmask8)0xb6,
                                 _mm_loadu_si128((const void *)(small64 + 3)),
                                 (void *)(mem + 64), 4));
  SHOW("_mm512_mask_i32gather_ps",
       _mm512_mask_i32gather_ps(F5(0), (__mmask16)0xa6b6,
                                _mm512_loadu_si512((const void *)(small32 + 3)),
                                (void *)(mem + 64), 4));
  clear();
  _mm512_i64scatter_epi64((void *)(out + 64),
                          _mm512_loadu_si512((const void *)(small64 + 3)),
                          I5(2), 8);
  OUT("_mm512_i64scatter_epi64");
  clear();
  _mm256_mask_i64scatter_pd((void *)(out + 64), (__mmask8)0xb6,
                            _mm256_loadu_si256((const void *)(small64 + 3)),
                            D2(3), 8);
  OUT("_mm256_mask_i64scatter_pd");
  SHOW("_mm512_i32logather_epi64",
       _mm512_i32logather_epi64(_mm512_loadu_si512((const void *)(small32 + 3)),
                                (void *)(mem + 64), 8));
  SHOW("_mm512_mask_i32logather_pd",
       _mm512_mask_i32logather_pd(
           D5(0), (__mmask8)0xb6,
           _mm512_loadu_si512((const void *)(small32 + 3)), (void *)(mem + 64),
           8));
  clear();
  _mm512_i32loscatter_epi64((void *)(out + 64),
                            _mm512_loadu_si512((const void *)(small32 + 3)),
                            I5(2), 8);
  OUT("_mm512_i32loscatter_epi64");
  clear();
  _mm512_mask_i32loscatter_pd((void *)(out + 64), (__mmask8)0xb6,
                              _mm512_loadu_si512((const void *)(small32 + 3)),
                              D5(3), 8);
  OUT("_mm512_mask_i32loscatter_pd");
}
int main(void) {
  if (!(__builtin_cpu_supports("avx512f") &&
        __builtin_cpu_supports("avx512bw") &&
        __builtin_cpu_supports("avx512cd") &&
        __builtin_cpu_supports("avx512dq") &&
        __builtin_cpu_supports("avx512vl") &&
        __builtin_cpu_supports("avx512vbmi") &&
        __builtin_cpu_supports("avx512vbmi2") &&
        __builtin_cpu_supports("avx512bitalg") &&
        __builtin_cpu_supports("avx512vnni") &&
        __builtin_cpu_supports("avx512vpopcntdq") &&
        __builtin_cpu_supports("avx512ifma"))) {
    puts("no AVX-512");
    return 0;
  }
  init2();
  part0();
  return 0;
}
