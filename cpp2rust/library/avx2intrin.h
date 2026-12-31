// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The functions that take immediate values are macros, which are declared as
// functions for the converter, which calls those of Rust. Those that take
// pointers, or that Rust lacks, are defined here.
#ifndef CPP2RUST_LIBRARY_AVX2INTRIN_H
#define CPP2RUST_LIBRARY_AVX2INTRIN_H

#define _mm256_stream_load_si256 __clang_mm256_stream_load_si256
#define _mm_maskload_epi32 __clang_mm_maskload_epi32
#define _mm_maskstore_epi32 __clang_mm_maskstore_epi32
#define _mm_maskload_epi64 __clang_mm_maskload_epi64
#define _mm_maskstore_epi64 __clang_mm_maskstore_epi64
#define _mm256_maskload_epi32 __clang_mm256_maskload_epi32
#define _mm256_maskstore_epi32 __clang_mm256_maskstore_epi32
#define _mm256_maskload_epi64 __clang_mm256_maskload_epi64
#define _mm256_maskstore_epi64 __clang_mm256_maskstore_epi64

#include_next <avx2intrin.h>

#undef _mm256_stream_load_si256
#undef _mm_maskload_epi32
#undef _mm_maskstore_epi32
#undef _mm_maskload_epi64
#undef _mm_maskstore_epi64
#undef _mm256_maskload_epi32
#undef _mm256_maskstore_epi32
#undef _mm256_maskload_epi64
#undef _mm256_maskstore_epi64
#undef _mm_mask_i32gather_epi32
#undef _mm_i32gather_epi32
#undef _mm_mask_i32gather_epi64
#undef _mm_i32gather_epi64
#undef _mm_mask_i32gather_ps
#undef _mm_i32gather_ps
#undef _mm_mask_i32gather_pd
#undef _mm_i32gather_pd
#undef _mm_mask_i64gather_epi32
#undef _mm_i64gather_epi32
#undef _mm_mask_i64gather_epi64
#undef _mm_i64gather_epi64
#undef _mm_mask_i64gather_ps
#undef _mm_i64gather_ps
#undef _mm_mask_i64gather_pd
#undef _mm_i64gather_pd
#undef _mm256_mask_i32gather_epi32
#undef _mm256_i32gather_epi32
#undef _mm256_mask_i32gather_epi64
#undef _mm256_i32gather_epi64
#undef _mm256_mask_i32gather_ps
#undef _mm256_i32gather_ps
#undef _mm256_mask_i32gather_pd
#undef _mm256_i32gather_pd
#undef _mm256_mask_i64gather_epi32
#undef _mm256_i64gather_epi32
#undef _mm256_mask_i64gather_epi64
#undef _mm256_i64gather_epi64
#undef _mm256_mask_i64gather_ps
#undef _mm256_i64gather_ps
#undef _mm256_mask_i64gather_pd
#undef _mm256_i64gather_pd
#undef _mm256_mpsadbw_epu8
#undef _mm256_alignr_epi8
#undef _mm256_blend_epi16
#undef _mm256_shuffle_epi32
#undef _mm256_shufflehi_epi16
#undef _mm256_shufflelo_epi16
#undef _mm256_slli_si256
#undef _mm256_bslli_epi128
#undef _mm256_srli_si256
#undef _mm256_bsrli_epi128
#undef _mm_blend_epi32
#undef _mm256_blend_epi32
#undef _mm256_permute4x64_pd
#undef _mm256_permute4x64_epi64
#undef _mm256_permute2x128_si256
#undef _mm256_extracti128_si256
#undef _mm256_inserti128_si256

#pragma GCC system_header

#ifdef __cplusplus
extern "C" {
#endif
__m256i _mm256_mpsadbw_epu8(__m256i a, __m256i b, int c);
__m256i _mm256_alignr_epi8(__m256i a, __m256i b, int c);
__m256i _mm256_blend_epi16(__m256i a, __m256i b, int c);
__m256i _mm256_shuffle_epi32(__m256i a, int b);
__m256i _mm256_shufflehi_epi16(__m256i a, int b);
__m256i _mm256_shufflelo_epi16(__m256i a, int b);
__m256i _mm256_slli_si256(__m256i a, int b);
__m256i _mm256_bslli_epi128(__m256i a, int b);
__m256i _mm256_srli_si256(__m256i a, int b);
__m256i _mm256_bsrli_epi128(__m256i a, int b);
__m128i _mm_blend_epi32(__m128i a, __m128i b, int c);
__m256i _mm256_blend_epi32(__m256i a, __m256i b, int c);
__m256d _mm256_permute4x64_pd(__m256d a, int b);
__m256i _mm256_permute4x64_epi64(__m256i a, int b);
__m256i _mm256_permute2x128_si256(__m256i a, __m256i b, int c);
__m128i _mm256_extracti128_si256(__m256i a, int b);
__m256i _mm256_inserti128_si256(__m256i a, __m128i b, int c);
#ifdef __cplusplus
}
#endif

# 108 "avx2intrin.h"
static inline __m256i _mm256_stream_load_si256(const void *p) {
  return _mm256_load_si256((const __m256i *)p);
}

static inline __m128i _mm_maskload_epi32(const int *p, __m128i mask) {
  __v4si result = {0};
  __v4si used = (__v4si)mask;
  for (int i = 0; i < 4; ++i) {
    if (used[i] < 0) {
      result[i] = p[i];
    }
  }
  return (__m128i)result;
}

static inline void _mm_maskstore_epi32(int *p, __m128i mask, __m128i value) {
  __v4si lanes = (__v4si)value;
  __v4si used = (__v4si)mask;
  for (int i = 0; i < 4; ++i) {
    if (used[i] < 0) {
      p[i] = lanes[i];
    }
  }
}

static inline __m128i _mm_maskload_epi64(const long long *p, __m128i mask) {
  __v2di result = {0};
  __v2di used = (__v2di)mask;
  for (int i = 0; i < 2; ++i) {
    if (used[i] < 0) {
      result[i] = p[i];
    }
  }
  return (__m128i)result;
}

static inline void _mm_maskstore_epi64(long long *p, __m128i mask,
                                       __m128i value) {
  __v2di lanes = (__v2di)value;
  __v2di used = (__v2di)mask;
  for (int i = 0; i < 2; ++i) {
    if (used[i] < 0) {
      p[i] = lanes[i];
    }
  }
}

static inline __m256i _mm256_maskload_epi32(const int *p, __m256i mask) {
  __v8si result = {0};
  __v8si used = (__v8si)mask;
  for (int i = 0; i < 8; ++i) {
    if (used[i] < 0) {
      result[i] = p[i];
    }
  }
  return (__m256i)result;
}

static inline void _mm256_maskstore_epi32(int *p, __m256i mask, __m256i value) {
  __v8si lanes = (__v8si)value;
  __v8si used = (__v8si)mask;
  for (int i = 0; i < 8; ++i) {
    if (used[i] < 0) {
      p[i] = lanes[i];
    }
  }
}

static inline __m256i _mm256_maskload_epi64(const long long *p, __m256i mask) {
  __v4di result = {0};
  __v4di used = (__v4di)mask;
  for (int i = 0; i < 4; ++i) {
    if (used[i] < 0) {
      result[i] = p[i];
    }
  }
  return (__m256i)result;
}

static inline void _mm256_maskstore_epi64(long long *p, __m256i mask,
                                          __m256i value) {
  __v4di lanes = (__v4di)value;
  __v4di used = (__v4di)mask;
  for (int i = 0; i < 4; ++i) {
    if (used[i] < 0) {
      p[i] = lanes[i];
    }
  }
}

static inline __m128i _mm_mask_i32gather_epi32(__m128i other, const int *p,
                                               __m128i index, __m128i mask,
                                               int scale) {
  __v4si result = {0}, others = (__v4si)other;
  __v4si indices = (__v4si)index;
  __v4si used = (__v4si)mask;
  for (int i = 0; i < 4; ++i) {
    result[i] = others[i];
    if (used[i] < 0) {
      int value;
      __builtin_memcpy(&value, (const char *)p + (long long)indices[i] * scale,
                       sizeof value);
      result[i] = value;
    }
  }
  return (__m128i)result;
}

static inline __m128i _mm_i32gather_epi32(const int *p, __m128i index,
                                          int scale) {
  __v4si result = {0};
  __v4si indices = (__v4si)index;
  for (int i = 0; i < 4; ++i) {
    int value;
    __builtin_memcpy(&value, (const char *)p + (long long)indices[i] * scale,
                     sizeof value);
    result[i] = value;
  }
  return (__m128i)result;
}

static inline __m128i _mm_mask_i32gather_epi64(__m128i other,
                                               const long long *p,
                                               __m128i index, __m128i mask,
                                               int scale) {
  __v2di result = {0}, others = (__v2di)other;
  __v4si indices = (__v4si)index;
  __v2di used = (__v2di)mask;
  for (int i = 0; i < 2; ++i) {
    result[i] = others[i];
    if (used[i] < 0) {
      long long value;
      __builtin_memcpy(&value, (const char *)p + (long long)indices[i] * scale,
                       sizeof value);
      result[i] = value;
    }
  }
  return (__m128i)result;
}

static inline __m128i _mm_i32gather_epi64(const long long *p, __m128i index,
                                          int scale) {
  __v2di result = {0};
  __v4si indices = (__v4si)index;
  for (int i = 0; i < 2; ++i) {
    long long value;
    __builtin_memcpy(&value, (const char *)p + (long long)indices[i] * scale,
                     sizeof value);
    result[i] = value;
  }
  return (__m128i)result;
}

static inline __m128 _mm_mask_i32gather_ps(__m128 other, const float *p,
                                           __m128i index, __m128 mask,
                                           int scale) {
  __v4sf result = {0}, others = (__v4sf)other;
  __v4si indices = (__v4si)index;
  __v4si used = (__v4si)mask;
  for (int i = 0; i < 4; ++i) {
    result[i] = others[i];
    if (used[i] < 0) {
      float value;
      __builtin_memcpy(&value, (const char *)p + (long long)indices[i] * scale,
                       sizeof value);
      result[i] = value;
    }
  }
  return (__m128)result;
}

static inline __m128 _mm_i32gather_ps(const float *p, __m128i index,
                                      int scale) {
  __v4sf result = {0};
  __v4si indices = (__v4si)index;
  for (int i = 0; i < 4; ++i) {
    float value;
    __builtin_memcpy(&value, (const char *)p + (long long)indices[i] * scale,
                     sizeof value);
    result[i] = value;
  }
  return (__m128)result;
}

static inline __m128d _mm_mask_i32gather_pd(__m128d other, const double *p,
                                            __m128i index, __m128d mask,
                                            int scale) {
  __v2df result = {0}, others = (__v2df)other;
  __v4si indices = (__v4si)index;
  __v2di used = (__v2di)mask;
  for (int i = 0; i < 2; ++i) {
    result[i] = others[i];
    if (used[i] < 0) {
      double value;
      __builtin_memcpy(&value, (const char *)p + (long long)indices[i] * scale,
                       sizeof value);
      result[i] = value;
    }
  }
  return (__m128d)result;
}

static inline __m128d _mm_i32gather_pd(const double *p, __m128i index,
                                       int scale) {
  __v2df result = {0};
  __v4si indices = (__v4si)index;
  for (int i = 0; i < 2; ++i) {
    double value;
    __builtin_memcpy(&value, (const char *)p + (long long)indices[i] * scale,
                     sizeof value);
    result[i] = value;
  }
  return (__m128d)result;
}

static inline __m128i _mm_mask_i64gather_epi32(__m128i other, const int *p,
                                               __m128i index, __m128i mask,
                                               int scale) {
  __v4si result = {0}, others = (__v4si)other;
  __v2di indices = (__v2di)index;
  __v4si used = (__v4si)mask;
  for (int i = 0; i < 2; ++i) {
    result[i] = others[i];
    if (used[i] < 0) {
      int value;
      __builtin_memcpy(&value, (const char *)p + (long long)indices[i] * scale,
                       sizeof value);
      result[i] = value;
    }
  }
  return (__m128i)result;
}

static inline __m128i _mm_i64gather_epi32(const int *p, __m128i index,
                                          int scale) {
  __v4si result = {0};
  __v2di indices = (__v2di)index;
  for (int i = 0; i < 2; ++i) {
    int value;
    __builtin_memcpy(&value, (const char *)p + (long long)indices[i] * scale,
                     sizeof value);
    result[i] = value;
  }
  return (__m128i)result;
}

static inline __m128i _mm_mask_i64gather_epi64(__m128i other,
                                               const long long *p,
                                               __m128i index, __m128i mask,
                                               int scale) {
  __v2di result = {0}, others = (__v2di)other;
  __v2di indices = (__v2di)index;
  __v2di used = (__v2di)mask;
  for (int i = 0; i < 2; ++i) {
    result[i] = others[i];
    if (used[i] < 0) {
      long long value;
      __builtin_memcpy(&value, (const char *)p + (long long)indices[i] * scale,
                       sizeof value);
      result[i] = value;
    }
  }
  return (__m128i)result;
}

static inline __m128i _mm_i64gather_epi64(const long long *p, __m128i index,
                                          int scale) {
  __v2di result = {0};
  __v2di indices = (__v2di)index;
  for (int i = 0; i < 2; ++i) {
    long long value;
    __builtin_memcpy(&value, (const char *)p + (long long)indices[i] * scale,
                     sizeof value);
    result[i] = value;
  }
  return (__m128i)result;
}

static inline __m128 _mm_mask_i64gather_ps(__m128 other, const float *p,
                                           __m128i index, __m128 mask,
                                           int scale) {
  __v4sf result = {0}, others = (__v4sf)other;
  __v2di indices = (__v2di)index;
  __v4si used = (__v4si)mask;
  for (int i = 0; i < 2; ++i) {
    result[i] = others[i];
    if (used[i] < 0) {
      float value;
      __builtin_memcpy(&value, (const char *)p + (long long)indices[i] * scale,
                       sizeof value);
      result[i] = value;
    }
  }
  return (__m128)result;
}

static inline __m128 _mm_i64gather_ps(const float *p, __m128i index,
                                      int scale) {
  __v4sf result = {0};
  __v2di indices = (__v2di)index;
  for (int i = 0; i < 2; ++i) {
    float value;
    __builtin_memcpy(&value, (const char *)p + (long long)indices[i] * scale,
                     sizeof value);
    result[i] = value;
  }
  return (__m128)result;
}

static inline __m128d _mm_mask_i64gather_pd(__m128d other, const double *p,
                                            __m128i index, __m128d mask,
                                            int scale) {
  __v2df result = {0}, others = (__v2df)other;
  __v2di indices = (__v2di)index;
  __v2di used = (__v2di)mask;
  for (int i = 0; i < 2; ++i) {
    result[i] = others[i];
    if (used[i] < 0) {
      double value;
      __builtin_memcpy(&value, (const char *)p + (long long)indices[i] * scale,
                       sizeof value);
      result[i] = value;
    }
  }
  return (__m128d)result;
}

static inline __m128d _mm_i64gather_pd(const double *p, __m128i index,
                                       int scale) {
  __v2df result = {0};
  __v2di indices = (__v2di)index;
  for (int i = 0; i < 2; ++i) {
    double value;
    __builtin_memcpy(&value, (const char *)p + (long long)indices[i] * scale,
                     sizeof value);
    result[i] = value;
  }
  return (__m128d)result;
}

static inline __m256i _mm256_mask_i32gather_epi32(__m256i other, const int *p,
                                                  __m256i index, __m256i mask,
                                                  int scale) {
  __v8si result = {0}, others = (__v8si)other;
  __v8si indices = (__v8si)index;
  __v8si used = (__v8si)mask;
  for (int i = 0; i < 8; ++i) {
    result[i] = others[i];
    if (used[i] < 0) {
      int value;
      __builtin_memcpy(&value, (const char *)p + (long long)indices[i] * scale,
                       sizeof value);
      result[i] = value;
    }
  }
  return (__m256i)result;
}

static inline __m256i _mm256_i32gather_epi32(const int *p, __m256i index,
                                             int scale) {
  __v8si result = {0};
  __v8si indices = (__v8si)index;
  for (int i = 0; i < 8; ++i) {
    int value;
    __builtin_memcpy(&value, (const char *)p + (long long)indices[i] * scale,
                     sizeof value);
    result[i] = value;
  }
  return (__m256i)result;
}

static inline __m256i _mm256_mask_i32gather_epi64(__m256i other,
                                                  const long long *p,
                                                  __m128i index, __m256i mask,
                                                  int scale) {
  __v4di result = {0}, others = (__v4di)other;
  __v4si indices = (__v4si)index;
  __v4di used = (__v4di)mask;
  for (int i = 0; i < 4; ++i) {
    result[i] = others[i];
    if (used[i] < 0) {
      long long value;
      __builtin_memcpy(&value, (const char *)p + (long long)indices[i] * scale,
                       sizeof value);
      result[i] = value;
    }
  }
  return (__m256i)result;
}

static inline __m256i _mm256_i32gather_epi64(const long long *p, __m128i index,
                                             int scale) {
  __v4di result = {0};
  __v4si indices = (__v4si)index;
  for (int i = 0; i < 4; ++i) {
    long long value;
    __builtin_memcpy(&value, (const char *)p + (long long)indices[i] * scale,
                     sizeof value);
    result[i] = value;
  }
  return (__m256i)result;
}

static inline __m256 _mm256_mask_i32gather_ps(__m256 other, const float *p,
                                              __m256i index, __m256 mask,
                                              int scale) {
  __v8sf result = {0}, others = (__v8sf)other;
  __v8si indices = (__v8si)index;
  __v8si used = (__v8si)mask;
  for (int i = 0; i < 8; ++i) {
    result[i] = others[i];
    if (used[i] < 0) {
      float value;
      __builtin_memcpy(&value, (const char *)p + (long long)indices[i] * scale,
                       sizeof value);
      result[i] = value;
    }
  }
  return (__m256)result;
}

static inline __m256 _mm256_i32gather_ps(const float *p, __m256i index,
                                         int scale) {
  __v8sf result = {0};
  __v8si indices = (__v8si)index;
  for (int i = 0; i < 8; ++i) {
    float value;
    __builtin_memcpy(&value, (const char *)p + (long long)indices[i] * scale,
                     sizeof value);
    result[i] = value;
  }
  return (__m256)result;
}

static inline __m256d _mm256_mask_i32gather_pd(__m256d other, const double *p,
                                               __m128i index, __m256d mask,
                                               int scale) {
  __v4df result = {0}, others = (__v4df)other;
  __v4si indices = (__v4si)index;
  __v4di used = (__v4di)mask;
  for (int i = 0; i < 4; ++i) {
    result[i] = others[i];
    if (used[i] < 0) {
      double value;
      __builtin_memcpy(&value, (const char *)p + (long long)indices[i] * scale,
                       sizeof value);
      result[i] = value;
    }
  }
  return (__m256d)result;
}

static inline __m256d _mm256_i32gather_pd(const double *p, __m128i index,
                                          int scale) {
  __v4df result = {0};
  __v4si indices = (__v4si)index;
  for (int i = 0; i < 4; ++i) {
    double value;
    __builtin_memcpy(&value, (const char *)p + (long long)indices[i] * scale,
                     sizeof value);
    result[i] = value;
  }
  return (__m256d)result;
}

static inline __m128i _mm256_mask_i64gather_epi32(__m128i other, const int *p,
                                                  __m256i index, __m128i mask,
                                                  int scale) {
  __v4si result = {0}, others = (__v4si)other;
  __v4di indices = (__v4di)index;
  __v4si used = (__v4si)mask;
  for (int i = 0; i < 4; ++i) {
    result[i] = others[i];
    if (used[i] < 0) {
      int value;
      __builtin_memcpy(&value, (const char *)p + (long long)indices[i] * scale,
                       sizeof value);
      result[i] = value;
    }
  }
  return (__m128i)result;
}

static inline __m128i _mm256_i64gather_epi32(const int *p, __m256i index,
                                             int scale) {
  __v4si result = {0};
  __v4di indices = (__v4di)index;
  for (int i = 0; i < 4; ++i) {
    int value;
    __builtin_memcpy(&value, (const char *)p + (long long)indices[i] * scale,
                     sizeof value);
    result[i] = value;
  }
  return (__m128i)result;
}

static inline __m256i _mm256_mask_i64gather_epi64(__m256i other,
                                                  const long long *p,
                                                  __m256i index, __m256i mask,
                                                  int scale) {
  __v4di result = {0}, others = (__v4di)other;
  __v4di indices = (__v4di)index;
  __v4di used = (__v4di)mask;
  for (int i = 0; i < 4; ++i) {
    result[i] = others[i];
    if (used[i] < 0) {
      long long value;
      __builtin_memcpy(&value, (const char *)p + (long long)indices[i] * scale,
                       sizeof value);
      result[i] = value;
    }
  }
  return (__m256i)result;
}

static inline __m256i _mm256_i64gather_epi64(const long long *p, __m256i index,
                                             int scale) {
  __v4di result = {0};
  __v4di indices = (__v4di)index;
  for (int i = 0; i < 4; ++i) {
    long long value;
    __builtin_memcpy(&value, (const char *)p + (long long)indices[i] * scale,
                     sizeof value);
    result[i] = value;
  }
  return (__m256i)result;
}

static inline __m128 _mm256_mask_i64gather_ps(__m128 other, const float *p,
                                              __m256i index, __m128 mask,
                                              int scale) {
  __v4sf result = {0}, others = (__v4sf)other;
  __v4di indices = (__v4di)index;
  __v4si used = (__v4si)mask;
  for (int i = 0; i < 4; ++i) {
    result[i] = others[i];
    if (used[i] < 0) {
      float value;
      __builtin_memcpy(&value, (const char *)p + (long long)indices[i] * scale,
                       sizeof value);
      result[i] = value;
    }
  }
  return (__m128)result;
}

static inline __m128 _mm256_i64gather_ps(const float *p, __m256i index,
                                         int scale) {
  __v4sf result = {0};
  __v4di indices = (__v4di)index;
  for (int i = 0; i < 4; ++i) {
    float value;
    __builtin_memcpy(&value, (const char *)p + (long long)indices[i] * scale,
                     sizeof value);
    result[i] = value;
  }
  return (__m128)result;
}

static inline __m256d _mm256_mask_i64gather_pd(__m256d other, const double *p,
                                               __m256i index, __m256d mask,
                                               int scale) {
  __v4df result = {0}, others = (__v4df)other;
  __v4di indices = (__v4di)index;
  __v4di used = (__v4di)mask;
  for (int i = 0; i < 4; ++i) {
    result[i] = others[i];
    if (used[i] < 0) {
      double value;
      __builtin_memcpy(&value, (const char *)p + (long long)indices[i] * scale,
                       sizeof value);
      result[i] = value;
    }
  }
  return (__m256d)result;
}

static inline __m256d _mm256_i64gather_pd(const double *p, __m256i index,
                                          int scale) {
  __v4df result = {0};
  __v4di indices = (__v4di)index;
  for (int i = 0; i < 4; ++i) {
    double value;
    __builtin_memcpy(&value, (const char *)p + (long long)indices[i] * scale,
                     sizeof value);
    result[i] = value;
  }
  return (__m256d)result;
}

#endif
