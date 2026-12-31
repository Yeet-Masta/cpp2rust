// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The functions that take immediate values are macros, which are declared as
// functions for the converter, which calls those of Rust. Those that take
// pointers, or that Rust lacks, are defined here.
#ifndef CPP2RUST_LIBRARY_AVXINTRIN_H
#define CPP2RUST_LIBRARY_AVXINTRIN_H

#define _mm_broadcast_ss __clang_mm_broadcast_ss
#define _mm256_broadcast_ss __clang_mm256_broadcast_ss
#define _mm256_broadcast_sd __clang_mm256_broadcast_sd
#define _mm256_broadcast_pd __clang_mm256_broadcast_pd
#define _mm256_broadcast_ps __clang_mm256_broadcast_ps
#define _mm256_load_pd __clang_mm256_load_pd
#define _mm256_store_pd __clang_mm256_store_pd
#define _mm256_loadu_pd __clang_mm256_loadu_pd
#define _mm256_storeu_pd __clang_mm256_storeu_pd
#define _mm256_stream_pd __clang_mm256_stream_pd
#define _mm256_load_ps __clang_mm256_load_ps
#define _mm256_store_ps __clang_mm256_store_ps
#define _mm256_loadu_ps __clang_mm256_loadu_ps
#define _mm256_storeu_ps __clang_mm256_storeu_ps
#define _mm256_stream_ps __clang_mm256_stream_ps
#define _mm256_load_si256 __clang_mm256_load_si256
#define _mm256_loadu_si256 __clang_mm256_loadu_si256
#define _mm256_lddqu_si256 __clang_mm256_lddqu_si256
#define _mm256_store_si256 __clang_mm256_store_si256
#define _mm256_storeu_si256 __clang_mm256_storeu_si256
#define _mm256_stream_si256 __clang_mm256_stream_si256
#define _mm_maskload_ps __clang_mm_maskload_ps
#define _mm_maskstore_ps __clang_mm_maskstore_ps
#define _mm_maskload_pd __clang_mm_maskload_pd
#define _mm_maskstore_pd __clang_mm_maskstore_pd
#define _mm256_maskload_ps __clang_mm256_maskload_ps
#define _mm256_maskstore_ps __clang_mm256_maskstore_ps
#define _mm256_maskload_pd __clang_mm256_maskload_pd
#define _mm256_maskstore_pd __clang_mm256_maskstore_pd
#define _mm256_loadu2_m128 __clang_mm256_loadu2_m128
#define _mm256_storeu2_m128 __clang_mm256_storeu2_m128
#define _mm256_loadu2_m128d __clang_mm256_loadu2_m128d
#define _mm256_storeu2_m128d __clang_mm256_storeu2_m128d
#define _mm256_loadu2_m128i __clang_mm256_loadu2_m128i
#define _mm256_storeu2_m128i __clang_mm256_storeu2_m128i

#include_next <avxintrin.h>

#undef _mm_broadcast_ss
#undef _mm256_broadcast_ss
#undef _mm256_broadcast_sd
#undef _mm256_broadcast_pd
#undef _mm256_broadcast_ps
#undef _mm256_load_pd
#undef _mm256_store_pd
#undef _mm256_loadu_pd
#undef _mm256_storeu_pd
#undef _mm256_stream_pd
#undef _mm256_load_ps
#undef _mm256_store_ps
#undef _mm256_loadu_ps
#undef _mm256_storeu_ps
#undef _mm256_stream_ps
#undef _mm256_load_si256
#undef _mm256_loadu_si256
#undef _mm256_lddqu_si256
#undef _mm256_store_si256
#undef _mm256_storeu_si256
#undef _mm256_stream_si256
#undef _mm_maskload_ps
#undef _mm_maskstore_ps
#undef _mm_maskload_pd
#undef _mm_maskstore_pd
#undef _mm256_maskload_ps
#undef _mm256_maskstore_ps
#undef _mm256_maskload_pd
#undef _mm256_maskstore_pd
#undef _mm256_loadu2_m128
#undef _mm256_storeu2_m128
#undef _mm256_loadu2_m128d
#undef _mm256_storeu2_m128d
#undef _mm256_loadu2_m128i
#undef _mm256_storeu2_m128i
#undef _mm256_round_pd
#undef _mm256_round_ps
#undef _mm_permute_pd
#undef _mm256_permute_pd
#undef _mm_permute_ps
#undef _mm256_permute_ps
#undef _mm256_permute2f128_pd
#undef _mm256_permute2f128_ps
#undef _mm256_permute2f128_si256
#undef _mm256_blend_pd
#undef _mm256_blend_ps
#undef _mm256_dp_ps
#undef _mm256_shuffle_ps
#undef _mm256_shuffle_pd
#undef _mm256_cmp_pd
#undef _mm256_cmp_ps
#undef _mm256_extract_epi32
#undef _mm256_extract_epi16
#undef _mm256_extract_epi8
#undef _mm256_extract_epi64
#undef _mm256_insert_epi32
#undef _mm256_insert_epi16
#undef _mm256_insert_epi8
#undef _mm256_insert_epi64
#undef _mm256_insertf128_ps
#undef _mm256_insertf128_pd
#undef _mm256_insertf128_si256
#undef _mm256_extractf128_ps
#undef _mm256_extractf128_pd
#undef _mm256_extractf128_si256

#pragma GCC system_header

#ifdef __cplusplus
extern "C" {
#endif
__m256d _mm256_round_pd(__m256d a, int b);
__m256 _mm256_round_ps(__m256 a, int b);
__m128d _mm_permute_pd(__m128d a, int b);
__m256d _mm256_permute_pd(__m256d a, int b);
__m128 _mm_permute_ps(__m128 a, int b);
__m256 _mm256_permute_ps(__m256 a, int b);
__m256d _mm256_permute2f128_pd(__m256d a, __m256d b, int c);
__m256 _mm256_permute2f128_ps(__m256 a, __m256 b, int c);
__m256i _mm256_permute2f128_si256(__m256i a, __m256i b, int c);
__m256d _mm256_blend_pd(__m256d a, __m256d b, int c);
__m256 _mm256_blend_ps(__m256 a, __m256 b, int c);
__m256 _mm256_dp_ps(__m256 a, __m256 b, int c);
__m256 _mm256_shuffle_ps(__m256 a, __m256 b, int c);
__m256d _mm256_shuffle_pd(__m256d a, __m256d b, int c);
__m256d _mm256_cmp_pd(__m256d a, __m256d b, int c);
__m256 _mm256_cmp_ps(__m256 a, __m256 b, int c);
int _mm256_extract_epi32(__m256i a, int b);
int _mm256_extract_epi16(__m256i a, int b);
int _mm256_extract_epi8(__m256i a, int b);
long long _mm256_extract_epi64(__m256i a, int b);
__m256i _mm256_insert_epi32(__m256i a, int b, int c);
__m256i _mm256_insert_epi16(__m256i a, int b, int c);
__m256i _mm256_insert_epi8(__m256i a, int b, int c);
__m256i _mm256_insert_epi64(__m256i a, long long b, int c);
__m256 _mm256_insertf128_ps(__m256 a, __m128 b, int c);
__m256d _mm256_insertf128_pd(__m256d a, __m128d b, int c);
__m256i _mm256_insertf128_si256(__m256i a, __m128i b, int c);
__m128 _mm256_extractf128_ps(__m256 a, int b);
__m128d _mm256_extractf128_pd(__m256d a, int b);
__m128i _mm256_extractf128_si256(__m256i a, int b);
#ifdef __cplusplus
}
#endif

# 154 "avxintrin.h"
static inline __m128 _mm_broadcast_ss(const float *p) {
  return _mm_set1_ps(*p);
}

static inline __m256 _mm256_broadcast_ss(const float *p) {
  return _mm256_set1_ps(*p);
}

static inline __m256d _mm256_broadcast_sd(const double *p) {
  return _mm256_set1_pd(*p);
}

static inline __m256d _mm256_broadcast_pd(const __m128d *p) {
  return _mm256_set_m128d(*p, *p);
}

static inline __m256 _mm256_broadcast_ps(const __m128 *p) {
  return _mm256_set_m128(*p, *p);
}

static inline __m256d _mm256_load_pd(const double *p) {
  __m256d result;
  __builtin_memcpy(&result, p, sizeof result);
  return result;
}

static inline void _mm256_store_pd(double *p, __m256d value) {
  __builtin_memcpy(p, &value, sizeof value);
}

static inline __m256d _mm256_loadu_pd(const double *p) {
  __m256d result;
  __builtin_memcpy(&result, p, sizeof result);
  return result;
}

static inline void _mm256_storeu_pd(double *p, __m256d value) {
  __builtin_memcpy(p, &value, sizeof value);
}

static inline void _mm256_stream_pd(void *p, __m256d value) {
  __builtin_memcpy(p, &value, sizeof value);
}

static inline __m256 _mm256_load_ps(const float *p) {
  __m256 result;
  __builtin_memcpy(&result, p, sizeof result);
  return result;
}

static inline void _mm256_store_ps(float *p, __m256 value) {
  __builtin_memcpy(p, &value, sizeof value);
}

static inline __m256 _mm256_loadu_ps(const float *p) {
  __m256 result;
  __builtin_memcpy(&result, p, sizeof result);
  return result;
}

static inline void _mm256_storeu_ps(float *p, __m256 value) {
  __builtin_memcpy(p, &value, sizeof value);
}

static inline void _mm256_stream_ps(void *p, __m256 value) {
  __builtin_memcpy(p, &value, sizeof value);
}

static inline __m256i _mm256_load_si256(const __m256i *p) {
  __m256i result;
  __builtin_memcpy(&result, p, sizeof result);
  return result;
}

static inline __m256i _mm256_loadu_si256(const __m256i_u *p) {
  __m256i result;
  __builtin_memcpy(&result, p, sizeof result);
  return result;
}

static inline __m256i _mm256_lddqu_si256(const __m256i_u *p) {
  __m256i result;
  __builtin_memcpy(&result, p, sizeof result);
  return result;
}

static inline void _mm256_store_si256(__m256i *p, __m256i value) {
  __builtin_memcpy(p, &value, sizeof value);
}

static inline void _mm256_storeu_si256(__m256i_u *p, __m256i value) {
  __builtin_memcpy(p, &value, sizeof value);
}

static inline void _mm256_stream_si256(void *p, __m256i value) {
  __builtin_memcpy(p, &value, sizeof value);
}

static inline __m128 _mm_maskload_ps(const float *p, __m128i mask) {
  __v4sf result = {0};
  __v4si used = (__v4si)mask;
  for (int i = 0; i < 4; ++i) {
    if (used[i] < 0) {
      result[i] = p[i];
    }
  }
  return (__m128)result;
}

static inline void _mm_maskstore_ps(float *p, __m128i mask, __m128 value) {
  __v4sf lanes = (__v4sf)value;
  __v4si used = (__v4si)mask;
  for (int i = 0; i < 4; ++i) {
    if (used[i] < 0) {
      p[i] = lanes[i];
    }
  }
}

static inline __m128d _mm_maskload_pd(const double *p, __m128i mask) {
  __v2df result = {0};
  __v2di used = (__v2di)mask;
  for (int i = 0; i < 2; ++i) {
    if (used[i] < 0) {
      result[i] = p[i];
    }
  }
  return (__m128d)result;
}

static inline void _mm_maskstore_pd(double *p, __m128i mask, __m128d value) {
  __v2df lanes = (__v2df)value;
  __v2di used = (__v2di)mask;
  for (int i = 0; i < 2; ++i) {
    if (used[i] < 0) {
      p[i] = lanes[i];
    }
  }
}

static inline __m256 _mm256_maskload_ps(const float *p, __m256i mask) {
  __v8sf result = {0};
  __v8si used = (__v8si)mask;
  for (int i = 0; i < 8; ++i) {
    if (used[i] < 0) {
      result[i] = p[i];
    }
  }
  return (__m256)result;
}

static inline void _mm256_maskstore_ps(float *p, __m256i mask, __m256 value) {
  __v8sf lanes = (__v8sf)value;
  __v8si used = (__v8si)mask;
  for (int i = 0; i < 8; ++i) {
    if (used[i] < 0) {
      p[i] = lanes[i];
    }
  }
}

static inline __m256d _mm256_maskload_pd(const double *p, __m256i mask) {
  __v4df result = {0};
  __v4di used = (__v4di)mask;
  for (int i = 0; i < 4; ++i) {
    if (used[i] < 0) {
      result[i] = p[i];
    }
  }
  return (__m256d)result;
}

static inline void _mm256_maskstore_pd(double *p, __m256i mask, __m256d value) {
  __v4df lanes = (__v4df)value;
  __v4di used = (__v4di)mask;
  for (int i = 0; i < 4; ++i) {
    if (used[i] < 0) {
      p[i] = lanes[i];
    }
  }
}

static inline __m256 _mm256_loadu2_m128(const float *high, const float *low) {
  return _mm256_set_m128(_mm_loadu_ps(high), _mm_loadu_ps(low));
}

static inline void _mm256_storeu2_m128(float *high, float *low, __m256 value) {
  _mm_storeu_ps(low, _mm256_castps256_ps128(value));
  _mm_storeu_ps(high, _mm256_extractf128_ps(value, 1));
}

static inline __m256d _mm256_loadu2_m128d(const double *high,
                                          const double *low) {
  return _mm256_set_m128d(_mm_loadu_pd(high), _mm_loadu_pd(low));
}

static inline void _mm256_storeu2_m128d(double *high, double *low,
                                        __m256d value) {
  _mm_storeu_pd(low, _mm256_castpd256_pd128(value));
  _mm_storeu_pd(high, _mm256_extractf128_pd(value, 1));
}

static inline __m256i _mm256_loadu2_m128i(const __m128i_u *high,
                                          const __m128i_u *low) {
  return _mm256_set_m128i(_mm_loadu_si128(high), _mm_loadu_si128(low));
}

static inline void _mm256_storeu2_m128i(__m128i_u *high, __m128i_u *low,
                                        __m256i value) {
  _mm_storeu_si128(low, _mm256_castsi256_si128(value));
  _mm_storeu_si128(high, _mm256_extractf128_si256(value, 1));
}

#endif
