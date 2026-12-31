// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// ADDITIONAL_COMPILE_FLAGS: -mavx2 -mbmi2 -madx -mmovbe
#include <stdio.h>
#include <string.h>
#include <x86intrin.h>
static void show(const char *name, const void *p, int n) {
  unsigned char b[64];
  memcpy(b, p, n);
  printf("%s ", name);
  for (int i = 0; i < n; ++i)
    printf("%02x", b[i]);
  puts("");
}
static __m128i v128i[3];
static __m128 v128[3];
static __m128d v128d[3];
static __m256i v256i[3];
static __m256 v256[3];
static __m256d v256d[3];
static _Alignas(32) unsigned char mem[128], mem2[128];
static void reset(void) {
  for (int i = 0; i < 128; ++i)
    mem[i] = (unsigned char)(i * 7 + 1), mem2[i] = 0x11;
}
int main(void) {
  signed char bytes[96];
  float f[24];
  double d[12];
  for (int i = 0; i < 96; ++i)
    bytes[i] = (signed char)(i * 37 + (i >> 3));
  for (int i = 0; i < 24; ++i)
    f[i] = (i - 9) * 1.75f;
  for (int i = 0; i < 12; ++i)
    d[i] = (i - 4) * 2.25;
  memcpy(v128i, bytes, sizeof v128i);
  memcpy(v256i, bytes, sizeof v256i);
  memcpy(v128, f, sizeof v128);
  memcpy(v256, f, sizeof v256);
  memcpy(v128d, d, sizeof v128d);
  memcpy(v256d, d, sizeof v256d);
  __m128i i4 = _mm_setr_epi32(3, 0, 5, 2), l2 = _mm_set_epi64x(1, 4);
  __m256i i8 = _mm256_setr_epi32(3, 0, 5, 2, 7, 1, 6, 4),
          l4 = _mm256_setr_epi64x(3, 0, 5, 2);
  reset();
  {
    unsigned char r = _addcarry_u32(250, 5, 250, (unsigned int *)mem2);
    show("_addcarry_u32", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  {
    unsigned char r = _subborrow_u32(250, 5, 250, (unsigned int *)mem2);
    show("_subborrow_u32", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  {
    unsigned char r = _addcarry_u64(250, 5, 250, (unsigned long long *)mem2);
    show("_addcarry_u64", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  {
    unsigned char r = _subborrow_u64(250, 5, 250, (unsigned long long *)mem2);
    show("_subborrow_u64", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  {
    unsigned char r = _addcarryx_u32(250, 5, 250, (unsigned int *)mem2);
    show("_addcarryx_u32", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  {
    unsigned char r = _addcarryx_u64(250, 5, 250, (unsigned long long *)mem2);
    show("_addcarryx_u64", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  {
    __m256i r = _mm256_stream_load_si256((void const *)(mem + 0));
    show("_mm256_stream_load_si256", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  {
    __m128i r = _mm_maskload_epi32((int const *)(mem + 0), v128i[0]);
    show("_mm_maskload_epi32", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  _mm_maskstore_epi32((int *)(mem2 + 0), v128i[0], v128i[1]);
  show("_mm_maskstore_epi32", mem2, 64);
  reset();
  {
    __m128i r = _mm_maskload_epi64((long long const *)(mem + 0), v128i[0]);
    show("_mm_maskload_epi64", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  _mm_maskstore_epi64((long long *)(mem2 + 0), v128i[0], v128i[1]);
  show("_mm_maskstore_epi64", mem2, 64);
  reset();
  {
    __m256i r = _mm256_maskload_epi32((int const *)(mem + 0), v256i[0]);
    show("_mm256_maskload_epi32", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  _mm256_maskstore_epi32((int *)(mem2 + 0), v256i[0], v256i[1]);
  show("_mm256_maskstore_epi32", mem2, 64);
  reset();
  {
    __m256i r = _mm256_maskload_epi64((long long const *)(mem + 0), v256i[0]);
    show("_mm256_maskload_epi64", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  _mm256_maskstore_epi64((long long *)(mem2 + 0), v256i[0], v256i[1]);
  show("_mm256_maskstore_epi64", mem2, 64);
  reset();
  {
    __m128i r = _mm_mask_i32gather_epi32(v128i[0], (int const *)(mem + 0), i4,
                                         v128i[1], 4);
    show("_mm_mask_i32gather_epi32", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  {
    __m128i r = _mm_i32gather_epi32((int const *)(mem + 0), i4, 4);
    show("_mm_i32gather_epi32", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  {
    __m128i r = _mm_mask_i32gather_epi64(v128i[0], (long long const *)(mem + 0),
                                         i4, v128i[1], 8);
    show("_mm_mask_i32gather_epi64", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  {
    __m128i r = _mm_i32gather_epi64((long long const *)(mem + 0), i4, 8);
    show("_mm_i32gather_epi64", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  {
    __m128 r = _mm_mask_i32gather_ps(v128[0], (float const *)(mem + 0), i4,
                                     v128[1], 4);
    show("_mm_mask_i32gather_ps", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  {
    __m128 r = _mm_i32gather_ps((float const *)(mem + 0), i4, 4);
    show("_mm_i32gather_ps", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  {
    __m128d r = _mm_mask_i32gather_pd(v128d[0], (double const *)(mem + 0), i4,
                                      v128d[1], 8);
    show("_mm_mask_i32gather_pd", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  {
    __m128d r = _mm_i32gather_pd((double const *)(mem + 0), i4, 8);
    show("_mm_i32gather_pd", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  {
    __m128i r = _mm_mask_i64gather_epi32(v128i[0], (int const *)(mem + 0), l2,
                                         v128i[1], 4);
    show("_mm_mask_i64gather_epi32", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  {
    __m128i r = _mm_i64gather_epi32((int const *)(mem + 0), l2, 4);
    show("_mm_i64gather_epi32", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  {
    __m128i r = _mm_mask_i64gather_epi64(v128i[0], (long long const *)(mem + 0),
                                         l2, v128i[1], 8);
    show("_mm_mask_i64gather_epi64", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  {
    __m128i r = _mm_i64gather_epi64((long long const *)(mem + 0), l2, 8);
    show("_mm_i64gather_epi64", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  {
    __m128 r = _mm_mask_i64gather_ps(v128[0], (float const *)(mem + 0), l2,
                                     v128[1], 4);
    show("_mm_mask_i64gather_ps", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  {
    __m128 r = _mm_i64gather_ps((float const *)(mem + 0), l2, 4);
    show("_mm_i64gather_ps", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  {
    __m128d r = _mm_mask_i64gather_pd(v128d[0], (double const *)(mem + 0), l2,
                                      v128d[1], 8);
    show("_mm_mask_i64gather_pd", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  {
    __m128d r = _mm_i64gather_pd((double const *)(mem + 0), l2, 8);
    show("_mm_i64gather_pd", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  {
    __m256i r = _mm256_mask_i32gather_epi32(v256i[0], (int const *)(mem + 0),
                                            i8, v256i[1], 4);
    show("_mm256_mask_i32gather_epi32", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  {
    __m256i r = _mm256_i32gather_epi32((int const *)(mem + 0), i8, 4);
    show("_mm256_i32gather_epi32", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  {
    __m256i r = _mm256_mask_i32gather_epi64(
        v256i[0], (long long const *)(mem + 0), i4, v256i[1], 8);
    show("_mm256_mask_i32gather_epi64", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  {
    __m256i r = _mm256_i32gather_epi64((long long const *)(mem + 0), i4, 8);
    show("_mm256_i32gather_epi64", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  {
    __m256 r = _mm256_mask_i32gather_ps(v256[0], (float const *)(mem + 0), i8,
                                        v256[1], 4);
    show("_mm256_mask_i32gather_ps", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  {
    __m256 r = _mm256_i32gather_ps((float const *)(mem + 0), i8, 4);
    show("_mm256_i32gather_ps", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  {
    __m256d r = _mm256_mask_i32gather_pd(v256d[0], (double const *)(mem + 0),
                                         i4, v256d[1], 8);
    show("_mm256_mask_i32gather_pd", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  {
    __m256d r = _mm256_i32gather_pd((double const *)(mem + 0), i4, 8);
    show("_mm256_i32gather_pd", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  {
    __m128i r = _mm256_mask_i64gather_epi32(v128i[0], (int const *)(mem + 0),
                                            l4, v128i[1], 4);
    show("_mm256_mask_i64gather_epi32", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  {
    __m128i r = _mm256_i64gather_epi32((int const *)(mem + 0), l4, 4);
    show("_mm256_i64gather_epi32", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  {
    __m256i r = _mm256_mask_i64gather_epi64(
        v256i[0], (long long const *)(mem + 0), l4, v256i[1], 8);
    show("_mm256_mask_i64gather_epi64", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  {
    __m256i r = _mm256_i64gather_epi64((long long const *)(mem + 0), l4, 8);
    show("_mm256_i64gather_epi64", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  {
    __m128 r = _mm256_mask_i64gather_ps(v128[0], (float const *)(mem + 0), l4,
                                        v128[1], 4);
    show("_mm256_mask_i64gather_ps", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  {
    __m128 r = _mm256_i64gather_ps((float const *)(mem + 0), l4, 4);
    show("_mm256_i64gather_ps", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  {
    __m256d r = _mm256_mask_i64gather_pd(v256d[0], (double const *)(mem + 0),
                                         l4, v256d[1], 8);
    show("_mm256_mask_i64gather_pd", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  {
    __m256d r = _mm256_i64gather_pd((double const *)(mem + 0), l4, 8);
    show("_mm256_i64gather_pd", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  {
    __m128 r = _mm_broadcast_ss((float const *)(mem + 0));
    show("_mm_broadcast_ss", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  {
    __m256 r = _mm256_broadcast_ss((float const *)(mem + 0));
    show("_mm256_broadcast_ss", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  {
    __m256d r = _mm256_broadcast_sd((double const *)(mem + 0));
    show("_mm256_broadcast_sd", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  {
    __m256d r = _mm256_broadcast_pd((__m128d const *)(mem + 0));
    show("_mm256_broadcast_pd", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  {
    __m256 r = _mm256_broadcast_ps((__m128 const *)(mem + 0));
    show("_mm256_broadcast_ps", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  {
    __m256d r = _mm256_load_pd((double const *)(mem + 0));
    show("_mm256_load_pd", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  _mm256_store_pd((double *)(mem2 + 0), v256d[0]);
  show("_mm256_store_pd", mem2, 64);
  reset();
  {
    __m256d r = _mm256_loadu_pd((double const *)(mem + 0));
    show("_mm256_loadu_pd", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  _mm256_storeu_pd((double *)(mem2 + 0), v256d[0]);
  show("_mm256_storeu_pd", mem2, 64);
  reset();
  _mm256_stream_pd((void *)(mem2 + 0), v256d[0]);
  show("_mm256_stream_pd", mem2, 64);
  reset();
  {
    __m256 r = _mm256_load_ps((float const *)(mem + 0));
    show("_mm256_load_ps", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  _mm256_store_ps((float *)(mem2 + 0), v256[0]);
  show("_mm256_store_ps", mem2, 64);
  reset();
  {
    __m256 r = _mm256_loadu_ps((float const *)(mem + 0));
    show("_mm256_loadu_ps", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  _mm256_storeu_ps((float *)(mem2 + 0), v256[0]);
  show("_mm256_storeu_ps", mem2, 64);
  reset();
  _mm256_stream_ps((void *)(mem2 + 0), v256[0]);
  show("_mm256_stream_ps", mem2, 64);
  reset();
  {
    __m256i r = _mm256_load_si256((__m256i const *)(mem + 0));
    show("_mm256_load_si256", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  {
    __m256i r = _mm256_loadu_si256((__m256i_u const *)(mem + 0));
    show("_mm256_loadu_si256", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  {
    __m256i r = _mm256_lddqu_si256((__m256i_u const *)(mem + 0));
    show("_mm256_lddqu_si256", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  _mm256_store_si256((__m256i *)(mem2 + 0), v256i[0]);
  show("_mm256_store_si256", mem2, 64);
  reset();
  _mm256_storeu_si256((__m256i_u *)(mem2 + 0), v256i[0]);
  show("_mm256_storeu_si256", mem2, 64);
  reset();
  _mm256_stream_si256((void *)(mem2 + 0), v256i[0]);
  show("_mm256_stream_si256", mem2, 64);
  reset();
  {
    __m128 r = _mm_maskload_ps((float const *)(mem + 0), v128i[0]);
    show("_mm_maskload_ps", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  _mm_maskstore_ps((float *)(mem2 + 0), v128i[0], v128[1]);
  show("_mm_maskstore_ps", mem2, 64);
  reset();
  {
    __m128d r = _mm_maskload_pd((double const *)(mem + 0), v128i[0]);
    show("_mm_maskload_pd", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  _mm_maskstore_pd((double *)(mem2 + 0), v128i[0], v128d[1]);
  show("_mm_maskstore_pd", mem2, 64);
  reset();
  {
    __m256 r = _mm256_maskload_ps((float const *)(mem + 0), v256i[0]);
    show("_mm256_maskload_ps", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  _mm256_maskstore_ps((float *)(mem2 + 0), v256i[0], v256[1]);
  show("_mm256_maskstore_ps", mem2, 64);
  reset();
  {
    __m256d r = _mm256_maskload_pd((double const *)(mem + 0), v256i[0]);
    show("_mm256_maskload_pd", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  _mm256_maskstore_pd((double *)(mem2 + 0), v256i[0], v256d[1]);
  show("_mm256_maskstore_pd", mem2, 64);
  reset();
  {
    __m256 r =
        _mm256_loadu2_m128((float const *)(mem + 0), (float const *)(mem + 32));
    show("_mm256_loadu2_m128", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  _mm256_storeu2_m128((float *)(mem2 + 0), (float *)(mem2 + 32), v256[0]);
  show("_mm256_storeu2_m128", mem2, 64);
  reset();
  {
    __m256d r = _mm256_loadu2_m128d((double const *)(mem + 0),
                                    (double const *)(mem + 32));
    show("_mm256_loadu2_m128d", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  _mm256_storeu2_m128d((double *)(mem2 + 0), (double *)(mem2 + 32), v256d[0]);
  show("_mm256_storeu2_m128d", mem2, 64);
  reset();
  {
    __m256i r = _mm256_loadu2_m128i((__m128i_u const *)(mem + 0),
                                    (__m128i_u const *)(mem + 32));
    show("_mm256_loadu2_m128i", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  _mm256_storeu2_m128i((__m128i_u *)(mem2 + 0), (__m128i_u *)(mem2 + 32),
                       v256i[0]);
  show("_mm256_storeu2_m128i", mem2, 64);
  reset();
  {
    unsigned int r = _mulx_u32(250, 5, (unsigned int *)mem2);
    show("_mulx_u32", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  {
    unsigned long long r = _mulx_u64(250, 5, (unsigned long long *)mem2);
    show("_mulx_u64", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  {
    __m128d r = _mm_load_pd((double const *)(mem + 0));
    show("_mm_load_pd", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  {
    __m128d r = _mm_loadu_pd((double const *)(mem + 0));
    show("_mm_loadu_pd", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  {
    __m128d r = _mm_load1_pd((double const *)(mem + 0));
    show("_mm_load1_pd", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  {
    __m128d r = _mm_loadr_pd((double const *)(mem + 0));
    show("_mm_loadr_pd", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  {
    __m128d r = _mm_load_sd((double const *)(mem + 0));
    show("_mm_load_sd", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  {
    __m128d r = _mm_loadh_pd(v128d[0], (double const *)(mem + 0));
    show("_mm_loadh_pd", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  {
    __m128d r = _mm_loadl_pd(v128d[0], (double const *)(mem + 0));
    show("_mm_loadl_pd", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  _mm_store_sd((double *)(mem2 + 0), v128d[0]);
  show("_mm_store_sd", mem2, 64);
  reset();
  _mm_storel_pd((double *)(mem2 + 0), v128d[0]);
  show("_mm_storel_pd", mem2, 64);
  reset();
  _mm_storeh_pd((double *)(mem2 + 0), v128d[0]);
  show("_mm_storeh_pd", mem2, 64);
  reset();
  _mm_store_pd((double *)(mem2 + 0), v128d[0]);
  show("_mm_store_pd", mem2, 64);
  reset();
  _mm_storeu_pd((double *)(mem2 + 0), v128d[0]);
  show("_mm_storeu_pd", mem2, 64);
  reset();
  _mm_store1_pd((double *)(mem2 + 0), v128d[0]);
  show("_mm_store1_pd", mem2, 64);
  reset();
  _mm_store_pd1((double *)(mem2 + 0), v128d[0]);
  show("_mm_store_pd1", mem2, 64);
  reset();
  _mm_storer_pd((double *)(mem2 + 0), v128d[0]);
  show("_mm_storer_pd", mem2, 64);
  reset();
  {
    __m128i r = _mm_load_si128((__m128i const *)(mem + 0));
    show("_mm_load_si128", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  {
    __m128i r = _mm_loadu_si128((__m128i_u const *)(mem + 0));
    show("_mm_loadu_si128", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  {
    __m128i r = _mm_loadu_si64((void const *)(mem + 0));
    show("_mm_loadu_si64", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  _mm_storeu_si64((void *)(mem2 + 0), v128i[0]);
  show("_mm_storeu_si64", mem2, 64);
  reset();
  {
    __m128i r = _mm_loadu_si32((void const *)(mem + 0));
    show("_mm_loadu_si32", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  _mm_storeu_si32((void *)(mem2 + 0), v128i[0]);
  show("_mm_storeu_si32", mem2, 64);
  reset();
  {
    __m128i r = _mm_loadu_si16((void const *)(mem + 0));
    show("_mm_loadu_si16", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  _mm_storeu_si16((void *)(mem2 + 0), v128i[0]);
  show("_mm_storeu_si16", mem2, 64);
  reset();
  {
    __m128i r = _mm_loadl_epi64((__m128i_u const *)(mem + 0));
    show("_mm_loadl_epi64", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  _mm_storel_epi64((__m128i_u *)(mem2 + 0), v128i[0]);
  show("_mm_storel_epi64", mem2, 64);
  reset();
  _mm_store_si128((__m128i *)(mem2 + 0), v128i[0]);
  show("_mm_store_si128", mem2, 64);
  reset();
  _mm_storeu_si128((__m128i_u *)(mem2 + 0), v128i[0]);
  show("_mm_storeu_si128", mem2, 64);
  reset();
  _mm_stream_pd((void *)(mem2 + 0), v128d[0]);
  show("_mm_stream_pd", mem2, 64);
  reset();
  _mm_stream_si128((void *)(mem2 + 0), v128i[0]);
  show("_mm_stream_si128", mem2, 64);
  reset();
  _mm_stream_si32((void *)(mem2 + 0), 250);
  show("_mm_stream_si32", mem2, 64);
  reset();
  _mm_stream_si64((void *)(mem2 + 0), 250);
  show("_mm_stream_si64", mem2, 64);
  reset();
  _mm_maskmoveu_si128(v128i[0], v128i[1], (char *)(mem2 + 0));
  show("_mm_maskmoveu_si128", mem2, 64);
  reset();
  {
    short r = _loadbe_i16((void const *)(mem + 0));
    show("_loadbe_i16", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  _storebe_i16((void *)(mem2 + 0), 250);
  show("_storebe_i16", mem2, 64);
  reset();
  {
    int r = _loadbe_i32((void const *)(mem + 0));
    show("_loadbe_i32", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  _storebe_i32((void *)(mem2 + 0), 250);
  show("_storebe_i32", mem2, 64);
  reset();
  {
    long long r = _loadbe_i64((void const *)(mem + 0));
    show("_loadbe_i64", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  _storebe_i64((void *)(mem2 + 0), 250);
  show("_storebe_i64", mem2, 64);
  reset();
  {
    __m128i r = _mm_lddqu_si128((__m128i_u const *)(mem + 0));
    show("_mm_lddqu_si128", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  {
    __m128i r = _mm_stream_load_si128((void const *)(mem + 0));
    show("_mm_stream_load_si128", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  {
    __m128 r = _mm_load_ps((float const *)(mem + 0));
    show("_mm_load_ps", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  {
    __m128 r = _mm_loadu_ps((float const *)(mem + 0));
    show("_mm_loadu_ps", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  {
    __m128 r = _mm_load_ss((float const *)(mem + 0));
    show("_mm_load_ss", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  {
    __m128 r = _mm_load1_ps((float const *)(mem + 0));
    show("_mm_load1_ps", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  {
    __m128 r = _mm_loadr_ps((float const *)(mem + 0));
    show("_mm_loadr_ps", &r, sizeof r);
    show("+", mem2, 8);
  }
  reset();
  _mm_store_ss((float *)(mem2 + 0), v128[0]);
  show("_mm_store_ss", mem2, 64);
  reset();
  _mm_store_ps((float *)(mem2 + 0), v128[0]);
  show("_mm_store_ps", mem2, 64);
  reset();
  _mm_storeu_ps((float *)(mem2 + 0), v128[0]);
  show("_mm_storeu_ps", mem2, 64);
  reset();
  _mm_stream_ps((void *)(mem2 + 0), v128[0]);
  show("_mm_stream_ps", mem2, 64);
  reset();
  _mm_store1_ps((float *)(mem2 + 0), v128[0]);
  show("_mm_store1_ps", mem2, 64);
  reset();
  _mm_store_ps1((float *)(mem2 + 0), v128[0]);
  show("_mm_store_ps1", mem2, 64);
  reset();
  _mm_storer_ps((float *)(mem2 + 0), v128[0]);
  show("_mm_storer_ps", mem2, 64);
  return 0;
}
