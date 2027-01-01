// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The functions that Rust lacks, or that take pointers, and those that are
// macros, as they take immediate values.
#ifndef CPP2RUST_LIBRARY_AVX512DQINTRIN_H
#define CPP2RUST_LIBRARY_AVX512DQINTRIN_H

#define _kortest_mask8_u8 __clang_kortest_mask8_u8
#define _ktest_mask8_u8 __clang_ktest_mask8_u8
#define _ktest_mask16_u8 __clang_ktest_mask16_u8
#define _load_mask8 __clang_load_mask8
#define _store_mask8 __clang_store_mask8

#include_next <avx512dqintrin.h>

#undef _kortest_mask8_u8
#undef _ktest_mask8_u8
#undef _ktest_mask16_u8
#undef _load_mask8
#undef _store_mask8
#undef _kshiftli_mask8
#undef _kshiftri_mask8
#undef _mm512_cvt_roundpd_epi64
#undef _mm512_mask_cvt_roundpd_epi64
#undef _mm512_maskz_cvt_roundpd_epi64
#undef _mm512_cvt_roundpd_epu64
#undef _mm512_mask_cvt_roundpd_epu64
#undef _mm512_maskz_cvt_roundpd_epu64
#undef _mm512_cvt_roundps_epi64
#undef _mm512_mask_cvt_roundps_epi64
#undef _mm512_maskz_cvt_roundps_epi64
#undef _mm512_cvt_roundps_epu64
#undef _mm512_mask_cvt_roundps_epu64
#undef _mm512_maskz_cvt_roundps_epu64
#undef _mm512_cvt_roundepi64_pd
#undef _mm512_mask_cvt_roundepi64_pd
#undef _mm512_maskz_cvt_roundepi64_pd
#undef _mm512_cvt_roundepi64_ps
#undef _mm512_mask_cvt_roundepi64_ps
#undef _mm512_maskz_cvt_roundepi64_ps
#undef _mm512_cvtt_roundpd_epi64
#undef _mm512_mask_cvtt_roundpd_epi64
#undef _mm512_maskz_cvtt_roundpd_epi64
#undef _mm512_cvtt_roundpd_epu64
#undef _mm512_mask_cvtt_roundpd_epu64
#undef _mm512_maskz_cvtt_roundpd_epu64
#undef _mm512_cvtt_roundps_epi64
#undef _mm512_mask_cvtt_roundps_epi64
#undef _mm512_maskz_cvtt_roundps_epi64
#undef _mm512_cvtt_roundps_epu64
#undef _mm512_mask_cvtt_roundps_epu64
#undef _mm512_maskz_cvtt_roundps_epu64
#undef _mm512_cvt_roundepu64_pd
#undef _mm512_mask_cvt_roundepu64_pd
#undef _mm512_maskz_cvt_roundepu64_pd
#undef _mm512_cvt_roundepu64_ps
#undef _mm512_mask_cvt_roundepu64_ps
#undef _mm512_maskz_cvt_roundepu64_ps
#undef _mm512_range_pd
#undef _mm512_mask_range_pd
#undef _mm512_maskz_range_pd
#undef _mm512_range_round_pd
#undef _mm512_mask_range_round_pd
#undef _mm512_maskz_range_round_pd
#undef _mm512_range_ps
#undef _mm512_mask_range_ps
#undef _mm512_maskz_range_ps
#undef _mm512_range_round_ps
#undef _mm512_mask_range_round_ps
#undef _mm512_maskz_range_round_ps
#undef _mm_range_round_ss
#undef _mm_range_ss
#undef _mm_mask_range_round_ss
#undef _mm_mask_range_ss
#undef _mm_maskz_range_round_ss
#undef _mm_maskz_range_ss
#undef _mm_range_round_sd
#undef _mm_range_sd
#undef _mm_mask_range_round_sd
#undef _mm_mask_range_sd
#undef _mm_maskz_range_round_sd
#undef _mm_maskz_range_sd
#undef _mm512_reduce_pd
#undef _mm512_mask_reduce_pd
#undef _mm512_maskz_reduce_pd
#undef _mm512_reduce_ps
#undef _mm512_mask_reduce_ps
#undef _mm512_maskz_reduce_ps
#undef _mm512_reduce_round_pd
#undef _mm512_mask_reduce_round_pd
#undef _mm512_maskz_reduce_round_pd
#undef _mm512_reduce_round_ps
#undef _mm512_mask_reduce_round_ps
#undef _mm512_maskz_reduce_round_ps
#undef _mm_reduce_ss
#undef _mm_mask_reduce_ss
#undef _mm_maskz_reduce_ss
#undef _mm_reduce_round_ss
#undef _mm_mask_reduce_round_ss
#undef _mm_maskz_reduce_round_ss
#undef _mm_reduce_sd
#undef _mm_mask_reduce_sd
#undef _mm_maskz_reduce_sd
#undef _mm_reduce_round_sd
#undef _mm_mask_reduce_round_sd
#undef _mm_maskz_reduce_round_sd
#undef _mm512_extractf32x8_ps
#undef _mm512_mask_extractf32x8_ps
#undef _mm512_maskz_extractf32x8_ps
#undef _mm512_extractf64x2_pd
#undef _mm512_mask_extractf64x2_pd
#undef _mm512_maskz_extractf64x2_pd
#undef _mm512_extracti32x8_epi32
#undef _mm512_mask_extracti32x8_epi32
#undef _mm512_maskz_extracti32x8_epi32
#undef _mm512_extracti64x2_epi64
#undef _mm512_mask_extracti64x2_epi64
#undef _mm512_maskz_extracti64x2_epi64
#undef _mm512_insertf32x8
#undef _mm512_mask_insertf32x8
#undef _mm512_maskz_insertf32x8
#undef _mm512_insertf64x2
#undef _mm512_mask_insertf64x2
#undef _mm512_maskz_insertf64x2
#undef _mm512_inserti32x8
#undef _mm512_mask_inserti32x8
#undef _mm512_maskz_inserti32x8
#undef _mm512_inserti64x2
#undef _mm512_mask_inserti64x2
#undef _mm512_maskz_inserti64x2
#undef _mm512_mask_fpclass_ps_mask
#undef _mm512_fpclass_ps_mask
#undef _mm512_mask_fpclass_pd_mask
#undef _mm512_fpclass_pd_mask
#undef _mm_fpclass_sd_mask
#undef _mm_mask_fpclass_sd_mask
#undef _mm_fpclass_ss_mask
#undef _mm_mask_fpclass_ss_mask

#pragma GCC system_header

#define _mm_range_ss(a, b, imm)                                                \
  _mm_mask_range_ss(_mm_setzero_ps(), (__mmask8) - 1, a, b, imm)
#define _mm_range_sd(a, b, imm)                                                \
  _mm_mask_range_sd(_mm_setzero_pd(), (__mmask8) - 1, a, b, imm)

__mmask8 _kshiftli_mask8(__mmask8 a, unsigned int b);
__mmask8 _kshiftri_mask8(__mmask8 a, unsigned int b);
__m512i _mm512_cvt_roundpd_epi64(__m512d a, int b);
__m512i _mm512_mask_cvt_roundpd_epi64(__m512i a, __mmask8 b, __m512d c, int d);
__m512i _mm512_maskz_cvt_roundpd_epi64(__mmask8 a, __m512d b, int c);
__m512i _mm512_cvt_roundpd_epu64(__m512d a, int b);
__m512i _mm512_mask_cvt_roundpd_epu64(__m512i a, __mmask8 b, __m512d c, int d);
__m512i _mm512_maskz_cvt_roundpd_epu64(__mmask8 a, __m512d b, int c);
__m512i _mm512_cvt_roundps_epi64(__m256 a, int b);
__m512i _mm512_mask_cvt_roundps_epi64(__m512i a, __mmask8 b, __m256 c, int d);
__m512i _mm512_maskz_cvt_roundps_epi64(__mmask8 a, __m256 b, int c);
__m512i _mm512_cvt_roundps_epu64(__m256 a, int b);
__m512i _mm512_mask_cvt_roundps_epu64(__m512i a, __mmask8 b, __m256 c, int d);
__m512i _mm512_maskz_cvt_roundps_epu64(__mmask8 a, __m256 b, int c);
__m512d _mm512_cvt_roundepi64_pd(__m512i a, int b);
__m512d _mm512_mask_cvt_roundepi64_pd(__m512d a, __mmask8 b, __m512i c, int d);
__m512d _mm512_maskz_cvt_roundepi64_pd(__mmask8 a, __m512i b, int c);
__m256 _mm512_cvt_roundepi64_ps(__m512i a, int b);
__m256 _mm512_mask_cvt_roundepi64_ps(__m256 a, __mmask8 b, __m512i c, int d);
__m256 _mm512_maskz_cvt_roundepi64_ps(__mmask8 a, __m512i b, int c);
__m512i _mm512_cvtt_roundpd_epi64(__m512d a, int b);
__m512i _mm512_mask_cvtt_roundpd_epi64(__m512i a, __mmask8 b, __m512d c, int d);
__m512i _mm512_maskz_cvtt_roundpd_epi64(__mmask8 a, __m512d b, int c);
__m512i _mm512_cvtt_roundpd_epu64(__m512d a, int b);
__m512i _mm512_mask_cvtt_roundpd_epu64(__m512i a, __mmask8 b, __m512d c, int d);
__m512i _mm512_maskz_cvtt_roundpd_epu64(__mmask8 a, __m512d b, int c);
__m512i _mm512_cvtt_roundps_epi64(__m256 a, int b);
__m512i _mm512_mask_cvtt_roundps_epi64(__m512i a, __mmask8 b, __m256 c, int d);
__m512i _mm512_maskz_cvtt_roundps_epi64(__mmask8 a, __m256 b, int c);
__m512i _mm512_cvtt_roundps_epu64(__m256 a, int b);
__m512i _mm512_mask_cvtt_roundps_epu64(__m512i a, __mmask8 b, __m256 c, int d);
__m512i _mm512_maskz_cvtt_roundps_epu64(__mmask8 a, __m256 b, int c);
__m512d _mm512_cvt_roundepu64_pd(__m512i a, int b);
__m512d _mm512_mask_cvt_roundepu64_pd(__m512d a, __mmask8 b, __m512i c, int d);
__m512d _mm512_maskz_cvt_roundepu64_pd(__mmask8 a, __m512i b, int c);
__m256 _mm512_cvt_roundepu64_ps(__m512i a, int b);
__m256 _mm512_mask_cvt_roundepu64_ps(__m256 a, __mmask8 b, __m512i c, int d);
__m256 _mm512_maskz_cvt_roundepu64_ps(__mmask8 a, __m512i b, int c);
__m512d _mm512_range_pd(__m512d a, __m512d b, int c);
__m512d _mm512_mask_range_pd(__m512d a, __mmask8 b, __m512d c, __m512d d,
                             int e);
__m512d _mm512_maskz_range_pd(__mmask8 a, __m512d b, __m512d c, int d);
__m512d _mm512_range_round_pd(__m512d a, __m512d b, int c, int d);
__m512d _mm512_mask_range_round_pd(__m512d a, __mmask8 b, __m512d c, __m512d d,
                                   int e, int f);
__m512d _mm512_maskz_range_round_pd(__mmask8 a, __m512d b, __m512d c, int d,
                                    int e);
__m512 _mm512_range_ps(__m512 a, __m512 b, int c);
__m512 _mm512_mask_range_ps(__m512 a, __mmask16 b, __m512 c, __m512 d, int e);
__m512 _mm512_maskz_range_ps(__mmask16 a, __m512 b, __m512 c, int d);
__m512 _mm512_range_round_ps(__m512 a, __m512 b, int c, int d);
__m512 _mm512_mask_range_round_ps(__m512 a, __mmask16 b, __m512 c, __m512 d,
                                  int e, int f);
__m512 _mm512_maskz_range_round_ps(__mmask16 a, __m512 b, __m512 c, int d,
                                   int e);
__m128 _mm_range_round_ss(__m128 a, __m128 b, int c, int d);
__m128 _mm_mask_range_round_ss(__m128 a, __mmask8 b, __m128 c, __m128 d, int e,
                               int f);
__m128 _mm_mask_range_ss(__m128 a, __mmask8 b, __m128 c, __m128 d, int e);
__m128 _mm_maskz_range_round_ss(__mmask8 a, __m128 b, __m128 c, int d, int e);
__m128 _mm_maskz_range_ss(__mmask8 a, __m128 b, __m128 c, int d);
__m128d _mm_range_round_sd(__m128d a, __m128d b, int c, int d);
__m128d _mm_mask_range_round_sd(__m128d a, __mmask8 b, __m128d c, __m128d d,
                                int e, int f);
__m128d _mm_mask_range_sd(__m128d a, __mmask8 b, __m128d c, __m128d d, int e);
__m128d _mm_maskz_range_round_sd(__mmask8 a, __m128d b, __m128d c, int d,
                                 int e);
__m128d _mm_maskz_range_sd(__mmask8 a, __m128d b, __m128d c, int d);
__m512d _mm512_reduce_pd(__m512d a, int b);
__m512d _mm512_mask_reduce_pd(__m512d a, __mmask8 b, __m512d c, int d);
__m512d _mm512_maskz_reduce_pd(__mmask8 a, __m512d b, int c);
__m512 _mm512_reduce_ps(__m512 a, int b);
__m512 _mm512_mask_reduce_ps(__m512 a, __mmask16 b, __m512 c, int d);
__m512 _mm512_maskz_reduce_ps(__mmask16 a, __m512 b, int c);
__m512d _mm512_reduce_round_pd(__m512d a, int b, int c);
__m512d _mm512_mask_reduce_round_pd(__m512d a, __mmask8 b, __m512d c, int d,
                                    int e);
__m512d _mm512_maskz_reduce_round_pd(__mmask8 a, __m512d b, int c, int d);
__m512 _mm512_reduce_round_ps(__m512 a, int b, int c);
__m512 _mm512_mask_reduce_round_ps(__m512 a, __mmask16 b, __m512 c, int d,
                                   int e);
__m512 _mm512_maskz_reduce_round_ps(__mmask16 a, __m512 b, int c, int d);
__m128 _mm_reduce_ss(__m128 a, __m128 b, int c);
__m128 _mm_mask_reduce_ss(__m128 a, __mmask8 b, __m128 c, __m128 d, int e);
__m128 _mm_maskz_reduce_ss(__mmask8 a, __m128 b, __m128 c, int d);
__m128 _mm_reduce_round_ss(__m128 a, __m128 b, int c, int d);
__m128 _mm_mask_reduce_round_ss(__m128 a, __mmask8 b, __m128 c, __m128 d, int e,
                                int f);
__m128 _mm_maskz_reduce_round_ss(__mmask8 a, __m128 b, __m128 c, int d, int e);
__m128d _mm_reduce_sd(__m128d a, __m128d b, int c);
__m128d _mm_mask_reduce_sd(__m128d a, __mmask8 b, __m128d c, __m128d d, int e);
__m128d _mm_maskz_reduce_sd(__mmask8 a, __m128d b, __m128d c, int d);
__m128d _mm_reduce_round_sd(__m128d a, __m128d b, int c, int d);
__m128d _mm_mask_reduce_round_sd(__m128d a, __mmask8 b, __m128d c, __m128d d,
                                 int e, int f);
__m128d _mm_maskz_reduce_round_sd(__mmask8 a, __m128d b, __m128d c, int d,
                                  int e);
__m256 _mm512_extractf32x8_ps(__m512 a, int b);
__m256 _mm512_mask_extractf32x8_ps(__m256 a, __mmask8 b, __m512 c, int d);
__m256 _mm512_maskz_extractf32x8_ps(__mmask8 a, __m512 b, int c);
__m128d _mm512_extractf64x2_pd(__m512d a, int b);
__m128d _mm512_mask_extractf64x2_pd(__m128d a, __mmask8 b, __m512d c, int d);
__m128d _mm512_maskz_extractf64x2_pd(__mmask8 a, __m512d b, int c);
__m256i _mm512_extracti32x8_epi32(__m512i a, int b);
__m256i _mm512_mask_extracti32x8_epi32(__m256i a, __mmask8 b, __m512i c, int d);
__m256i _mm512_maskz_extracti32x8_epi32(__mmask8 a, __m512i b, int c);
__m128i _mm512_extracti64x2_epi64(__m512i a, int b);
__m128i _mm512_mask_extracti64x2_epi64(__m128i a, __mmask8 b, __m512i c, int d);
__m128i _mm512_maskz_extracti64x2_epi64(__mmask8 a, __m512i b, int c);
__m512 _mm512_insertf32x8(__m512 a, __m256 b, int c);
__m512 _mm512_mask_insertf32x8(__m512 a, __mmask16 b, __m512 c, __m256 d,
                               int e);
__m512 _mm512_maskz_insertf32x8(__mmask16 a, __m512 b, __m256 c, int d);
__m512d _mm512_insertf64x2(__m512d a, __m128d b, int c);
__m512d _mm512_mask_insertf64x2(__m512d a, __mmask8 b, __m512d c, __m128d d,
                                int e);
__m512d _mm512_maskz_insertf64x2(__mmask8 a, __m512d b, __m128d c, int d);
__m512i _mm512_inserti32x8(__m512i a, __m256i b, int c);
__m512i _mm512_mask_inserti32x8(__m512i a, __mmask16 b, __m512i c, __m256i d,
                                int e);
__m512i _mm512_maskz_inserti32x8(__mmask16 a, __m512i b, __m256i c, int d);
__m512i _mm512_inserti64x2(__m512i a, __m128i b, int c);
__m512i _mm512_mask_inserti64x2(__m512i a, __mmask8 b, __m512i c, __m128i d,
                                int e);
__m512i _mm512_maskz_inserti64x2(__mmask8 a, __m512i b, __m128i c, int d);
__mmask16 _mm512_mask_fpclass_ps_mask(__mmask16 a, __m512 b, int c);
__mmask16 _mm512_fpclass_ps_mask(__m512 a, int b);
__mmask8 _mm512_mask_fpclass_pd_mask(__mmask8 a, __m512d b, int c);
__mmask8 _mm512_fpclass_pd_mask(__m512d a, int b);
__mmask8 _mm_fpclass_sd_mask(__m128d a, int b);
__mmask8 _mm_mask_fpclass_sd_mask(__mmask8 a, __m128d b, int c);
__mmask8 _mm_fpclass_ss_mask(__m128 a, int b);
__mmask8 _mm_mask_fpclass_ss_mask(__mmask8 a, __m128 b, int c);

# 283 "avx512dqintrin.h"
static inline unsigned char _kortest_mask8_u8(__mmask8 a, __mmask8 b,
                                              unsigned char *ones) {
  __mmask8 any = a | b;
  *ones = any == (__mmask8)-1;
  return any == 0;
}

static inline unsigned char _ktest_mask8_u8(__mmask8 a, __mmask8 b,
                                            unsigned char *and_not) {
  *and_not = (__mmask8)(~a & b) == 0;
  return (__mmask8)(a & b) == 0;
}

static inline unsigned char _ktest_mask16_u8(__mmask16 a, __mmask16 b,
                                             unsigned char *and_not) {
  *and_not = (__mmask16)(~a & b) == 0;
  return (__mmask16)(a & b) == 0;
}

static inline __mmask8 _load_mask8(__mmask8 *p) { return *p; }

static inline void _store_mask8(__mmask8 *p, __mmask8 mask) { *p = mask; }

#endif
