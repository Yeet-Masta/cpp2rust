// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The functions that Rust lacks, or that take pointers, and those that are
// macros, as they take immediate values.
#ifndef CPP2RUST_LIBRARY_AVX512FINTRIN_H
#define CPP2RUST_LIBRARY_AVX512FINTRIN_H

#define _mm512_floor_ps __clang_mm512_floor_ps
#define _mm512_mask_floor_ps __clang_mm512_mask_floor_ps
#define _mm512_floor_pd __clang_mm512_floor_pd
#define _mm512_mask_floor_pd __clang_mm512_mask_floor_pd
#define _mm512_mask_ceil_ps __clang_mm512_mask_ceil_ps
#define _mm512_ceil_ps __clang_mm512_ceil_ps
#define _mm512_ceil_pd __clang_mm512_ceil_pd
#define _mm512_mask_ceil_pd __clang_mm512_mask_ceil_pd
#define _mm512_loadu_si512 __clang_mm512_loadu_si512
#define _mm512_loadu_epi32 __clang_mm512_loadu_epi32
#define _mm512_mask_loadu_epi32 __clang_mm512_mask_loadu_epi32
#define _mm512_maskz_loadu_epi32 __clang_mm512_maskz_loadu_epi32
#define _mm512_loadu_epi64 __clang_mm512_loadu_epi64
#define _mm512_mask_loadu_epi64 __clang_mm512_mask_loadu_epi64
#define _mm512_maskz_loadu_epi64 __clang_mm512_maskz_loadu_epi64
#define _mm512_mask_loadu_ps __clang_mm512_mask_loadu_ps
#define _mm512_maskz_loadu_ps __clang_mm512_maskz_loadu_ps
#define _mm512_mask_loadu_pd __clang_mm512_mask_loadu_pd
#define _mm512_maskz_loadu_pd __clang_mm512_maskz_loadu_pd
#define _mm512_loadu_pd __clang_mm512_loadu_pd
#define _mm512_loadu_ps __clang_mm512_loadu_ps
#define _mm512_load_ps __clang_mm512_load_ps
#define _mm512_mask_load_ps __clang_mm512_mask_load_ps
#define _mm512_maskz_load_ps __clang_mm512_maskz_load_ps
#define _mm512_load_pd __clang_mm512_load_pd
#define _mm512_mask_load_pd __clang_mm512_mask_load_pd
#define _mm512_maskz_load_pd __clang_mm512_maskz_load_pd
#define _mm512_load_si512 __clang_mm512_load_si512
#define _mm512_load_epi32 __clang_mm512_load_epi32
#define _mm512_load_epi64 __clang_mm512_load_epi64
#define _mm512_storeu_epi64 __clang_mm512_storeu_epi64
#define _mm512_mask_storeu_epi64 __clang_mm512_mask_storeu_epi64
#define _mm512_storeu_si512 __clang_mm512_storeu_si512
#define _mm512_storeu_epi32 __clang_mm512_storeu_epi32
#define _mm512_mask_storeu_epi32 __clang_mm512_mask_storeu_epi32
#define _mm512_mask_storeu_pd __clang_mm512_mask_storeu_pd
#define _mm512_storeu_pd __clang_mm512_storeu_pd
#define _mm512_mask_storeu_ps __clang_mm512_mask_storeu_ps
#define _mm512_storeu_ps __clang_mm512_storeu_ps
#define _mm512_mask_store_pd __clang_mm512_mask_store_pd
#define _mm512_store_pd __clang_mm512_store_pd
#define _mm512_mask_store_ps __clang_mm512_mask_store_ps
#define _mm512_store_ps __clang_mm512_store_ps
#define _mm512_store_si512 __clang_mm512_store_si512
#define _mm512_store_epi32 __clang_mm512_store_epi32
#define _mm512_store_epi64 __clang_mm512_store_epi64
#define _mm512_mask_load_epi32 __clang_mm512_mask_load_epi32
#define _mm512_maskz_load_epi32 __clang_mm512_maskz_load_epi32
#define _mm512_mask_store_epi32 __clang_mm512_mask_store_epi32
#define _mm512_mask_load_epi64 __clang_mm512_mask_load_epi64
#define _mm512_maskz_load_epi64 __clang_mm512_maskz_load_epi64
#define _mm512_mask_store_epi64 __clang_mm512_mask_store_epi64
#define _mm512_mask_cvtsepi32_storeu_epi8                                      \
  __clang_mm512_mask_cvtsepi32_storeu_epi8
#define _mm512_mask_cvtsepi32_storeu_epi16                                     \
  __clang_mm512_mask_cvtsepi32_storeu_epi16
#define _mm512_mask_cvtsepi64_storeu_epi8                                      \
  __clang_mm512_mask_cvtsepi64_storeu_epi8
#define _mm512_mask_cvtsepi64_storeu_epi32                                     \
  __clang_mm512_mask_cvtsepi64_storeu_epi32
#define _mm512_mask_cvtsepi64_storeu_epi16                                     \
  __clang_mm512_mask_cvtsepi64_storeu_epi16
#define _mm512_mask_cvtusepi32_storeu_epi8                                     \
  __clang_mm512_mask_cvtusepi32_storeu_epi8
#define _mm512_mask_cvtusepi32_storeu_epi16                                    \
  __clang_mm512_mask_cvtusepi32_storeu_epi16
#define _mm512_mask_cvtusepi64_storeu_epi8                                     \
  __clang_mm512_mask_cvtusepi64_storeu_epi8
#define _mm512_mask_cvtusepi64_storeu_epi32                                    \
  __clang_mm512_mask_cvtusepi64_storeu_epi32
#define _mm512_mask_cvtusepi64_storeu_epi16                                    \
  __clang_mm512_mask_cvtusepi64_storeu_epi16
#define _mm512_mask_cvtepi32_storeu_epi8 __clang_mm512_mask_cvtepi32_storeu_epi8
#define _mm512_mask_cvtepi32_storeu_epi16                                      \
  __clang_mm512_mask_cvtepi32_storeu_epi16
#define _mm512_mask_cvtepi64_storeu_epi8 __clang_mm512_mask_cvtepi64_storeu_epi8
#define _mm512_mask_cvtepi64_storeu_epi32                                      \
  __clang_mm512_mask_cvtepi64_storeu_epi32
#define _mm512_mask_cvtepi64_storeu_epi16                                      \
  __clang_mm512_mask_cvtepi64_storeu_epi16
#define _kortest_mask16_u8 __clang_kortest_mask16_u8
#define _load_mask16 __clang_load_mask16
#define _store_mask16 __clang_store_mask16
#define _mm512_stream_si512 __clang_mm512_stream_si512
#define _mm512_stream_load_si512 __clang_mm512_stream_load_si512
#define _mm512_stream_pd __clang_mm512_stream_pd
#define _mm512_stream_ps __clang_mm512_stream_ps
#define _mm_mask_store_ss __clang_mm_mask_store_ss
#define _mm_mask_store_sd __clang_mm_mask_store_sd
#define _mm_mask_load_ss __clang_mm_mask_load_ss
#define _mm_maskz_load_ss __clang_mm_maskz_load_ss
#define _mm_mask_load_sd __clang_mm_mask_load_sd
#define _mm_maskz_load_sd __clang_mm_maskz_load_sd
#define _mm512_mask_expandloadu_pd __clang_mm512_mask_expandloadu_pd
#define _mm512_maskz_expandloadu_pd __clang_mm512_maskz_expandloadu_pd
#define _mm512_mask_expandloadu_epi64 __clang_mm512_mask_expandloadu_epi64
#define _mm512_maskz_expandloadu_epi64 __clang_mm512_maskz_expandloadu_epi64
#define _mm512_mask_expandloadu_ps __clang_mm512_mask_expandloadu_ps
#define _mm512_maskz_expandloadu_ps __clang_mm512_maskz_expandloadu_ps
#define _mm512_mask_expandloadu_epi32 __clang_mm512_mask_expandloadu_epi32
#define _mm512_maskz_expandloadu_epi32 __clang_mm512_maskz_expandloadu_epi32
#define _mm512_mask_compressstoreu_pd __clang_mm512_mask_compressstoreu_pd
#define _mm512_mask_compressstoreu_epi64 __clang_mm512_mask_compressstoreu_epi64
#define _mm512_mask_compressstoreu_ps __clang_mm512_mask_compressstoreu_ps
#define _mm512_mask_compressstoreu_epi32 __clang_mm512_mask_compressstoreu_epi32

#include_next <avx512fintrin.h>

#undef _mm512_floor_ps
#undef _mm512_mask_floor_ps
#undef _mm512_floor_pd
#undef _mm512_mask_floor_pd
#undef _mm512_mask_ceil_ps
#undef _mm512_ceil_ps
#undef _mm512_ceil_pd
#undef _mm512_mask_ceil_pd
#undef _mm512_loadu_si512
#undef _mm512_loadu_epi32
#undef _mm512_mask_loadu_epi32
#undef _mm512_maskz_loadu_epi32
#undef _mm512_loadu_epi64
#undef _mm512_mask_loadu_epi64
#undef _mm512_maskz_loadu_epi64
#undef _mm512_mask_loadu_ps
#undef _mm512_maskz_loadu_ps
#undef _mm512_mask_loadu_pd
#undef _mm512_maskz_loadu_pd
#undef _mm512_loadu_pd
#undef _mm512_loadu_ps
#undef _mm512_load_ps
#undef _mm512_mask_load_ps
#undef _mm512_maskz_load_ps
#undef _mm512_load_pd
#undef _mm512_mask_load_pd
#undef _mm512_maskz_load_pd
#undef _mm512_load_si512
#undef _mm512_load_epi32
#undef _mm512_load_epi64
#undef _mm512_storeu_epi64
#undef _mm512_mask_storeu_epi64
#undef _mm512_storeu_si512
#undef _mm512_storeu_epi32
#undef _mm512_mask_storeu_epi32
#undef _mm512_mask_storeu_pd
#undef _mm512_storeu_pd
#undef _mm512_mask_storeu_ps
#undef _mm512_storeu_ps
#undef _mm512_mask_store_pd
#undef _mm512_store_pd
#undef _mm512_mask_store_ps
#undef _mm512_store_ps
#undef _mm512_store_si512
#undef _mm512_store_epi32
#undef _mm512_store_epi64
#undef _mm512_mask_load_epi32
#undef _mm512_maskz_load_epi32
#undef _mm512_mask_store_epi32
#undef _mm512_mask_load_epi64
#undef _mm512_maskz_load_epi64
#undef _mm512_mask_store_epi64
#undef _mm512_mask_cvtsepi32_storeu_epi8
#undef _mm512_mask_cvtsepi32_storeu_epi16
#undef _mm512_mask_cvtsepi64_storeu_epi8
#undef _mm512_mask_cvtsepi64_storeu_epi32
#undef _mm512_mask_cvtsepi64_storeu_epi16
#undef _mm512_mask_cvtusepi32_storeu_epi8
#undef _mm512_mask_cvtusepi32_storeu_epi16
#undef _mm512_mask_cvtusepi64_storeu_epi8
#undef _mm512_mask_cvtusepi64_storeu_epi32
#undef _mm512_mask_cvtusepi64_storeu_epi16
#undef _mm512_mask_cvtepi32_storeu_epi8
#undef _mm512_mask_cvtepi32_storeu_epi16
#undef _mm512_mask_cvtepi64_storeu_epi8
#undef _mm512_mask_cvtepi64_storeu_epi32
#undef _mm512_mask_cvtepi64_storeu_epi16
#undef _kortest_mask16_u8
#undef _load_mask16
#undef _store_mask16
#undef _mm512_stream_si512
#undef _mm512_stream_load_si512
#undef _mm512_stream_pd
#undef _mm512_stream_ps
#undef _mm_mask_store_ss
#undef _mm_mask_store_sd
#undef _mm_mask_load_ss
#undef _mm_maskz_load_ss
#undef _mm_mask_load_sd
#undef _mm_maskz_load_sd
#undef _mm512_mask_expandloadu_pd
#undef _mm512_maskz_expandloadu_pd
#undef _mm512_mask_expandloadu_epi64
#undef _mm512_maskz_expandloadu_epi64
#undef _mm512_mask_expandloadu_ps
#undef _mm512_maskz_expandloadu_ps
#undef _mm512_mask_expandloadu_epi32
#undef _mm512_maskz_expandloadu_epi32
#undef _mm512_mask_compressstoreu_pd
#undef _mm512_mask_compressstoreu_epi64
#undef _mm512_mask_compressstoreu_ps
#undef _mm512_mask_compressstoreu_epi32
#undef _mm512_max_round_pd
#undef _mm512_mask_max_round_pd
#undef _mm512_maskz_max_round_pd
#undef _mm512_max_round_ps
#undef _mm512_mask_max_round_ps
#undef _mm512_maskz_max_round_ps
#undef _mm_max_round_ss
#undef _mm_mask_max_round_ss
#undef _mm_maskz_max_round_ss
#undef _mm_max_round_sd
#undef _mm_mask_max_round_sd
#undef _mm_maskz_max_round_sd
#undef _mm512_min_round_pd
#undef _mm512_mask_min_round_pd
#undef _mm512_maskz_min_round_pd
#undef _mm512_min_round_ps
#undef _mm512_mask_min_round_ps
#undef _mm512_maskz_min_round_ps
#undef _mm_min_round_ss
#undef _mm_mask_min_round_ss
#undef _mm_maskz_min_round_ss
#undef _mm_min_round_sd
#undef _mm_mask_min_round_sd
#undef _mm_maskz_min_round_sd
#undef _mm512_sqrt_round_pd
#undef _mm512_mask_sqrt_round_pd
#undef _mm512_maskz_sqrt_round_pd
#undef _mm512_sqrt_round_ps
#undef _mm512_mask_sqrt_round_ps
#undef _mm512_maskz_sqrt_round_ps
#undef _mm_add_round_ss
#undef _mm_mask_add_round_ss
#undef _mm_maskz_add_round_ss
#undef _mm_add_round_sd
#undef _mm_mask_add_round_sd
#undef _mm_maskz_add_round_sd
#undef _mm512_add_round_pd
#undef _mm512_mask_add_round_pd
#undef _mm512_maskz_add_round_pd
#undef _mm512_add_round_ps
#undef _mm512_mask_add_round_ps
#undef _mm512_maskz_add_round_ps
#undef _mm_sub_round_ss
#undef _mm_mask_sub_round_ss
#undef _mm_maskz_sub_round_ss
#undef _mm_sub_round_sd
#undef _mm_mask_sub_round_sd
#undef _mm_maskz_sub_round_sd
#undef _mm512_sub_round_pd
#undef _mm512_mask_sub_round_pd
#undef _mm512_maskz_sub_round_pd
#undef _mm512_sub_round_ps
#undef _mm512_mask_sub_round_ps
#undef _mm512_maskz_sub_round_ps
#undef _mm_mul_round_ss
#undef _mm_mask_mul_round_ss
#undef _mm_maskz_mul_round_ss
#undef _mm_mul_round_sd
#undef _mm_mask_mul_round_sd
#undef _mm_maskz_mul_round_sd
#undef _mm512_mul_round_pd
#undef _mm512_mask_mul_round_pd
#undef _mm512_maskz_mul_round_pd
#undef _mm512_mul_round_ps
#undef _mm512_mask_mul_round_ps
#undef _mm512_maskz_mul_round_ps
#undef _mm_div_round_ss
#undef _mm_mask_div_round_ss
#undef _mm_maskz_div_round_ss
#undef _mm_div_round_sd
#undef _mm_mask_div_round_sd
#undef _mm_maskz_div_round_sd
#undef _mm512_div_round_pd
#undef _mm512_mask_div_round_pd
#undef _mm512_maskz_div_round_pd
#undef _mm512_div_round_ps
#undef _mm512_mask_div_round_ps
#undef _mm512_maskz_div_round_ps
#undef _mm512_roundscale_ps
#undef _mm512_mask_roundscale_ps
#undef _mm512_maskz_roundscale_ps
#undef _mm512_mask_roundscale_round_ps
#undef _mm512_maskz_roundscale_round_ps
#undef _mm512_roundscale_round_ps
#undef _mm512_roundscale_pd
#undef _mm512_mask_roundscale_pd
#undef _mm512_maskz_roundscale_pd
#undef _mm512_mask_roundscale_round_pd
#undef _mm512_maskz_roundscale_round_pd
#undef _mm512_roundscale_round_pd
#undef _mm512_fmadd_round_pd
#undef _mm512_mask_fmadd_round_pd
#undef _mm512_mask3_fmadd_round_pd
#undef _mm512_maskz_fmadd_round_pd
#undef _mm512_fmsub_round_pd
#undef _mm512_mask_fmsub_round_pd
#undef _mm512_maskz_fmsub_round_pd
#undef _mm512_fnmadd_round_pd
#undef _mm512_mask3_fnmadd_round_pd
#undef _mm512_maskz_fnmadd_round_pd
#undef _mm512_fnmsub_round_pd
#undef _mm512_maskz_fnmsub_round_pd
#undef _mm512_fmadd_round_ps
#undef _mm512_mask_fmadd_round_ps
#undef _mm512_mask3_fmadd_round_ps
#undef _mm512_maskz_fmadd_round_ps
#undef _mm512_fmsub_round_ps
#undef _mm512_mask_fmsub_round_ps
#undef _mm512_maskz_fmsub_round_ps
#undef _mm512_fnmadd_round_ps
#undef _mm512_mask3_fnmadd_round_ps
#undef _mm512_maskz_fnmadd_round_ps
#undef _mm512_fnmsub_round_ps
#undef _mm512_maskz_fnmsub_round_ps
#undef _mm512_fmaddsub_round_pd
#undef _mm512_mask_fmaddsub_round_pd
#undef _mm512_mask3_fmaddsub_round_pd
#undef _mm512_maskz_fmaddsub_round_pd
#undef _mm512_fmsubadd_round_pd
#undef _mm512_mask_fmsubadd_round_pd
#undef _mm512_maskz_fmsubadd_round_pd
#undef _mm512_fmaddsub_round_ps
#undef _mm512_mask_fmaddsub_round_ps
#undef _mm512_mask3_fmaddsub_round_ps
#undef _mm512_maskz_fmaddsub_round_ps
#undef _mm512_fmsubadd_round_ps
#undef _mm512_mask_fmsubadd_round_ps
#undef _mm512_maskz_fmsubadd_round_ps
#undef _mm512_mask3_fmsub_round_pd
#undef _mm512_mask3_fmsub_round_ps
#undef _mm512_mask3_fmsubadd_round_pd
#undef _mm512_mask3_fmsubadd_round_ps
#undef _mm512_mask_fnmadd_round_pd
#undef _mm512_mask_fnmadd_round_ps
#undef _mm512_mask_fnmsub_round_pd
#undef _mm512_mask3_fnmsub_round_pd
#undef _mm512_mask_fnmsub_round_ps
#undef _mm512_mask3_fnmsub_round_ps
#undef _mm512_alignr_epi64
#undef _mm512_mask_alignr_epi64
#undef _mm512_maskz_alignr_epi64
#undef _mm512_alignr_epi32
#undef _mm512_mask_alignr_epi32
#undef _mm512_maskz_alignr_epi32
#undef _mm512_extractf64x4_pd
#undef _mm512_mask_extractf64x4_pd
#undef _mm512_maskz_extractf64x4_pd
#undef _mm512_extractf32x4_ps
#undef _mm512_mask_extractf32x4_ps
#undef _mm512_maskz_extractf32x4_ps
#undef _mm512_cmp_round_ps_mask
#undef _mm512_mask_cmp_round_ps_mask
#undef _mm512_cmp_ps_mask
#undef _mm512_mask_cmp_ps_mask
#undef _mm512_cmpeq_ps_mask
#undef _mm512_mask_cmpeq_ps_mask
#undef _mm512_cmplt_ps_mask
#undef _mm512_mask_cmplt_ps_mask
#undef _mm512_cmple_ps_mask
#undef _mm512_mask_cmple_ps_mask
#undef _mm512_cmpunord_ps_mask
#undef _mm512_mask_cmpunord_ps_mask
#undef _mm512_cmpneq_ps_mask
#undef _mm512_mask_cmpneq_ps_mask
#undef _mm512_cmpnlt_ps_mask
#undef _mm512_mask_cmpnlt_ps_mask
#undef _mm512_cmpnle_ps_mask
#undef _mm512_mask_cmpnle_ps_mask
#undef _mm512_cmpord_ps_mask
#undef _mm512_mask_cmpord_ps_mask
#undef _mm512_cmp_round_pd_mask
#undef _mm512_mask_cmp_round_pd_mask
#undef _mm512_cmp_pd_mask
#undef _mm512_mask_cmp_pd_mask
#undef _mm512_cmpeq_pd_mask
#undef _mm512_mask_cmpeq_pd_mask
#undef _mm512_cmplt_pd_mask
#undef _mm512_mask_cmplt_pd_mask
#undef _mm512_cmple_pd_mask
#undef _mm512_mask_cmple_pd_mask
#undef _mm512_cmpunord_pd_mask
#undef _mm512_mask_cmpunord_pd_mask
#undef _mm512_cmpneq_pd_mask
#undef _mm512_mask_cmpneq_pd_mask
#undef _mm512_cmpnlt_pd_mask
#undef _mm512_mask_cmpnlt_pd_mask
#undef _mm512_cmpnle_pd_mask
#undef _mm512_mask_cmpnle_pd_mask
#undef _mm512_cmpord_pd_mask
#undef _mm512_mask_cmpord_pd_mask
#undef _mm512_cvtt_roundps_epu32
#undef _mm512_mask_cvtt_roundps_epu32
#undef _mm512_maskz_cvtt_roundps_epu32
#undef _mm512_cvt_roundepi32_ps
#undef _mm512_mask_cvt_roundepi32_ps
#undef _mm512_maskz_cvt_roundepi32_ps
#undef _mm512_cvt_roundepu32_ps
#undef _mm512_mask_cvt_roundepu32_ps
#undef _mm512_maskz_cvt_roundepu32_ps
#undef _mm512_cvt_roundpd_ps
#undef _mm512_mask_cvt_roundpd_ps
#undef _mm512_maskz_cvt_roundpd_ps
#undef _mm512_cvt_roundps_ph
#undef _mm512_mask_cvt_roundps_ph
#undef _mm512_maskz_cvt_roundps_ph
#undef _mm512_cvt_roundph_ps
#undef _mm512_mask_cvt_roundph_ps
#undef _mm512_maskz_cvt_roundph_ps
#undef _mm512_cvtt_roundpd_epi32
#undef _mm512_mask_cvtt_roundpd_epi32
#undef _mm512_maskz_cvtt_roundpd_epi32
#undef _mm512_cvtt_roundps_epi32
#undef _mm512_mask_cvtt_roundps_epi32
#undef _mm512_maskz_cvtt_roundps_epi32
#undef _mm512_cvt_roundps_epi32
#undef _mm512_mask_cvt_roundps_epi32
#undef _mm512_maskz_cvt_roundps_epi32
#undef _mm512_cvt_roundpd_epi32
#undef _mm512_mask_cvt_roundpd_epi32
#undef _mm512_maskz_cvt_roundpd_epi32
#undef _mm512_cvt_roundps_epu32
#undef _mm512_mask_cvt_roundps_epu32
#undef _mm512_maskz_cvt_roundps_epu32
#undef _mm512_cvt_roundpd_epu32
#undef _mm512_mask_cvt_roundpd_epu32
#undef _mm512_maskz_cvt_roundpd_epu32
#undef _mm512_cmpeq_epi32_mask
#undef _mm512_mask_cmpeq_epi32_mask
#undef _mm512_cmpge_epi32_mask
#undef _mm512_mask_cmpge_epi32_mask
#undef _mm512_cmpgt_epi32_mask
#undef _mm512_mask_cmpgt_epi32_mask
#undef _mm512_cmple_epi32_mask
#undef _mm512_mask_cmple_epi32_mask
#undef _mm512_cmplt_epi32_mask
#undef _mm512_mask_cmplt_epi32_mask
#undef _mm512_cmpneq_epi32_mask
#undef _mm512_mask_cmpneq_epi32_mask
#undef _mm512_cmpeq_epu32_mask
#undef _mm512_mask_cmpeq_epu32_mask
#undef _mm512_cmpge_epu32_mask
#undef _mm512_mask_cmpge_epu32_mask
#undef _mm512_cmpgt_epu32_mask
#undef _mm512_mask_cmpgt_epu32_mask
#undef _mm512_cmple_epu32_mask
#undef _mm512_mask_cmple_epu32_mask
#undef _mm512_cmplt_epu32_mask
#undef _mm512_mask_cmplt_epu32_mask
#undef _mm512_cmpneq_epu32_mask
#undef _mm512_mask_cmpneq_epu32_mask
#undef _mm512_cmpeq_epi64_mask
#undef _mm512_mask_cmpeq_epi64_mask
#undef _mm512_cmpge_epi64_mask
#undef _mm512_mask_cmpge_epi64_mask
#undef _mm512_cmpgt_epi64_mask
#undef _mm512_mask_cmpgt_epi64_mask
#undef _mm512_cmple_epi64_mask
#undef _mm512_mask_cmple_epi64_mask
#undef _mm512_cmplt_epi64_mask
#undef _mm512_mask_cmplt_epi64_mask
#undef _mm512_cmpneq_epi64_mask
#undef _mm512_mask_cmpneq_epi64_mask
#undef _mm512_cmpeq_epu64_mask
#undef _mm512_mask_cmpeq_epu64_mask
#undef _mm512_cmpge_epu64_mask
#undef _mm512_mask_cmpge_epu64_mask
#undef _mm512_cmpgt_epu64_mask
#undef _mm512_mask_cmpgt_epu64_mask
#undef _mm512_cmple_epu64_mask
#undef _mm512_mask_cmple_epu64_mask
#undef _mm512_cmplt_epu64_mask
#undef _mm512_mask_cmplt_epu64_mask
#undef _mm512_cmpneq_epu64_mask
#undef _mm512_mask_cmpneq_epu64_mask
#undef _mm512_cmp_epi32_mask
#undef _mm512_cmp_epu32_mask
#undef _mm512_cmp_epi64_mask
#undef _mm512_cmp_epu64_mask
#undef _mm512_mask_cmp_epi32_mask
#undef _mm512_mask_cmp_epu32_mask
#undef _mm512_mask_cmp_epi64_mask
#undef _mm512_mask_cmp_epu64_mask
#undef _mm512_rol_epi32
#undef _mm512_mask_rol_epi32
#undef _mm512_maskz_rol_epi32
#undef _mm512_rol_epi64
#undef _mm512_mask_rol_epi64
#undef _mm512_maskz_rol_epi64
#undef _mm512_ror_epi32
#undef _mm512_mask_ror_epi32
#undef _mm512_maskz_ror_epi32
#undef _mm512_ror_epi64
#undef _mm512_mask_ror_epi64
#undef _mm512_maskz_ror_epi64
#undef _mm512_fixupimm_round_pd
#undef _mm512_mask_fixupimm_round_pd
#undef _mm512_fixupimm_pd
#undef _mm512_mask_fixupimm_pd
#undef _mm512_maskz_fixupimm_round_pd
#undef _mm512_maskz_fixupimm_pd
#undef _mm512_fixupimm_round_ps
#undef _mm512_mask_fixupimm_round_ps
#undef _mm512_fixupimm_ps
#undef _mm512_mask_fixupimm_ps
#undef _mm512_maskz_fixupimm_round_ps
#undef _mm512_maskz_fixupimm_ps
#undef _mm_fixupimm_round_sd
#undef _mm_mask_fixupimm_round_sd
#undef _mm_fixupimm_sd
#undef _mm_mask_fixupimm_sd
#undef _mm_maskz_fixupimm_round_sd
#undef _mm_maskz_fixupimm_sd
#undef _mm_fixupimm_round_ss
#undef _mm_mask_fixupimm_round_ss
#undef _mm_fixupimm_ss
#undef _mm_mask_fixupimm_ss
#undef _mm_maskz_fixupimm_round_ss
#undef _mm_maskz_fixupimm_ss
#undef _mm_getexp_round_sd
#undef _mm_mask_getexp_round_sd
#undef _mm_maskz_getexp_round_sd
#undef _mm_getexp_round_ss
#undef _mm_mask_getexp_round_ss
#undef _mm_maskz_getexp_round_ss
#undef _mm_getmant_round_sd
#undef _mm_getmant_sd
#undef _mm_mask_getmant_sd
#undef _mm_mask_getmant_round_sd
#undef _mm_maskz_getmant_sd
#undef _mm_maskz_getmant_round_sd
#undef _mm_getmant_round_ss
#undef _mm_getmant_ss
#undef _mm_mask_getmant_ss
#undef _mm_mask_getmant_round_ss
#undef _mm_maskz_getmant_ss
#undef _mm_maskz_getmant_round_ss
#undef _mm_comi_round_sd
#undef _mm_comi_round_ss
#undef _mm_cvt_roundsd_si64
#undef _mm512_ternarylogic_epi32
#undef _mm512_mask_ternarylogic_epi32
#undef _mm512_maskz_ternarylogic_epi32
#undef _mm512_ternarylogic_epi64
#undef _mm512_mask_ternarylogic_epi64
#undef _mm512_maskz_ternarylogic_epi64
#undef _mm_cvt_roundsd_i64
#undef _mm_cvt_roundsd_si32
#undef _mm_cvt_roundsd_i32
#undef _mm_cvt_roundsd_u32
#undef _mm_cvt_roundsd_u64
#undef _mm_cvt_roundss_si32
#undef _mm_cvt_roundss_i32
#undef _mm_cvt_roundss_si64
#undef _mm_cvt_roundss_i64
#undef _mm_cvt_roundss_u32
#undef _mm_cvt_roundss_u64
#undef _mm_cvtt_roundsd_i32
#undef _mm_cvtt_roundsd_si32
#undef _mm_cvtt_roundsd_si64
#undef _mm_cvtt_roundsd_i64
#undef _mm_cvtt_roundsd_u32
#undef _mm_cvtt_roundsd_u64
#undef _mm_cvtt_roundss_i32
#undef _mm_cvtt_roundss_si32
#undef _mm_cvtt_roundss_i64
#undef _mm_cvtt_roundss_si64
#undef _mm_cvtt_roundss_u32
#undef _mm_cvtt_roundss_u64
#undef _mm512_permute_pd
#undef _mm512_mask_permute_pd
#undef _mm512_maskz_permute_pd
#undef _mm512_permute_ps
#undef _mm512_mask_permute_ps
#undef _mm512_maskz_permute_ps
#undef _mm512_cvtt_roundpd_epu32
#undef _mm512_mask_cvtt_roundpd_epu32
#undef _mm512_maskz_cvtt_roundpd_epu32
#undef _mm_roundscale_round_sd
#undef _mm_roundscale_sd
#undef _mm_mask_roundscale_sd
#undef _mm_mask_roundscale_round_sd
#undef _mm_maskz_roundscale_sd
#undef _mm_maskz_roundscale_round_sd
#undef _mm_roundscale_round_ss
#undef _mm_roundscale_ss
#undef _mm_mask_roundscale_ss
#undef _mm_mask_roundscale_round_ss
#undef _mm_maskz_roundscale_ss
#undef _mm_maskz_roundscale_round_ss
#undef _mm512_scalef_round_pd
#undef _mm512_mask_scalef_round_pd
#undef _mm512_maskz_scalef_round_pd
#undef _mm512_scalef_round_ps
#undef _mm512_mask_scalef_round_ps
#undef _mm512_maskz_scalef_round_ps
#undef _mm_scalef_round_sd
#undef _mm_mask_scalef_round_sd
#undef _mm_maskz_scalef_round_sd
#undef _mm_scalef_round_ss
#undef _mm_mask_scalef_round_ss
#undef _mm_maskz_scalef_round_ss
#undef _mm512_shuffle_f32x4
#undef _mm512_mask_shuffle_f32x4
#undef _mm512_maskz_shuffle_f32x4
#undef _mm512_shuffle_f64x2
#undef _mm512_mask_shuffle_f64x2
#undef _mm512_maskz_shuffle_f64x2
#undef _mm512_shuffle_i32x4
#undef _mm512_mask_shuffle_i32x4
#undef _mm512_maskz_shuffle_i32x4
#undef _mm512_shuffle_i64x2
#undef _mm512_mask_shuffle_i64x2
#undef _mm512_maskz_shuffle_i64x2
#undef _mm512_shuffle_pd
#undef _mm512_mask_shuffle_pd
#undef _mm512_maskz_shuffle_pd
#undef _mm512_shuffle_ps
#undef _mm512_mask_shuffle_ps
#undef _mm512_maskz_shuffle_ps
#undef _mm_sqrt_round_sd
#undef _mm_mask_sqrt_round_sd
#undef _mm_maskz_sqrt_round_sd
#undef _mm_sqrt_round_ss
#undef _mm_mask_sqrt_round_ss
#undef _mm_maskz_sqrt_round_ss
#undef _mm512_extracti32x4_epi32
#undef _mm512_mask_extracti32x4_epi32
#undef _mm512_maskz_extracti32x4_epi32
#undef _mm512_extracti64x4_epi64
#undef _mm512_mask_extracti64x4_epi64
#undef _mm512_maskz_extracti64x4_epi64
#undef _mm512_insertf64x4
#undef _mm512_mask_insertf64x4
#undef _mm512_maskz_insertf64x4
#undef _mm512_inserti64x4
#undef _mm512_mask_inserti64x4
#undef _mm512_maskz_inserti64x4
#undef _mm512_insertf32x4
#undef _mm512_mask_insertf32x4
#undef _mm512_maskz_insertf32x4
#undef _mm512_inserti32x4
#undef _mm512_mask_inserti32x4
#undef _mm512_maskz_inserti32x4
#undef _mm512_getmant_round_pd
#undef _mm512_mask_getmant_round_pd
#undef _mm512_maskz_getmant_round_pd
#undef _mm512_getmant_pd
#undef _mm512_mask_getmant_pd
#undef _mm512_maskz_getmant_pd
#undef _mm512_getmant_round_ps
#undef _mm512_mask_getmant_round_ps
#undef _mm512_maskz_getmant_round_ps
#undef _mm512_getmant_ps
#undef _mm512_mask_getmant_ps
#undef _mm512_maskz_getmant_ps
#undef _mm512_getexp_round_pd
#undef _mm512_mask_getexp_round_pd
#undef _mm512_maskz_getexp_round_pd
#undef _mm512_getexp_round_ps
#undef _mm512_mask_getexp_round_ps
#undef _mm512_maskz_getexp_round_ps
#undef _mm512_i64gather_ps
#undef _mm512_mask_i64gather_ps
#undef _mm512_i64gather_epi32
#undef _mm512_mask_i64gather_epi32
#undef _mm512_i64gather_pd
#undef _mm512_mask_i64gather_pd
#undef _mm512_i64gather_epi64
#undef _mm512_mask_i64gather_epi64
#undef _mm512_i32gather_ps
#undef _mm512_mask_i32gather_ps
#undef _mm512_i32gather_epi32
#undef _mm512_mask_i32gather_epi32
#undef _mm512_i32gather_pd
#undef _mm512_mask_i32gather_pd
#undef _mm512_i32gather_epi64
#undef _mm512_mask_i32gather_epi64
#undef _mm512_i64scatter_ps
#undef _mm512_mask_i64scatter_ps
#undef _mm512_i64scatter_epi32
#undef _mm512_mask_i64scatter_epi32
#undef _mm512_i64scatter_pd
#undef _mm512_mask_i64scatter_pd
#undef _mm512_i64scatter_epi64
#undef _mm512_mask_i64scatter_epi64
#undef _mm512_i32scatter_ps
#undef _mm512_mask_i32scatter_ps
#undef _mm512_i32scatter_epi32
#undef _mm512_mask_i32scatter_epi32
#undef _mm512_i32scatter_pd
#undef _mm512_mask_i32scatter_pd
#undef _mm512_i32scatter_epi64
#undef _mm512_mask_i32scatter_epi64
#undef _mm_fmadd_round_ss
#undef _mm_mask_fmadd_round_ss
#undef _mm_maskz_fmadd_round_ss
#undef _mm_mask3_fmadd_round_ss
#undef _mm_fmsub_round_ss
#undef _mm_mask_fmsub_round_ss
#undef _mm_maskz_fmsub_round_ss
#undef _mm_mask3_fmsub_round_ss
#undef _mm_fnmadd_round_ss
#undef _mm_mask_fnmadd_round_ss
#undef _mm_maskz_fnmadd_round_ss
#undef _mm_mask3_fnmadd_round_ss
#undef _mm_fnmsub_round_ss
#undef _mm_mask_fnmsub_round_ss
#undef _mm_maskz_fnmsub_round_ss
#undef _mm_mask3_fnmsub_round_ss
#undef _mm_fmadd_round_sd
#undef _mm_mask_fmadd_round_sd
#undef _mm_maskz_fmadd_round_sd
#undef _mm_mask3_fmadd_round_sd
#undef _mm_fmsub_round_sd
#undef _mm_mask_fmsub_round_sd
#undef _mm_maskz_fmsub_round_sd
#undef _mm_mask3_fmsub_round_sd
#undef _mm_fnmadd_round_sd
#undef _mm_mask_fnmadd_round_sd
#undef _mm_maskz_fnmadd_round_sd
#undef _mm_mask3_fnmadd_round_sd
#undef _mm_fnmsub_round_sd
#undef _mm_mask_fnmsub_round_sd
#undef _mm_maskz_fnmsub_round_sd
#undef _mm_mask3_fnmsub_round_sd
#undef _mm512_permutex_pd
#undef _mm512_mask_permutex_pd
#undef _mm512_maskz_permutex_pd
#undef _mm512_permutex_epi64
#undef _mm512_mask_permutex_epi64
#undef _mm512_maskz_permutex_epi64
#undef _kshiftli_mask16
#undef _kshiftri_mask16
#undef _mm_cmp_round_ss_mask
#undef _mm_mask_cmp_round_ss_mask
#undef _mm_cmp_ss_mask
#undef _mm_mask_cmp_ss_mask
#undef _mm_cmp_round_sd_mask
#undef _mm_mask_cmp_round_sd_mask
#undef _mm_cmp_sd_mask
#undef _mm_mask_cmp_sd_mask
#undef _mm512_shuffle_epi32
#undef _mm512_mask_shuffle_epi32
#undef _mm512_maskz_shuffle_epi32
#undef _mm512_cvt_roundps_pd
#undef _mm512_mask_cvt_roundps_pd
#undef _mm512_maskz_cvt_roundps_pd
#undef _mm_cvt_roundsd_ss
#undef _mm_mask_cvt_roundsd_ss
#undef _mm_maskz_cvt_roundsd_ss
#undef _mm_cvt_roundi64_sd
#undef _mm_cvt_roundsi64_sd
#undef _mm_cvt_roundsi32_ss
#undef _mm_cvt_roundi32_ss
#undef _mm_cvt_roundsi64_ss
#undef _mm_cvt_roundi64_ss
#undef _mm_cvt_roundss_sd
#undef _mm_mask_cvt_roundss_sd
#undef _mm_maskz_cvt_roundss_sd
#undef _mm_cvt_roundu64_sd
#undef _mm_cvt_roundu32_ss
#undef _mm_cvt_roundu64_ss
#undef _mm512_i32logather_pd
#undef _mm512_mask_i32logather_pd
#undef _mm512_i32logather_epi64
#undef _mm512_mask_i32logather_epi64
#undef _mm512_i32loscatter_pd
#undef _mm512_mask_i32loscatter_pd
#undef _mm512_i32loscatter_epi64
#undef _mm512_mask_i32loscatter_epi64

#pragma GCC system_header

__m512d _mm512_max_round_pd(__m512d a, __m512d b, int c);
__m512d _mm512_mask_max_round_pd(__m512d a, __mmask8 b, __m512d c, __m512d d,
                                 int e);
__m512d _mm512_maskz_max_round_pd(__mmask8 a, __m512d b, __m512d c, int d);
__m512 _mm512_max_round_ps(__m512 a, __m512 b, int c);
__m512 _mm512_mask_max_round_ps(__m512 a, __mmask16 b, __m512 c, __m512 d,
                                int e);
__m512 _mm512_maskz_max_round_ps(__mmask16 a, __m512 b, __m512 c, int d);
__m128 _mm_max_round_ss(__m128 a, __m128 b, int c);
__m128 _mm_mask_max_round_ss(__m128 a, __mmask8 b, __m128 c, __m128 d, int e);
__m128 _mm_maskz_max_round_ss(__mmask8 a, __m128 b, __m128 c, int d);
__m128d _mm_max_round_sd(__m128d a, __m128d b, int c);
__m128d _mm_mask_max_round_sd(__m128d a, __mmask8 b, __m128d c, __m128d d,
                              int e);
__m128d _mm_maskz_max_round_sd(__mmask8 a, __m128d b, __m128d c, int d);
__m512d _mm512_min_round_pd(__m512d a, __m512d b, int c);
__m512d _mm512_mask_min_round_pd(__m512d a, __mmask8 b, __m512d c, __m512d d,
                                 int e);
__m512d _mm512_maskz_min_round_pd(__mmask8 a, __m512d b, __m512d c, int d);
__m512 _mm512_min_round_ps(__m512 a, __m512 b, int c);
__m512 _mm512_mask_min_round_ps(__m512 a, __mmask16 b, __m512 c, __m512 d,
                                int e);
__m512 _mm512_maskz_min_round_ps(__mmask16 a, __m512 b, __m512 c, int d);
__m128 _mm_min_round_ss(__m128 a, __m128 b, int c);
__m128 _mm_mask_min_round_ss(__m128 a, __mmask8 b, __m128 c, __m128 d, int e);
__m128 _mm_maskz_min_round_ss(__mmask8 a, __m128 b, __m128 c, int d);
__m128d _mm_min_round_sd(__m128d a, __m128d b, int c);
__m128d _mm_mask_min_round_sd(__m128d a, __mmask8 b, __m128d c, __m128d d,
                              int e);
__m128d _mm_maskz_min_round_sd(__mmask8 a, __m128d b, __m128d c, int d);
__m512d _mm512_sqrt_round_pd(__m512d a, int b);
__m512d _mm512_mask_sqrt_round_pd(__m512d a, __mmask8 b, __m512d c, int d);
__m512d _mm512_maskz_sqrt_round_pd(__mmask8 a, __m512d b, int c);
__m512 _mm512_sqrt_round_ps(__m512 a, int b);
__m512 _mm512_mask_sqrt_round_ps(__m512 a, __mmask16 b, __m512 c, int d);
__m512 _mm512_maskz_sqrt_round_ps(__mmask16 a, __m512 b, int c);
__m128 _mm_add_round_ss(__m128 a, __m128 b, int c);
__m128 _mm_mask_add_round_ss(__m128 a, __mmask8 b, __m128 c, __m128 d, int e);
__m128 _mm_maskz_add_round_ss(__mmask8 a, __m128 b, __m128 c, int d);
__m128d _mm_add_round_sd(__m128d a, __m128d b, int c);
__m128d _mm_mask_add_round_sd(__m128d a, __mmask8 b, __m128d c, __m128d d,
                              int e);
__m128d _mm_maskz_add_round_sd(__mmask8 a, __m128d b, __m128d c, int d);
__m512d _mm512_add_round_pd(__m512d a, __m512d b, int c);
__m512d _mm512_mask_add_round_pd(__m512d a, __mmask8 b, __m512d c, __m512d d,
                                 int e);
__m512d _mm512_maskz_add_round_pd(__mmask8 a, __m512d b, __m512d c, int d);
__m512 _mm512_add_round_ps(__m512 a, __m512 b, int c);
__m512 _mm512_mask_add_round_ps(__m512 a, __mmask16 b, __m512 c, __m512 d,
                                int e);
__m512 _mm512_maskz_add_round_ps(__mmask16 a, __m512 b, __m512 c, int d);
__m128 _mm_sub_round_ss(__m128 a, __m128 b, int c);
__m128 _mm_mask_sub_round_ss(__m128 a, __mmask8 b, __m128 c, __m128 d, int e);
__m128 _mm_maskz_sub_round_ss(__mmask8 a, __m128 b, __m128 c, int d);
__m128d _mm_sub_round_sd(__m128d a, __m128d b, int c);
__m128d _mm_mask_sub_round_sd(__m128d a, __mmask8 b, __m128d c, __m128d d,
                              int e);
__m128d _mm_maskz_sub_round_sd(__mmask8 a, __m128d b, __m128d c, int d);
__m512d _mm512_sub_round_pd(__m512d a, __m512d b, int c);
__m512d _mm512_mask_sub_round_pd(__m512d a, __mmask8 b, __m512d c, __m512d d,
                                 int e);
__m512d _mm512_maskz_sub_round_pd(__mmask8 a, __m512d b, __m512d c, int d);
__m512 _mm512_sub_round_ps(__m512 a, __m512 b, int c);
__m512 _mm512_mask_sub_round_ps(__m512 a, __mmask16 b, __m512 c, __m512 d,
                                int e);
__m512 _mm512_maskz_sub_round_ps(__mmask16 a, __m512 b, __m512 c, int d);
__m128 _mm_mul_round_ss(__m128 a, __m128 b, int c);
__m128 _mm_mask_mul_round_ss(__m128 a, __mmask8 b, __m128 c, __m128 d, int e);
__m128 _mm_maskz_mul_round_ss(__mmask8 a, __m128 b, __m128 c, int d);
__m128d _mm_mul_round_sd(__m128d a, __m128d b, int c);
__m128d _mm_mask_mul_round_sd(__m128d a, __mmask8 b, __m128d c, __m128d d,
                              int e);
__m128d _mm_maskz_mul_round_sd(__mmask8 a, __m128d b, __m128d c, int d);
__m512d _mm512_mul_round_pd(__m512d a, __m512d b, int c);
__m512d _mm512_mask_mul_round_pd(__m512d a, __mmask8 b, __m512d c, __m512d d,
                                 int e);
__m512d _mm512_maskz_mul_round_pd(__mmask8 a, __m512d b, __m512d c, int d);
__m512 _mm512_mul_round_ps(__m512 a, __m512 b, int c);
__m512 _mm512_mask_mul_round_ps(__m512 a, __mmask16 b, __m512 c, __m512 d,
                                int e);
__m512 _mm512_maskz_mul_round_ps(__mmask16 a, __m512 b, __m512 c, int d);
__m128 _mm_div_round_ss(__m128 a, __m128 b, int c);
__m128 _mm_mask_div_round_ss(__m128 a, __mmask8 b, __m128 c, __m128 d, int e);
__m128 _mm_maskz_div_round_ss(__mmask8 a, __m128 b, __m128 c, int d);
__m128d _mm_div_round_sd(__m128d a, __m128d b, int c);
__m128d _mm_mask_div_round_sd(__m128d a, __mmask8 b, __m128d c, __m128d d,
                              int e);
__m128d _mm_maskz_div_round_sd(__mmask8 a, __m128d b, __m128d c, int d);
__m512d _mm512_div_round_pd(__m512d a, __m512d b, int c);
__m512d _mm512_mask_div_round_pd(__m512d a, __mmask8 b, __m512d c, __m512d d,
                                 int e);
__m512d _mm512_maskz_div_round_pd(__mmask8 a, __m512d b, __m512d c, int d);
__m512 _mm512_div_round_ps(__m512 a, __m512 b, int c);
__m512 _mm512_mask_div_round_ps(__m512 a, __mmask16 b, __m512 c, __m512 d,
                                int e);
__m512 _mm512_maskz_div_round_ps(__mmask16 a, __m512 b, __m512 c, int d);
__m512 _mm512_roundscale_ps(__m512 a, int b);
__m512 _mm512_mask_roundscale_ps(__m512 a, __mmask16 b, __m512 c, int d);
__m512 _mm512_maskz_roundscale_ps(__mmask16 a, __m512 b, int c);
__m512 _mm512_mask_roundscale_round_ps(__m512 a, __mmask16 b, __m512 c, int d,
                                       int e);
__m512 _mm512_maskz_roundscale_round_ps(__mmask16 a, __m512 b, int c, int d);
__m512 _mm512_roundscale_round_ps(__m512 a, int b, int c);
__m512d _mm512_roundscale_pd(__m512d a, int b);
__m512d _mm512_mask_roundscale_pd(__m512d a, __mmask8 b, __m512d c, int d);
__m512d _mm512_maskz_roundscale_pd(__mmask8 a, __m512d b, int c);
__m512d _mm512_mask_roundscale_round_pd(__m512d a, __mmask8 b, __m512d c, int d,
                                        int e);
__m512d _mm512_maskz_roundscale_round_pd(__mmask8 a, __m512d b, int c, int d);
__m512d _mm512_roundscale_round_pd(__m512d a, int b, int c);
__m512d _mm512_fmadd_round_pd(__m512d a, __m512d b, __m512d c, int d);
__m512d _mm512_mask_fmadd_round_pd(__m512d a, __mmask8 b, __m512d c, __m512d d,
                                   int e);
__m512d _mm512_mask3_fmadd_round_pd(__m512d a, __m512d b, __m512d c, __mmask8 d,
                                    int e);
__m512d _mm512_maskz_fmadd_round_pd(__mmask8 a, __m512d b, __m512d c, __m512d d,
                                    int e);
__m512d _mm512_fmsub_round_pd(__m512d a, __m512d b, __m512d c, int d);
__m512d _mm512_mask_fmsub_round_pd(__m512d a, __mmask8 b, __m512d c, __m512d d,
                                   int e);
__m512d _mm512_maskz_fmsub_round_pd(__mmask8 a, __m512d b, __m512d c, __m512d d,
                                    int e);
__m512d _mm512_fnmadd_round_pd(__m512d a, __m512d b, __m512d c, int d);
__m512d _mm512_mask3_fnmadd_round_pd(__m512d a, __m512d b, __m512d c,
                                     __mmask8 d, int e);
__m512d _mm512_maskz_fnmadd_round_pd(__mmask8 a, __m512d b, __m512d c,
                                     __m512d d, int e);
__m512d _mm512_fnmsub_round_pd(__m512d a, __m512d b, __m512d c, int d);
__m512d _mm512_maskz_fnmsub_round_pd(__mmask8 a, __m512d b, __m512d c,
                                     __m512d d, int e);
__m512 _mm512_fmadd_round_ps(__m512 a, __m512 b, __m512 c, int d);
__m512 _mm512_mask_fmadd_round_ps(__m512 a, __mmask16 b, __m512 c, __m512 d,
                                  int e);
__m512 _mm512_mask3_fmadd_round_ps(__m512 a, __m512 b, __m512 c, __mmask16 d,
                                   int e);
__m512 _mm512_maskz_fmadd_round_ps(__mmask16 a, __m512 b, __m512 c, __m512 d,
                                   int e);
__m512 _mm512_fmsub_round_ps(__m512 a, __m512 b, __m512 c, int d);
__m512 _mm512_mask_fmsub_round_ps(__m512 a, __mmask16 b, __m512 c, __m512 d,
                                  int e);
__m512 _mm512_maskz_fmsub_round_ps(__mmask16 a, __m512 b, __m512 c, __m512 d,
                                   int e);
__m512 _mm512_fnmadd_round_ps(__m512 a, __m512 b, __m512 c, int d);
__m512 _mm512_mask3_fnmadd_round_ps(__m512 a, __m512 b, __m512 c, __mmask16 d,
                                    int e);
__m512 _mm512_maskz_fnmadd_round_ps(__mmask16 a, __m512 b, __m512 c, __m512 d,
                                    int e);
__m512 _mm512_fnmsub_round_ps(__m512 a, __m512 b, __m512 c, int d);
__m512 _mm512_maskz_fnmsub_round_ps(__mmask16 a, __m512 b, __m512 c, __m512 d,
                                    int e);
__m512d _mm512_fmaddsub_round_pd(__m512d a, __m512d b, __m512d c, int d);
__m512d _mm512_mask_fmaddsub_round_pd(__m512d a, __mmask8 b, __m512d c,
                                      __m512d d, int e);
__m512d _mm512_mask3_fmaddsub_round_pd(__m512d a, __m512d b, __m512d c,
                                       __mmask8 d, int e);
__m512d _mm512_maskz_fmaddsub_round_pd(__mmask8 a, __m512d b, __m512d c,
                                       __m512d d, int e);
__m512d _mm512_fmsubadd_round_pd(__m512d a, __m512d b, __m512d c, int d);
__m512d _mm512_mask_fmsubadd_round_pd(__m512d a, __mmask8 b, __m512d c,
                                      __m512d d, int e);
__m512d _mm512_maskz_fmsubadd_round_pd(__mmask8 a, __m512d b, __m512d c,
                                       __m512d d, int e);
__m512 _mm512_fmaddsub_round_ps(__m512 a, __m512 b, __m512 c, int d);
__m512 _mm512_mask_fmaddsub_round_ps(__m512 a, __mmask16 b, __m512 c, __m512 d,
                                     int e);
__m512 _mm512_mask3_fmaddsub_round_ps(__m512 a, __m512 b, __m512 c, __mmask16 d,
                                      int e);
__m512 _mm512_maskz_fmaddsub_round_ps(__mmask16 a, __m512 b, __m512 c, __m512 d,
                                      int e);
__m512 _mm512_fmsubadd_round_ps(__m512 a, __m512 b, __m512 c, int d);
__m512 _mm512_mask_fmsubadd_round_ps(__m512 a, __mmask16 b, __m512 c, __m512 d,
                                     int e);
__m512 _mm512_maskz_fmsubadd_round_ps(__mmask16 a, __m512 b, __m512 c, __m512 d,
                                      int e);
__m512d _mm512_mask3_fmsub_round_pd(__m512d a, __m512d b, __m512d c, __mmask8 d,
                                    int e);
__m512 _mm512_mask3_fmsub_round_ps(__m512 a, __m512 b, __m512 c, __mmask16 d,
                                   int e);
__m512d _mm512_mask3_fmsubadd_round_pd(__m512d a, __m512d b, __m512d c,
                                       __mmask8 d, int e);
__m512 _mm512_mask3_fmsubadd_round_ps(__m512 a, __m512 b, __m512 c, __mmask16 d,
                                      int e);
__m512d _mm512_mask_fnmadd_round_pd(__m512d a, __mmask8 b, __m512d c, __m512d d,
                                    int e);
__m512 _mm512_mask_fnmadd_round_ps(__m512 a, __mmask16 b, __m512 c, __m512 d,
                                   int e);
__m512d _mm512_mask_fnmsub_round_pd(__m512d a, __mmask8 b, __m512d c, __m512d d,
                                    int e);
__m512d _mm512_mask3_fnmsub_round_pd(__m512d a, __m512d b, __m512d c,
                                     __mmask8 d, int e);
__m512 _mm512_mask_fnmsub_round_ps(__m512 a, __mmask16 b, __m512 c, __m512 d,
                                   int e);
__m512 _mm512_mask3_fnmsub_round_ps(__m512 a, __m512 b, __m512 c, __mmask16 d,
                                    int e);
__m512i _mm512_alignr_epi64(__m512i a, __m512i b, int c);
__m512i _mm512_mask_alignr_epi64(__m512i a, __mmask8 b, __m512i c, __m512i d,
                                 int e);
__m512i _mm512_maskz_alignr_epi64(__mmask8 a, __m512i b, __m512i c, int d);
__m512i _mm512_alignr_epi32(__m512i a, __m512i b, int c);
__m512i _mm512_mask_alignr_epi32(__m512i a, __mmask16 b, __m512i c, __m512i d,
                                 int e);
__m512i _mm512_maskz_alignr_epi32(__mmask16 a, __m512i b, __m512i c, int d);
__m256d _mm512_extractf64x4_pd(__m512d a, int b);
__m256d _mm512_mask_extractf64x4_pd(__m256d a, __mmask8 b, __m512d c, int d);
__m256d _mm512_maskz_extractf64x4_pd(__mmask8 a, __m512d b, int c);
__m128 _mm512_extractf32x4_ps(__m512 a, int b);
__m128 _mm512_mask_extractf32x4_ps(__m128 a, __mmask8 b, __m512 c, int d);
__m128 _mm512_maskz_extractf32x4_ps(__mmask8 a, __m512 b, int c);
__mmask16 _mm512_cmp_round_ps_mask(__m512 a, __m512 b, int c, int d);
__mmask16 _mm512_mask_cmp_round_ps_mask(__mmask16 a, __m512 b, __m512 c, int d,
                                        int e);
__mmask16 _mm512_cmp_ps_mask(__m512 a, __m512 b, int c);
__mmask16 _mm512_mask_cmp_ps_mask(__mmask16 a, __m512 b, __m512 c, int d);
__mmask16 _mm512_cmpeq_ps_mask(__m512 a, __m512 b);
__mmask16 _mm512_mask_cmpeq_ps_mask(__mmask16 a, __m512 b, __m512 c);
__mmask16 _mm512_cmplt_ps_mask(__m512 a, __m512 b);
__mmask16 _mm512_mask_cmplt_ps_mask(__mmask16 a, __m512 b, __m512 c);
__mmask16 _mm512_cmple_ps_mask(__m512 a, __m512 b);
__mmask16 _mm512_mask_cmple_ps_mask(__mmask16 a, __m512 b, __m512 c);
__mmask16 _mm512_cmpunord_ps_mask(__m512 a, __m512 b);
__mmask16 _mm512_mask_cmpunord_ps_mask(__mmask16 a, __m512 b, __m512 c);
__mmask16 _mm512_cmpneq_ps_mask(__m512 a, __m512 b);
__mmask16 _mm512_mask_cmpneq_ps_mask(__mmask16 a, __m512 b, __m512 c);
__mmask16 _mm512_cmpnlt_ps_mask(__m512 a, __m512 b);
__mmask16 _mm512_mask_cmpnlt_ps_mask(__mmask16 a, __m512 b, __m512 c);
__mmask16 _mm512_cmpnle_ps_mask(__m512 a, __m512 b);
__mmask16 _mm512_mask_cmpnle_ps_mask(__mmask16 a, __m512 b, __m512 c);
__mmask16 _mm512_cmpord_ps_mask(__m512 a, __m512 b);
__mmask16 _mm512_mask_cmpord_ps_mask(__mmask16 a, __m512 b, __m512 c);
__mmask8 _mm512_cmp_round_pd_mask(__m512d a, __m512d b, int c, int d);
__mmask8 _mm512_mask_cmp_round_pd_mask(__mmask8 a, __m512d b, __m512d c, int d,
                                       int e);
__mmask8 _mm512_cmp_pd_mask(__m512d a, __m512d b, int c);
__mmask8 _mm512_mask_cmp_pd_mask(__mmask8 a, __m512d b, __m512d c, int d);
__mmask8 _mm512_cmpeq_pd_mask(__m512d a, __m512d b);
__mmask8 _mm512_mask_cmpeq_pd_mask(__mmask8 a, __m512d b, __m512d c);
__mmask8 _mm512_cmplt_pd_mask(__m512d a, __m512d b);
__mmask8 _mm512_mask_cmplt_pd_mask(__mmask8 a, __m512d b, __m512d c);
__mmask8 _mm512_cmple_pd_mask(__m512d a, __m512d b);
__mmask8 _mm512_mask_cmple_pd_mask(__mmask8 a, __m512d b, __m512d c);
__mmask8 _mm512_cmpunord_pd_mask(__m512d a, __m512d b);
__mmask8 _mm512_mask_cmpunord_pd_mask(__mmask8 a, __m512d b, __m512d c);
__mmask8 _mm512_cmpneq_pd_mask(__m512d a, __m512d b);
__mmask8 _mm512_mask_cmpneq_pd_mask(__mmask8 a, __m512d b, __m512d c);
__mmask8 _mm512_cmpnlt_pd_mask(__m512d a, __m512d b);
__mmask8 _mm512_mask_cmpnlt_pd_mask(__mmask8 a, __m512d b, __m512d c);
__mmask8 _mm512_cmpnle_pd_mask(__m512d a, __m512d b);
__mmask8 _mm512_mask_cmpnle_pd_mask(__mmask8 a, __m512d b, __m512d c);
__mmask8 _mm512_cmpord_pd_mask(__m512d a, __m512d b);
__mmask8 _mm512_mask_cmpord_pd_mask(__mmask8 a, __m512d b, __m512d c);
__m512i _mm512_cvtt_roundps_epu32(__m512 a, int b);
__m512i _mm512_mask_cvtt_roundps_epu32(__m512i a, __mmask16 b, __m512 c, int d);
__m512i _mm512_maskz_cvtt_roundps_epu32(__mmask16 a, __m512 b, int c);
__m512 _mm512_cvt_roundepi32_ps(__m512i a, int b);
__m512 _mm512_mask_cvt_roundepi32_ps(__m512 a, __mmask16 b, __m512i c, int d);
__m512 _mm512_maskz_cvt_roundepi32_ps(__mmask16 a, __m512i b, int c);
__m512 _mm512_cvt_roundepu32_ps(__m512i a, int b);
__m512 _mm512_mask_cvt_roundepu32_ps(__m512 a, __mmask16 b, __m512i c, int d);
__m512 _mm512_maskz_cvt_roundepu32_ps(__mmask16 a, __m512i b, int c);
__m256 _mm512_cvt_roundpd_ps(__m512d a, int b);
__m256 _mm512_mask_cvt_roundpd_ps(__m256 a, __mmask8 b, __m512d c, int d);
__m256 _mm512_maskz_cvt_roundpd_ps(__mmask8 a, __m512d b, int c);
__m256i _mm512_cvt_roundps_ph(__m512 a, int b);
__m256i _mm512_mask_cvt_roundps_ph(__m256i a, __mmask16 b, __m512 c, int d);
__m256i _mm512_maskz_cvt_roundps_ph(__mmask16 a, __m512 b, int c);
__m512 _mm512_cvt_roundph_ps(__m256i a, int b);
__m512 _mm512_mask_cvt_roundph_ps(__m512 a, __mmask16 b, __m256i c, int d);
__m512 _mm512_maskz_cvt_roundph_ps(__mmask16 a, __m256i b, int c);
__m256i _mm512_cvtt_roundpd_epi32(__m512d a, int b);
__m256i _mm512_mask_cvtt_roundpd_epi32(__m256i a, __mmask8 b, __m512d c, int d);
__m256i _mm512_maskz_cvtt_roundpd_epi32(__mmask8 a, __m512d b, int c);
__m512i _mm512_cvtt_roundps_epi32(__m512 a, int b);
__m512i _mm512_mask_cvtt_roundps_epi32(__m512i a, __mmask16 b, __m512 c, int d);
__m512i _mm512_maskz_cvtt_roundps_epi32(__mmask16 a, __m512 b, int c);
__m512i _mm512_cvt_roundps_epi32(__m512 a, int b);
__m512i _mm512_mask_cvt_roundps_epi32(__m512i a, __mmask16 b, __m512 c, int d);
__m512i _mm512_maskz_cvt_roundps_epi32(__mmask16 a, __m512 b, int c);
__m256i _mm512_cvt_roundpd_epi32(__m512d a, int b);
__m256i _mm512_mask_cvt_roundpd_epi32(__m256i a, __mmask8 b, __m512d c, int d);
__m256i _mm512_maskz_cvt_roundpd_epi32(__mmask8 a, __m512d b, int c);
__m512i _mm512_cvt_roundps_epu32(__m512 a, int b);
__m512i _mm512_mask_cvt_roundps_epu32(__m512i a, __mmask16 b, __m512 c, int d);
__m512i _mm512_maskz_cvt_roundps_epu32(__mmask16 a, __m512 b, int c);
__m256i _mm512_cvt_roundpd_epu32(__m512d a, int b);
__m256i _mm512_mask_cvt_roundpd_epu32(__m256i a, __mmask8 b, __m512d c, int d);
__m256i _mm512_maskz_cvt_roundpd_epu32(__mmask8 a, __m512d b, int c);
__mmask16 _mm512_cmpeq_epi32_mask(__m512i a, __m512i b);
__mmask16 _mm512_mask_cmpeq_epi32_mask(__mmask16 a, __m512i b, __m512i c);
__mmask16 _mm512_cmpge_epi32_mask(__m512i a, __m512i b);
__mmask16 _mm512_mask_cmpge_epi32_mask(__mmask16 a, __m512i b, __m512i c);
__mmask16 _mm512_cmpgt_epi32_mask(__m512i a, __m512i b);
__mmask16 _mm512_mask_cmpgt_epi32_mask(__mmask16 a, __m512i b, __m512i c);
__mmask16 _mm512_cmple_epi32_mask(__m512i a, __m512i b);
__mmask16 _mm512_mask_cmple_epi32_mask(__mmask16 a, __m512i b, __m512i c);
__mmask16 _mm512_cmplt_epi32_mask(__m512i a, __m512i b);
__mmask16 _mm512_mask_cmplt_epi32_mask(__mmask16 a, __m512i b, __m512i c);
__mmask16 _mm512_cmpneq_epi32_mask(__m512i a, __m512i b);
__mmask16 _mm512_mask_cmpneq_epi32_mask(__mmask16 a, __m512i b, __m512i c);
__mmask16 _mm512_cmpeq_epu32_mask(__m512i a, __m512i b);
__mmask16 _mm512_mask_cmpeq_epu32_mask(__mmask16 a, __m512i b, __m512i c);
__mmask16 _mm512_cmpge_epu32_mask(__m512i a, __m512i b);
__mmask16 _mm512_mask_cmpge_epu32_mask(__mmask16 a, __m512i b, __m512i c);
__mmask16 _mm512_cmpgt_epu32_mask(__m512i a, __m512i b);
__mmask16 _mm512_mask_cmpgt_epu32_mask(__mmask16 a, __m512i b, __m512i c);
__mmask16 _mm512_cmple_epu32_mask(__m512i a, __m512i b);
__mmask16 _mm512_mask_cmple_epu32_mask(__mmask16 a, __m512i b, __m512i c);
__mmask16 _mm512_cmplt_epu32_mask(__m512i a, __m512i b);
__mmask16 _mm512_mask_cmplt_epu32_mask(__mmask16 a, __m512i b, __m512i c);
__mmask16 _mm512_cmpneq_epu32_mask(__m512i a, __m512i b);
__mmask16 _mm512_mask_cmpneq_epu32_mask(__mmask16 a, __m512i b, __m512i c);
__mmask8 _mm512_cmpeq_epi64_mask(__m512i a, __m512i b);
__mmask8 _mm512_mask_cmpeq_epi64_mask(__mmask8 a, __m512i b, __m512i c);
__mmask8 _mm512_cmpge_epi64_mask(__m512i a, __m512i b);
__mmask8 _mm512_mask_cmpge_epi64_mask(__mmask8 a, __m512i b, __m512i c);
__mmask8 _mm512_cmpgt_epi64_mask(__m512i a, __m512i b);
__mmask8 _mm512_mask_cmpgt_epi64_mask(__mmask8 a, __m512i b, __m512i c);
__mmask8 _mm512_cmple_epi64_mask(__m512i a, __m512i b);
__mmask8 _mm512_mask_cmple_epi64_mask(__mmask8 a, __m512i b, __m512i c);
__mmask8 _mm512_cmplt_epi64_mask(__m512i a, __m512i b);
__mmask8 _mm512_mask_cmplt_epi64_mask(__mmask8 a, __m512i b, __m512i c);
__mmask8 _mm512_cmpneq_epi64_mask(__m512i a, __m512i b);
__mmask8 _mm512_mask_cmpneq_epi64_mask(__mmask8 a, __m512i b, __m512i c);
__mmask8 _mm512_cmpeq_epu64_mask(__m512i a, __m512i b);
__mmask8 _mm512_mask_cmpeq_epu64_mask(__mmask8 a, __m512i b, __m512i c);
__mmask8 _mm512_cmpge_epu64_mask(__m512i a, __m512i b);
__mmask8 _mm512_mask_cmpge_epu64_mask(__mmask8 a, __m512i b, __m512i c);
__mmask8 _mm512_cmpgt_epu64_mask(__m512i a, __m512i b);
__mmask8 _mm512_mask_cmpgt_epu64_mask(__mmask8 a, __m512i b, __m512i c);
__mmask8 _mm512_cmple_epu64_mask(__m512i a, __m512i b);
__mmask8 _mm512_mask_cmple_epu64_mask(__mmask8 a, __m512i b, __m512i c);
__mmask8 _mm512_cmplt_epu64_mask(__m512i a, __m512i b);
__mmask8 _mm512_mask_cmplt_epu64_mask(__mmask8 a, __m512i b, __m512i c);
__mmask8 _mm512_cmpneq_epu64_mask(__m512i a, __m512i b);
__mmask8 _mm512_mask_cmpneq_epu64_mask(__mmask8 a, __m512i b, __m512i c);
__mmask16 _mm512_cmp_epi32_mask(__m512i a, __m512i b, int c);
__mmask16 _mm512_cmp_epu32_mask(__m512i a, __m512i b, int c);
__mmask8 _mm512_cmp_epi64_mask(__m512i a, __m512i b, int c);
__mmask8 _mm512_cmp_epu64_mask(__m512i a, __m512i b, int c);
__mmask16 _mm512_mask_cmp_epi32_mask(__mmask16 a, __m512i b, __m512i c, int d);
__mmask16 _mm512_mask_cmp_epu32_mask(__mmask16 a, __m512i b, __m512i c, int d);
__mmask8 _mm512_mask_cmp_epi64_mask(__mmask8 a, __m512i b, __m512i c, int d);
__mmask8 _mm512_mask_cmp_epu64_mask(__mmask8 a, __m512i b, __m512i c, int d);
__m512i _mm512_rol_epi32(__m512i a, int b);
__m512i _mm512_mask_rol_epi32(__m512i a, __mmask16 b, __m512i c, int d);
__m512i _mm512_maskz_rol_epi32(__mmask16 a, __m512i b, int c);
__m512i _mm512_rol_epi64(__m512i a, int b);
__m512i _mm512_mask_rol_epi64(__m512i a, __mmask8 b, __m512i c, int d);
__m512i _mm512_maskz_rol_epi64(__mmask8 a, __m512i b, int c);
__m512i _mm512_ror_epi32(__m512i a, int b);
__m512i _mm512_mask_ror_epi32(__m512i a, __mmask16 b, __m512i c, int d);
__m512i _mm512_maskz_ror_epi32(__mmask16 a, __m512i b, int c);
__m512i _mm512_ror_epi64(__m512i a, int b);
__m512i _mm512_mask_ror_epi64(__m512i a, __mmask8 b, __m512i c, int d);
__m512i _mm512_maskz_ror_epi64(__mmask8 a, __m512i b, int c);
__m512d _mm512_fixupimm_round_pd(__m512d a, __m512d b, __m512i c, int d, int e);
__m512d _mm512_mask_fixupimm_round_pd(__m512d a, __mmask8 b, __m512d c,
                                      __m512i d, int e, int f);
__m512d _mm512_fixupimm_pd(__m512d a, __m512d b, __m512i c, int d);
__m512d _mm512_mask_fixupimm_pd(__m512d a, __mmask8 b, __m512d c, __m512i d,
                                int e);
__m512d _mm512_maskz_fixupimm_round_pd(__mmask8 a, __m512d b, __m512d c,
                                       __m512i d, int e, int f);
__m512d _mm512_maskz_fixupimm_pd(__mmask8 a, __m512d b, __m512d c, __m512i d,
                                 int e);
__m512 _mm512_fixupimm_round_ps(__m512 a, __m512 b, __m512i c, int d, int e);
__m512 _mm512_mask_fixupimm_round_ps(__m512 a, __mmask16 b, __m512 c, __m512i d,
                                     int e, int f);
__m512 _mm512_fixupimm_ps(__m512 a, __m512 b, __m512i c, int d);
__m512 _mm512_mask_fixupimm_ps(__m512 a, __mmask16 b, __m512 c, __m512i d,
                               int e);
__m512 _mm512_maskz_fixupimm_round_ps(__mmask16 a, __m512 b, __m512 c,
                                      __m512i d, int e, int f);
__m512 _mm512_maskz_fixupimm_ps(__mmask16 a, __m512 b, __m512 c, __m512i d,
                                int e);
__m128d _mm_fixupimm_round_sd(__m128d a, __m128d b, __m128i c, int d, int e);
__m128d _mm_mask_fixupimm_round_sd(__m128d a, __mmask8 b, __m128d c, __m128i d,
                                   int e, int f);
__m128d _mm_fixupimm_sd(__m128d a, __m128d b, __m128i c, int d);
__m128d _mm_mask_fixupimm_sd(__m128d a, __mmask8 b, __m128d c, __m128i d,
                             int e);
__m128d _mm_maskz_fixupimm_round_sd(__mmask8 a, __m128d b, __m128d c, __m128i d,
                                    int e, int f);
__m128d _mm_maskz_fixupimm_sd(__mmask8 a, __m128d b, __m128d c, __m128i d,
                              int e);
__m128 _mm_fixupimm_round_ss(__m128 a, __m128 b, __m128i c, int d, int e);
__m128 _mm_mask_fixupimm_round_ss(__m128 a, __mmask8 b, __m128 c, __m128i d,
                                  int e, int f);
__m128 _mm_fixupimm_ss(__m128 a, __m128 b, __m128i c, int d);
__m128 _mm_mask_fixupimm_ss(__m128 a, __mmask8 b, __m128 c, __m128i d, int e);
__m128 _mm_maskz_fixupimm_round_ss(__mmask8 a, __m128 b, __m128 c, __m128i d,
                                   int e, int f);
__m128 _mm_maskz_fixupimm_ss(__mmask8 a, __m128 b, __m128 c, __m128i d, int e);
__m128d _mm_getexp_round_sd(__m128d a, __m128d b, int c);
__m128d _mm_mask_getexp_round_sd(__m128d a, __mmask8 b, __m128d c, __m128d d,
                                 int e);
__m128d _mm_maskz_getexp_round_sd(__mmask8 a, __m128d b, __m128d c, int d);
__m128 _mm_getexp_round_ss(__m128 a, __m128 b, int c);
__m128 _mm_mask_getexp_round_ss(__m128 a, __mmask8 b, __m128 c, __m128 d,
                                int e);
__m128 _mm_maskz_getexp_round_ss(__mmask8 a, __m128 b, __m128 c, int d);
__m128d _mm_getmant_round_sd(__m128d a, __m128d b, int c, int d, int e);
__m128d _mm_getmant_sd(__m128d a, __m128d b, int c, int d);
__m128d _mm_mask_getmant_sd(__m128d a, __mmask8 b, __m128d c, __m128d d, int e,
                            int f);
__m128d _mm_mask_getmant_round_sd(__m128d a, __mmask8 b, __m128d c, __m128d d,
                                  int e, int f, int g);
__m128d _mm_maskz_getmant_sd(__mmask8 a, __m128d b, __m128d c, int d, int e);
__m128d _mm_maskz_getmant_round_sd(__mmask8 a, __m128d b, __m128d c, int d,
                                   int e, int f);
__m128 _mm_getmant_round_ss(__m128 a, __m128 b, int c, int d, int e);
__m128 _mm_getmant_ss(__m128 a, __m128 b, int c, int d);
__m128 _mm_mask_getmant_ss(__m128 a, __mmask8 b, __m128 c, __m128 d, int e,
                           int f);
__m128 _mm_mask_getmant_round_ss(__m128 a, __mmask8 b, __m128 c, __m128 d,
                                 int e, int f, int g);
__m128 _mm_maskz_getmant_ss(__mmask8 a, __m128 b, __m128 c, int d, int e);
__m128 _mm_maskz_getmant_round_ss(__mmask8 a, __m128 b, __m128 c, int d, int e,
                                  int f);
int _mm_comi_round_sd(__m128d a, __m128d b, int c, int d);
int _mm_comi_round_ss(__m128 a, __m128 b, int c, int d);
long long _mm_cvt_roundsd_si64(__m128d a, int b);
__m512i _mm512_ternarylogic_epi32(__m512i a, __m512i b, __m512i c, int d);
__m512i _mm512_mask_ternarylogic_epi32(__m512i a, __mmask16 b, __m512i c,
                                       __m512i d, int e);
__m512i _mm512_maskz_ternarylogic_epi32(__mmask16 a, __m512i b, __m512i c,
                                        __m512i d, int e);
__m512i _mm512_ternarylogic_epi64(__m512i a, __m512i b, __m512i c, int d);
__m512i _mm512_mask_ternarylogic_epi64(__m512i a, __mmask8 b, __m512i c,
                                       __m512i d, int e);
__m512i _mm512_maskz_ternarylogic_epi64(__mmask8 a, __m512i b, __m512i c,
                                        __m512i d, int e);
long long _mm_cvt_roundsd_i64(__m128d a, int b);
int _mm_cvt_roundsd_si32(__m128d a, int b);
int _mm_cvt_roundsd_i32(__m128d a, int b);
unsigned int _mm_cvt_roundsd_u32(__m128d a, int b);
unsigned long long _mm_cvt_roundsd_u64(__m128d a, int b);
int _mm_cvt_roundss_si32(__m128 a, int b);
int _mm_cvt_roundss_i32(__m128 a, int b);
long long _mm_cvt_roundss_si64(__m128 a, int b);
long long _mm_cvt_roundss_i64(__m128 a, int b);
unsigned int _mm_cvt_roundss_u32(__m128 a, int b);
unsigned long long _mm_cvt_roundss_u64(__m128 a, int b);
int _mm_cvtt_roundsd_i32(__m128d a, int b);
int _mm_cvtt_roundsd_si32(__m128d a, int b);
long long _mm_cvtt_roundsd_si64(__m128d a, int b);
long long _mm_cvtt_roundsd_i64(__m128d a, int b);
unsigned int _mm_cvtt_roundsd_u32(__m128d a, int b);
unsigned long long _mm_cvtt_roundsd_u64(__m128d a, int b);
int _mm_cvtt_roundss_i32(__m128 a, int b);
int _mm_cvtt_roundss_si32(__m128 a, int b);
long long _mm_cvtt_roundss_i64(__m128 a, int b);
long long _mm_cvtt_roundss_si64(__m128 a, int b);
unsigned int _mm_cvtt_roundss_u32(__m128 a, int b);
unsigned long long _mm_cvtt_roundss_u64(__m128 a, int b);
__m512d _mm512_permute_pd(__m512d a, int b);
__m512d _mm512_mask_permute_pd(__m512d a, __mmask8 b, __m512d c, int d);
__m512d _mm512_maskz_permute_pd(__mmask8 a, __m512d b, int c);
__m512 _mm512_permute_ps(__m512 a, int b);
__m512 _mm512_mask_permute_ps(__m512 a, __mmask16 b, __m512 c, int d);
__m512 _mm512_maskz_permute_ps(__mmask16 a, __m512 b, int c);
__m256i _mm512_cvtt_roundpd_epu32(__m512d a, int b);
__m256i _mm512_mask_cvtt_roundpd_epu32(__m256i a, __mmask8 b, __m512d c, int d);
__m256i _mm512_maskz_cvtt_roundpd_epu32(__mmask8 a, __m512d b, int c);
__m128d _mm_roundscale_round_sd(__m128d a, __m128d b, int c, int d);
__m128d _mm_roundscale_sd(__m128d a, __m128d b, int c);
__m128d _mm_mask_roundscale_sd(__m128d a, __mmask8 b, __m128d c, __m128d d,
                               int e);
__m128d _mm_mask_roundscale_round_sd(__m128d a, __mmask8 b, __m128d c,
                                     __m128d d, int e, int f);
__m128d _mm_maskz_roundscale_sd(__mmask8 a, __m128d b, __m128d c, int d);
__m128d _mm_maskz_roundscale_round_sd(__mmask8 a, __m128d b, __m128d c, int d,
                                      int e);
__m128 _mm_roundscale_round_ss(__m128 a, __m128 b, int c, int d);
__m128 _mm_roundscale_ss(__m128 a, __m128 b, int c);
__m128 _mm_mask_roundscale_ss(__m128 a, __mmask8 b, __m128 c, __m128 d, int e);
__m128 _mm_mask_roundscale_round_ss(__m128 a, __mmask8 b, __m128 c, __m128 d,
                                    int e, int f);
__m128 _mm_maskz_roundscale_ss(__mmask8 a, __m128 b, __m128 c, int d);
__m128 _mm_maskz_roundscale_round_ss(__mmask8 a, __m128 b, __m128 c, int d,
                                     int e);
__m512d _mm512_scalef_round_pd(__m512d a, __m512d b, int c);
__m512d _mm512_mask_scalef_round_pd(__m512d a, __mmask8 b, __m512d c, __m512d d,
                                    int e);
__m512d _mm512_maskz_scalef_round_pd(__mmask8 a, __m512d b, __m512d c, int d);
__m512 _mm512_scalef_round_ps(__m512 a, __m512 b, int c);
__m512 _mm512_mask_scalef_round_ps(__m512 a, __mmask16 b, __m512 c, __m512 d,
                                   int e);
__m512 _mm512_maskz_scalef_round_ps(__mmask16 a, __m512 b, __m512 c, int d);
__m128d _mm_scalef_round_sd(__m128d a, __m128d b, int c);
__m128d _mm_mask_scalef_round_sd(__m128d a, __mmask8 b, __m128d c, __m128d d,
                                 int e);
__m128d _mm_maskz_scalef_round_sd(__mmask8 a, __m128d b, __m128d c, int d);
__m128 _mm_scalef_round_ss(__m128 a, __m128 b, int c);
__m128 _mm_mask_scalef_round_ss(__m128 a, __mmask8 b, __m128 c, __m128 d,
                                int e);
__m128 _mm_maskz_scalef_round_ss(__mmask8 a, __m128 b, __m128 c, int d);
__m512 _mm512_shuffle_f32x4(__m512 a, __m512 b, int c);
__m512 _mm512_mask_shuffle_f32x4(__m512 a, __mmask16 b, __m512 c, __m512 d,
                                 int e);
__m512 _mm512_maskz_shuffle_f32x4(__mmask16 a, __m512 b, __m512 c, int d);
__m512d _mm512_shuffle_f64x2(__m512d a, __m512d b, int c);
__m512d _mm512_mask_shuffle_f64x2(__m512d a, __mmask8 b, __m512d c, __m512d d,
                                  int e);
__m512d _mm512_maskz_shuffle_f64x2(__mmask8 a, __m512d b, __m512d c, int d);
__m512i _mm512_shuffle_i32x4(__m512i a, __m512i b, int c);
__m512i _mm512_mask_shuffle_i32x4(__m512i a, __mmask16 b, __m512i c, __m512i d,
                                  int e);
__m512i _mm512_maskz_shuffle_i32x4(__mmask16 a, __m512i b, __m512i c, int d);
__m512i _mm512_shuffle_i64x2(__m512i a, __m512i b, int c);
__m512i _mm512_mask_shuffle_i64x2(__m512i a, __mmask8 b, __m512i c, __m512i d,
                                  int e);
__m512i _mm512_maskz_shuffle_i64x2(__mmask8 a, __m512i b, __m512i c, int d);
__m512d _mm512_shuffle_pd(__m512d a, __m512d b, int c);
__m512d _mm512_mask_shuffle_pd(__m512d a, __mmask8 b, __m512d c, __m512d d,
                               int e);
__m512d _mm512_maskz_shuffle_pd(__mmask8 a, __m512d b, __m512d c, int d);
__m512 _mm512_shuffle_ps(__m512 a, __m512 b, int c);
__m512 _mm512_mask_shuffle_ps(__m512 a, __mmask16 b, __m512 c, __m512 d, int e);
__m512 _mm512_maskz_shuffle_ps(__mmask16 a, __m512 b, __m512 c, int d);
__m128d _mm_sqrt_round_sd(__m128d a, __m128d b, int c);
__m128d _mm_mask_sqrt_round_sd(__m128d a, __mmask8 b, __m128d c, __m128d d,
                               int e);
__m128d _mm_maskz_sqrt_round_sd(__mmask8 a, __m128d b, __m128d c, int d);
__m128 _mm_sqrt_round_ss(__m128 a, __m128 b, int c);
__m128 _mm_mask_sqrt_round_ss(__m128 a, __mmask8 b, __m128 c, __m128 d, int e);
__m128 _mm_maskz_sqrt_round_ss(__mmask8 a, __m128 b, __m128 c, int d);
__m128i _mm512_extracti32x4_epi32(__m512i a, int b);
__m128i _mm512_mask_extracti32x4_epi32(__m128i a, __mmask8 b, __m512i c, int d);
__m128i _mm512_maskz_extracti32x4_epi32(__mmask8 a, __m512i b, int c);
__m256i _mm512_extracti64x4_epi64(__m512i a, int b);
__m256i _mm512_mask_extracti64x4_epi64(__m256i a, __mmask8 b, __m512i c, int d);
__m256i _mm512_maskz_extracti64x4_epi64(__mmask8 a, __m512i b, int c);
__m512d _mm512_insertf64x4(__m512d a, __m256d b, int c);
__m512d _mm512_mask_insertf64x4(__m512d a, __mmask8 b, __m512d c, __m256d d,
                                int e);
__m512d _mm512_maskz_insertf64x4(__mmask8 a, __m512d b, __m256d c, int d);
__m512i _mm512_inserti64x4(__m512i a, __m256i b, int c);
__m512i _mm512_mask_inserti64x4(__m512i a, __mmask8 b, __m512i c, __m256i d,
                                int e);
__m512i _mm512_maskz_inserti64x4(__mmask8 a, __m512i b, __m256i c, int d);
__m512 _mm512_insertf32x4(__m512 a, __m128 b, int c);
__m512 _mm512_mask_insertf32x4(__m512 a, __mmask16 b, __m512 c, __m128 d,
                               int e);
__m512 _mm512_maskz_insertf32x4(__mmask16 a, __m512 b, __m128 c, int d);
__m512i _mm512_inserti32x4(__m512i a, __m128i b, int c);
__m512i _mm512_mask_inserti32x4(__m512i a, __mmask16 b, __m512i c, __m128i d,
                                int e);
__m512i _mm512_maskz_inserti32x4(__mmask16 a, __m512i b, __m128i c, int d);
__m512d _mm512_getmant_round_pd(__m512d a, int b, int c, int d);
__m512d _mm512_mask_getmant_round_pd(__m512d a, __mmask8 b, __m512d c, int d,
                                     int e, int f);
__m512d _mm512_maskz_getmant_round_pd(__mmask8 a, __m512d b, int c, int d,
                                      int e);
__m512d _mm512_getmant_pd(__m512d a, int b, int c);
__m512d _mm512_mask_getmant_pd(__m512d a, __mmask8 b, __m512d c, int d, int e);
__m512d _mm512_maskz_getmant_pd(__mmask8 a, __m512d b, int c, int d);
__m512 _mm512_getmant_round_ps(__m512 a, int b, int c, int d);
__m512 _mm512_mask_getmant_round_ps(__m512 a, __mmask16 b, __m512 c, int d,
                                    int e, int f);
__m512 _mm512_maskz_getmant_round_ps(__mmask16 a, __m512 b, int c, int d,
                                     int e);
__m512 _mm512_getmant_ps(__m512 a, int b, int c);
__m512 _mm512_mask_getmant_ps(__m512 a, __mmask16 b, __m512 c, int d, int e);
__m512 _mm512_maskz_getmant_ps(__mmask16 a, __m512 b, int c, int d);
__m512d _mm512_getexp_round_pd(__m512d a, int b);
__m512d _mm512_mask_getexp_round_pd(__m512d a, __mmask8 b, __m512d c, int d);
__m512d _mm512_maskz_getexp_round_pd(__mmask8 a, __m512d b, int c);
__m512 _mm512_getexp_round_ps(__m512 a, int b);
__m512 _mm512_mask_getexp_round_ps(__m512 a, __mmask16 b, __m512 c, int d);
__m512 _mm512_maskz_getexp_round_ps(__mmask16 a, __m512 b, int c);
__m128 _mm_fmadd_round_ss(__m128 a, __m128 b, __m128 c, int d);
__m128 _mm_mask_fmadd_round_ss(__m128 a, __mmask8 b, __m128 c, __m128 d, int e);
__m128 _mm_maskz_fmadd_round_ss(__mmask8 a, __m128 b, __m128 c, __m128 d,
                                int e);
__m128 _mm_mask3_fmadd_round_ss(__m128 a, __m128 b, __m128 c, __mmask8 d,
                                int e);
__m128 _mm_fmsub_round_ss(__m128 a, __m128 b, __m128 c, int d);
__m128 _mm_mask_fmsub_round_ss(__m128 a, __mmask8 b, __m128 c, __m128 d, int e);
__m128 _mm_maskz_fmsub_round_ss(__mmask8 a, __m128 b, __m128 c, __m128 d,
                                int e);
__m128 _mm_mask3_fmsub_round_ss(__m128 a, __m128 b, __m128 c, __mmask8 d,
                                int e);
__m128 _mm_fnmadd_round_ss(__m128 a, __m128 b, __m128 c, int d);
__m128 _mm_mask_fnmadd_round_ss(__m128 a, __mmask8 b, __m128 c, __m128 d,
                                int e);
__m128 _mm_maskz_fnmadd_round_ss(__mmask8 a, __m128 b, __m128 c, __m128 d,
                                 int e);
__m128 _mm_mask3_fnmadd_round_ss(__m128 a, __m128 b, __m128 c, __mmask8 d,
                                 int e);
__m128 _mm_fnmsub_round_ss(__m128 a, __m128 b, __m128 c, int d);
__m128 _mm_mask_fnmsub_round_ss(__m128 a, __mmask8 b, __m128 c, __m128 d,
                                int e);
__m128 _mm_maskz_fnmsub_round_ss(__mmask8 a, __m128 b, __m128 c, __m128 d,
                                 int e);
__m128 _mm_mask3_fnmsub_round_ss(__m128 a, __m128 b, __m128 c, __mmask8 d,
                                 int e);
__m128d _mm_fmadd_round_sd(__m128d a, __m128d b, __m128d c, int d);
__m128d _mm_mask_fmadd_round_sd(__m128d a, __mmask8 b, __m128d c, __m128d d,
                                int e);
__m128d _mm_maskz_fmadd_round_sd(__mmask8 a, __m128d b, __m128d c, __m128d d,
                                 int e);
__m128d _mm_mask3_fmadd_round_sd(__m128d a, __m128d b, __m128d c, __mmask8 d,
                                 int e);
__m128d _mm_fmsub_round_sd(__m128d a, __m128d b, __m128d c, int d);
__m128d _mm_mask_fmsub_round_sd(__m128d a, __mmask8 b, __m128d c, __m128d d,
                                int e);
__m128d _mm_maskz_fmsub_round_sd(__mmask8 a, __m128d b, __m128d c, __m128d d,
                                 int e);
__m128d _mm_mask3_fmsub_round_sd(__m128d a, __m128d b, __m128d c, __mmask8 d,
                                 int e);
__m128d _mm_fnmadd_round_sd(__m128d a, __m128d b, __m128d c, int d);
__m128d _mm_mask_fnmadd_round_sd(__m128d a, __mmask8 b, __m128d c, __m128d d,
                                 int e);
__m128d _mm_maskz_fnmadd_round_sd(__mmask8 a, __m128d b, __m128d c, __m128d d,
                                  int e);
__m128d _mm_mask3_fnmadd_round_sd(__m128d a, __m128d b, __m128d c, __mmask8 d,
                                  int e);
__m128d _mm_fnmsub_round_sd(__m128d a, __m128d b, __m128d c, int d);
__m128d _mm_mask_fnmsub_round_sd(__m128d a, __mmask8 b, __m128d c, __m128d d,
                                 int e);
__m128d _mm_maskz_fnmsub_round_sd(__mmask8 a, __m128d b, __m128d c, __m128d d,
                                  int e);
__m128d _mm_mask3_fnmsub_round_sd(__m128d a, __m128d b, __m128d c, __mmask8 d,
                                  int e);
__m512d _mm512_permutex_pd(__m512d a, int b);
__m512d _mm512_mask_permutex_pd(__m512d a, __mmask8 b, __m512d c, int d);
__m512d _mm512_maskz_permutex_pd(__mmask8 a, __m512d b, int c);
__m512i _mm512_permutex_epi64(__m512i a, int b);
__m512i _mm512_mask_permutex_epi64(__m512i a, __mmask8 b, __m512i c, int d);
__m512i _mm512_maskz_permutex_epi64(__mmask8 a, __m512i b, int c);
__mmask16 _kshiftli_mask16(__mmask16 a, unsigned int b);
__mmask16 _kshiftri_mask16(__mmask16 a, unsigned int b);
__mmask8 _mm_cmp_round_ss_mask(__m128 a, __m128 b, int c, int d);
__mmask8 _mm_mask_cmp_round_ss_mask(__mmask8 a, __m128 b, __m128 c, int d,
                                    int e);
__mmask8 _mm_cmp_ss_mask(__m128 a, __m128 b, int c);
__mmask8 _mm_mask_cmp_ss_mask(__mmask8 a, __m128 b, __m128 c, int d);
__mmask8 _mm_cmp_round_sd_mask(__m128d a, __m128d b, int c, int d);
__mmask8 _mm_mask_cmp_round_sd_mask(__mmask8 a, __m128d b, __m128d c, int d,
                                    int e);
__mmask8 _mm_cmp_sd_mask(__m128d a, __m128d b, int c);
__mmask8 _mm_mask_cmp_sd_mask(__mmask8 a, __m128d b, __m128d c, int d);
__m512i _mm512_shuffle_epi32(__m512i a, int b);
__m512i _mm512_mask_shuffle_epi32(__m512i a, __mmask16 b, __m512i c, int d);
__m512i _mm512_maskz_shuffle_epi32(__mmask16 a, __m512i b, int c);
__m512d _mm512_cvt_roundps_pd(__m256 a, int b);
__m512d _mm512_mask_cvt_roundps_pd(__m512d a, __mmask8 b, __m256 c, int d);
__m512d _mm512_maskz_cvt_roundps_pd(__mmask8 a, __m256 b, int c);
__m128 _mm_cvt_roundsd_ss(__m128 a, __m128d b, int c);
__m128 _mm_mask_cvt_roundsd_ss(__m128 a, __mmask8 b, __m128 c, __m128d d,
                               int e);
__m128 _mm_maskz_cvt_roundsd_ss(__mmask8 a, __m128 b, __m128d c, int d);
__m128d _mm_cvt_roundi64_sd(__m128d a, long long b, int c);
__m128d _mm_cvt_roundsi64_sd(__m128d a, long long b, int c);
__m128 _mm_cvt_roundsi32_ss(__m128 a, int b, int c);
__m128 _mm_cvt_roundi32_ss(__m128 a, int b, int c);
__m128 _mm_cvt_roundsi64_ss(__m128 a, long long b, int c);
__m128 _mm_cvt_roundi64_ss(__m128 a, long long b, int c);
__m128d _mm_cvt_roundss_sd(__m128d a, __m128 b, int c);
__m128d _mm_mask_cvt_roundss_sd(__m128d a, __mmask8 b, __m128d c, __m128 d,
                                int e);
__m128d _mm_maskz_cvt_roundss_sd(__mmask8 a, __m128d b, __m128 c, int d);
__m128d _mm_cvt_roundu64_sd(__m128d a, unsigned long long b, int c);
__m128 _mm_cvt_roundu32_ss(__m128 a, unsigned int b, int c);
__m128 _mm_cvt_roundu64_ss(__m128 a, unsigned long long b, int c);

# 1449 "avx512fintrin.h"
static inline __m512 _mm512_floor_ps(__m512 a) {
  return _mm512_roundscale_ps(a, 1);
}

static inline __m512 _mm512_mask_floor_ps(__m512 other, __mmask16 mask,
                                          __m512 a) {
  return _mm512_mask_roundscale_ps(other, mask, a, 1);
}

static inline __m512d _mm512_floor_pd(__m512d a) {
  return _mm512_roundscale_pd(a, 1);
}

static inline __m512d _mm512_mask_floor_pd(__m512d other, __mmask8 mask,
                                           __m512d a) {
  return _mm512_mask_roundscale_pd(other, mask, a, 1);
}

static inline __m512 _mm512_mask_ceil_ps(__m512 other, __mmask16 mask,
                                         __m512 a) {
  return _mm512_mask_roundscale_ps(other, mask, a, 2);
}

static inline __m512 _mm512_ceil_ps(__m512 a) {
  return _mm512_roundscale_ps(a, 2);
}

static inline __m512d _mm512_ceil_pd(__m512d a) {
  return _mm512_roundscale_pd(a, 2);
}

static inline __m512d _mm512_mask_ceil_pd(__m512d other, __mmask8 mask,
                                          __m512d a) {
  return _mm512_mask_roundscale_pd(other, mask, a, 2);
}

static inline __m512i _mm512_loadu_si512(const void *p) {
  __m512i value;
  __builtin_memcpy(&value, p, sizeof value);
  return value;
}

static inline __m512i _mm512_loadu_epi32(const void *p) {
  __m512i value;
  __builtin_memcpy(&value, p, sizeof value);
  return value;
}

static inline __m512i _mm512_mask_loadu_epi32(__m512i other, __mmask16 mask,
                                              const void *p) {
  __v16si result = (__v16si)other;
  for (int i = 0; i < 16; ++i) {
    if (mask >> i & 1) {
      int lane;
      __builtin_memcpy(&lane, (const char *)p + i * sizeof lane, sizeof lane);
      result[i] = lane;
    }
  }
  return (__m512i)result;
}

static inline __m512i _mm512_loadu_epi64(const void *p) {
  __m512i value;
  __builtin_memcpy(&value, p, sizeof value);
  return value;
}

static inline __m512i _mm512_mask_loadu_epi64(__m512i other, __mmask8 mask,
                                              const void *p) {
  __v8di result = (__v8di)other;
  for (int i = 0; i < 8; ++i) {
    if (mask >> i & 1) {
      long long lane;
      __builtin_memcpy(&lane, (const char *)p + i * sizeof lane, sizeof lane);
      result[i] = lane;
    }
  }
  return (__m512i)result;
}

static inline __m512 _mm512_mask_loadu_ps(__m512 other, __mmask16 mask,
                                          const void *p) {
  __v16sf result = (__v16sf)other;
  for (int i = 0; i < 16; ++i) {
    if (mask >> i & 1) {
      float lane;
      __builtin_memcpy(&lane, (const char *)p + i * sizeof lane, sizeof lane);
      result[i] = lane;
    }
  }
  return (__m512)result;
}

static inline __m512d _mm512_mask_loadu_pd(__m512d other, __mmask8 mask,
                                           const void *p) {
  __v8df result = (__v8df)other;
  for (int i = 0; i < 8; ++i) {
    if (mask >> i & 1) {
      double lane;
      __builtin_memcpy(&lane, (const char *)p + i * sizeof lane, sizeof lane);
      result[i] = lane;
    }
  }
  return (__m512d)result;
}

static inline __m512d _mm512_loadu_pd(const void *p) {
  __m512d value;
  __builtin_memcpy(&value, p, sizeof value);
  return value;
}

static inline __m512 _mm512_loadu_ps(const void *p) {
  __m512 value;
  __builtin_memcpy(&value, p, sizeof value);
  return value;
}

static inline __m512 _mm512_load_ps(const void *p) {
  __m512 value;
  __builtin_memcpy(&value, p, sizeof value);
  return value;
}

static inline __m512 _mm512_mask_load_ps(__m512 other, __mmask16 mask,
                                         const void *p) {
  __v16sf result = (__v16sf)other;
  for (int i = 0; i < 16; ++i) {
    if (mask >> i & 1) {
      float lane;
      __builtin_memcpy(&lane, (const char *)p + i * sizeof lane, sizeof lane);
      result[i] = lane;
    }
  }
  return (__m512)result;
}

static inline __m512d _mm512_load_pd(const void *p) {
  __m512d value;
  __builtin_memcpy(&value, p, sizeof value);
  return value;
}

static inline __m512d _mm512_mask_load_pd(__m512d other, __mmask8 mask,
                                          const void *p) {
  __v8df result = (__v8df)other;
  for (int i = 0; i < 8; ++i) {
    if (mask >> i & 1) {
      double lane;
      __builtin_memcpy(&lane, (const char *)p + i * sizeof lane, sizeof lane);
      result[i] = lane;
    }
  }
  return (__m512d)result;
}

static inline __m512i _mm512_load_si512(const void *p) {
  __m512i value;
  __builtin_memcpy(&value, p, sizeof value);
  return value;
}

static inline __m512i _mm512_load_epi32(const void *p) {
  __m512i value;
  __builtin_memcpy(&value, p, sizeof value);
  return value;
}

static inline __m512i _mm512_load_epi64(const void *p) {
  __m512i value;
  __builtin_memcpy(&value, p, sizeof value);
  return value;
}

static inline void _mm512_storeu_epi64(void *p, __m512i value) {
  __builtin_memcpy(p, &value, sizeof value);
}

static inline void _mm512_mask_storeu_epi64(void *p, __mmask8 mask,
                                            __m512i value) {
  __v8di lanes = (__v8di)value;
  for (int i = 0; i < 8; ++i) {
    if (mask >> i & 1) {
      long long lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm512_storeu_si512(void *p, __m512i value) {
  __builtin_memcpy(p, &value, sizeof value);
}

static inline void _mm512_storeu_epi32(void *p, __m512i value) {
  __builtin_memcpy(p, &value, sizeof value);
}

static inline void _mm512_mask_storeu_epi32(void *p, __mmask16 mask,
                                            __m512i value) {
  __v16si lanes = (__v16si)value;
  for (int i = 0; i < 16; ++i) {
    if (mask >> i & 1) {
      int lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm512_mask_storeu_pd(void *p, __mmask8 mask,
                                         __m512d value) {
  __v8df lanes = (__v8df)value;
  for (int i = 0; i < 8; ++i) {
    if (mask >> i & 1) {
      double lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm512_storeu_pd(void *p, __m512d value) {
  __builtin_memcpy(p, &value, sizeof value);
}

static inline void _mm512_mask_storeu_ps(void *p, __mmask16 mask,
                                         __m512 value) {
  __v16sf lanes = (__v16sf)value;
  for (int i = 0; i < 16; ++i) {
    if (mask >> i & 1) {
      float lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm512_storeu_ps(void *p, __m512 value) {
  __builtin_memcpy(p, &value, sizeof value);
}

static inline void _mm512_mask_store_pd(void *p, __mmask8 mask, __m512d value) {
  __v8df lanes = (__v8df)value;
  for (int i = 0; i < 8; ++i) {
    if (mask >> i & 1) {
      double lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm512_store_pd(void *p, __m512d value) {
  __builtin_memcpy(p, &value, sizeof value);
}

static inline void _mm512_mask_store_ps(void *p, __mmask16 mask, __m512 value) {
  __v16sf lanes = (__v16sf)value;
  for (int i = 0; i < 16; ++i) {
    if (mask >> i & 1) {
      float lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm512_store_ps(void *p, __m512 value) {
  __builtin_memcpy(p, &value, sizeof value);
}

static inline void _mm512_store_si512(void *p, __m512i value) {
  __builtin_memcpy(p, &value, sizeof value);
}

static inline void _mm512_store_epi32(void *p, __m512i value) {
  __builtin_memcpy(p, &value, sizeof value);
}

static inline void _mm512_store_epi64(void *p, __m512i value) {
  __builtin_memcpy(p, &value, sizeof value);
}

static inline __m512i _mm512_mask_load_epi32(__m512i other, __mmask16 mask,
                                             const void *p) {
  __v16si result = (__v16si)other;
  for (int i = 0; i < 16; ++i) {
    if (mask >> i & 1) {
      int lane;
      __builtin_memcpy(&lane, (const char *)p + i * sizeof lane, sizeof lane);
      result[i] = lane;
    }
  }
  return (__m512i)result;
}

static inline void _mm512_mask_store_epi32(void *p, __mmask16 mask,
                                           __m512i value) {
  __v16si lanes = (__v16si)value;
  for (int i = 0; i < 16; ++i) {
    if (mask >> i & 1) {
      int lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline __m512i _mm512_mask_load_epi64(__m512i other, __mmask8 mask,
                                             const void *p) {
  __v8di result = (__v8di)other;
  for (int i = 0; i < 8; ++i) {
    if (mask >> i & 1) {
      long long lane;
      __builtin_memcpy(&lane, (const char *)p + i * sizeof lane, sizeof lane);
      result[i] = lane;
    }
  }
  return (__m512i)result;
}

static inline void _mm512_mask_store_epi64(void *p, __mmask8 mask,
                                           __m512i value) {
  __v8di lanes = (__v8di)value;
  for (int i = 0; i < 8; ++i) {
    if (mask >> i & 1) {
      long long lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm512_mask_cvtsepi32_storeu_epi8(void *p, __mmask16 mask,
                                                     __m512i value) {
  __v16qi lanes = (__v16qi)_mm512_cvtsepi32_epi8(value);
  for (int i = 0; i < 16; ++i) {
    if (mask >> i & 1) {
      char lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm512_mask_cvtsepi32_storeu_epi16(void *p, __mmask16 mask,
                                                      __m512i value) {
  __v16hi lanes = (__v16hi)_mm512_cvtsepi32_epi16(value);
  for (int i = 0; i < 16; ++i) {
    if (mask >> i & 1) {
      short lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm512_mask_cvtsepi64_storeu_epi8(void *p, __mmask8 mask,
                                                     __m512i value) {
  __v16qi lanes = (__v16qi)_mm512_cvtsepi64_epi8(value);
  for (int i = 0; i < 8; ++i) {
    if (mask >> i & 1) {
      char lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm512_mask_cvtsepi64_storeu_epi32(void *p, __mmask8 mask,
                                                      __m512i value) {
  __v8si lanes = (__v8si)_mm512_cvtsepi64_epi32(value);
  for (int i = 0; i < 8; ++i) {
    if (mask >> i & 1) {
      int lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm512_mask_cvtsepi64_storeu_epi16(void *p, __mmask8 mask,
                                                      __m512i value) {
  __v8hi lanes = (__v8hi)_mm512_cvtsepi64_epi16(value);
  for (int i = 0; i < 8; ++i) {
    if (mask >> i & 1) {
      short lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm512_mask_cvtusepi32_storeu_epi8(void *p, __mmask16 mask,
                                                      __m512i value) {
  __v16qi lanes = (__v16qi)_mm512_cvtusepi32_epi8(value);
  for (int i = 0; i < 16; ++i) {
    if (mask >> i & 1) {
      char lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm512_mask_cvtusepi32_storeu_epi16(void *p, __mmask16 mask,
                                                       __m512i value) {
  __v16hi lanes = (__v16hi)_mm512_cvtusepi32_epi16(value);
  for (int i = 0; i < 16; ++i) {
    if (mask >> i & 1) {
      short lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm512_mask_cvtusepi64_storeu_epi8(void *p, __mmask8 mask,
                                                      __m512i value) {
  __v16qi lanes = (__v16qi)_mm512_cvtusepi64_epi8(value);
  for (int i = 0; i < 8; ++i) {
    if (mask >> i & 1) {
      char lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm512_mask_cvtusepi64_storeu_epi32(void *p, __mmask8 mask,
                                                       __m512i value) {
  __v8si lanes = (__v8si)_mm512_cvtusepi64_epi32(value);
  for (int i = 0; i < 8; ++i) {
    if (mask >> i & 1) {
      int lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm512_mask_cvtusepi64_storeu_epi16(void *p, __mmask8 mask,
                                                       __m512i value) {
  __v8hi lanes = (__v8hi)_mm512_cvtusepi64_epi16(value);
  for (int i = 0; i < 8; ++i) {
    if (mask >> i & 1) {
      short lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm512_mask_cvtepi32_storeu_epi8(void *p, __mmask16 mask,
                                                    __m512i value) {
  __v16qi lanes = (__v16qi)_mm512_cvtepi32_epi8(value);
  for (int i = 0; i < 16; ++i) {
    if (mask >> i & 1) {
      char lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm512_mask_cvtepi32_storeu_epi16(void *p, __mmask16 mask,
                                                     __m512i value) {
  __v16hi lanes = (__v16hi)_mm512_cvtepi32_epi16(value);
  for (int i = 0; i < 16; ++i) {
    if (mask >> i & 1) {
      short lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm512_mask_cvtepi64_storeu_epi8(void *p, __mmask8 mask,
                                                    __m512i value) {
  __v16qi lanes = (__v16qi)_mm512_cvtepi64_epi8(value);
  for (int i = 0; i < 8; ++i) {
    if (mask >> i & 1) {
      char lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm512_mask_cvtepi64_storeu_epi32(void *p, __mmask8 mask,
                                                     __m512i value) {
  __v8si lanes = (__v8si)_mm512_cvtepi64_epi32(value);
  for (int i = 0; i < 8; ++i) {
    if (mask >> i & 1) {
      int lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm512_mask_cvtepi64_storeu_epi16(void *p, __mmask8 mask,
                                                     __m512i value) {
  __v8hi lanes = (__v8hi)_mm512_cvtepi64_epi16(value);
  for (int i = 0; i < 8; ++i) {
    if (mask >> i & 1) {
      short lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline unsigned char _kortest_mask16_u8(__mmask16 a, __mmask16 b,
                                               unsigned char *ones) {
  __mmask16 any = a | b;
  *ones = any == (__mmask16)-1;
  return any == 0;
}

static inline __mmask16 _load_mask16(__mmask16 *p) { return *p; }

static inline void _store_mask16(__mmask16 *p, __mmask16 mask) { *p = mask; }

static inline void _mm512_stream_si512(void *p, __m512i value) {
  __builtin_memcpy(p, &value, sizeof value);
}

static inline __m512i _mm512_stream_load_si512(const void *p) {
  __m512i value;
  __builtin_memcpy(&value, p, sizeof value);
  return value;
}

static inline void _mm512_stream_pd(void *p, __m512d value) {
  __builtin_memcpy(p, &value, sizeof value);
}

static inline void _mm512_stream_ps(void *p, __m512 value) {
  __builtin_memcpy(p, &value, sizeof value);
}

static inline void _mm_mask_store_ss(void *p, __mmask8 mask, __m128 value) {
  if (mask & 1) {
    float low = ((__v4sf)value)[0];
    __builtin_memcpy(p, &low, sizeof low);
  }
}

static inline void _mm_mask_store_sd(void *p, __mmask8 mask, __m128d value) {
  if (mask & 1) {
    double low = ((__v2df)value)[0];
    __builtin_memcpy(p, &low, sizeof low);
  }
}

static inline __m128 _mm_mask_load_ss(__m128 other, __mmask8 mask,
                                      const void *p) {
  __v4sf result = {((__v4sf)other)[0]};
  if (mask & 1) {
    float low;
    __builtin_memcpy(&low, p, sizeof low);
    result[0] = low;
  }
  return (__m128)result;
}

static inline __m128d _mm_mask_load_sd(__m128d other, __mmask8 mask,
                                       const void *p) {
  __v2df result = {((__v2df)other)[0]};
  if (mask & 1) {
    double low;
    __builtin_memcpy(&low, p, sizeof low);
    result[0] = low;
  }
  return (__m128d)result;
}

static inline __m512d _mm512_mask_expandloadu_pd(__m512d other, __mmask8 mask,
                                                 const void *p) {
  __v8df result = (__v8df)other;
  int next = 0;
  for (int i = 0; i < 8; ++i) {
    if (mask >> i & 1) {
      double lane;
      __builtin_memcpy(&lane, (const char *)p + next++ * sizeof lane,
                       sizeof lane);
      result[i] = lane;
    }
  }
  return (__m512d)result;
}

static inline __m512i
_mm512_mask_expandloadu_epi64(__m512i other, __mmask8 mask, const void *p) {
  __v8di result = (__v8di)other;
  int next = 0;
  for (int i = 0; i < 8; ++i) {
    if (mask >> i & 1) {
      long long lane;
      __builtin_memcpy(&lane, (const char *)p + next++ * sizeof lane,
                       sizeof lane);
      result[i] = lane;
    }
  }
  return (__m512i)result;
}

static inline __m512 _mm512_mask_expandloadu_ps(__m512 other, __mmask16 mask,
                                                const void *p) {
  __v16sf result = (__v16sf)other;
  int next = 0;
  for (int i = 0; i < 16; ++i) {
    if (mask >> i & 1) {
      float lane;
      __builtin_memcpy(&lane, (const char *)p + next++ * sizeof lane,
                       sizeof lane);
      result[i] = lane;
    }
  }
  return (__m512)result;
}

static inline __m512i
_mm512_mask_expandloadu_epi32(__m512i other, __mmask16 mask, const void *p) {
  __v16si result = (__v16si)other;
  int next = 0;
  for (int i = 0; i < 16; ++i) {
    if (mask >> i & 1) {
      int lane;
      __builtin_memcpy(&lane, (const char *)p + next++ * sizeof lane,
                       sizeof lane);
      result[i] = lane;
    }
  }
  return (__m512i)result;
}

static inline void _mm512_mask_compressstoreu_pd(void *p, __mmask8 mask,
                                                 __m512d value) {
  __v8df lanes = (__v8df)value;
  int next = 0;
  for (int i = 0; i < 8; ++i) {
    if (mask >> i & 1) {
      double lane = lanes[i];
      __builtin_memcpy((char *)p + next++ * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm512_mask_compressstoreu_epi64(void *p, __mmask8 mask,
                                                    __m512i value) {
  __v8di lanes = (__v8di)value;
  int next = 0;
  for (int i = 0; i < 8; ++i) {
    if (mask >> i & 1) {
      long long lane = lanes[i];
      __builtin_memcpy((char *)p + next++ * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm512_mask_compressstoreu_ps(void *p, __mmask16 mask,
                                                 __m512 value) {
  __v16sf lanes = (__v16sf)value;
  int next = 0;
  for (int i = 0; i < 16; ++i) {
    if (mask >> i & 1) {
      float lane = lanes[i];
      __builtin_memcpy((char *)p + next++ * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm512_mask_compressstoreu_epi32(void *p, __mmask16 mask,
                                                    __m512i value) {
  __v16si lanes = (__v16si)value;
  int next = 0;
  for (int i = 0; i < 16; ++i) {
    if (mask >> i & 1) {
      int lane = lanes[i];
      __builtin_memcpy((char *)p + next++ * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline __m256 _mm512_i64gather_ps(__m512i index, const void *p,
                                         int scale) {
  __v8sf result = {0};
  __v8di indices = (__v8di)index;
  for (int i = 0; i < 8; ++i) {
    float lane;
    __builtin_memcpy(&lane, (const char *)p + (long long)indices[i] * scale,
                     sizeof lane);
    result[i] = lane;
  }
  return (__m256)result;
}

static inline __m256 _mm512_mask_i64gather_ps(__m256 other, __mmask8 mask,
                                              __m512i index, const void *p,
                                              int scale) {
  __v8sf result = {0}, others = (__v8sf)other;
  __v8di indices = (__v8di)index;
  for (int i = 0; i < 8; ++i) {
    float lane = others[i];
    if (mask >> i & 1) {
      __builtin_memcpy(&lane, (const char *)p + (long long)indices[i] * scale,
                       sizeof lane);
    }
    result[i] = lane;
  }
  return (__m256)result;
}

static inline __m256i _mm512_i64gather_epi32(__m512i index, const void *p,
                                             int scale) {
  __v8si result = {0};
  __v8di indices = (__v8di)index;
  for (int i = 0; i < 8; ++i) {
    int lane;
    __builtin_memcpy(&lane, (const char *)p + (long long)indices[i] * scale,
                     sizeof lane);
    result[i] = lane;
  }
  return (__m256i)result;
}

static inline __m256i _mm512_mask_i64gather_epi32(__m256i other, __mmask8 mask,
                                                  __m512i index, const void *p,
                                                  int scale) {
  __v8si result = {0}, others = (__v8si)other;
  __v8di indices = (__v8di)index;
  for (int i = 0; i < 8; ++i) {
    int lane = others[i];
    if (mask >> i & 1) {
      __builtin_memcpy(&lane, (const char *)p + (long long)indices[i] * scale,
                       sizeof lane);
    }
    result[i] = lane;
  }
  return (__m256i)result;
}

static inline __m512d _mm512_i64gather_pd(__m512i index, const void *p,
                                          int scale) {
  __v8df result = {0};
  __v8di indices = (__v8di)index;
  for (int i = 0; i < 8; ++i) {
    double lane;
    __builtin_memcpy(&lane, (const char *)p + (long long)indices[i] * scale,
                     sizeof lane);
    result[i] = lane;
  }
  return (__m512d)result;
}

static inline __m512d _mm512_mask_i64gather_pd(__m512d other, __mmask8 mask,
                                               __m512i index, const void *p,
                                               int scale) {
  __v8df result = {0}, others = (__v8df)other;
  __v8di indices = (__v8di)index;
  for (int i = 0; i < 8; ++i) {
    double lane = others[i];
    if (mask >> i & 1) {
      __builtin_memcpy(&lane, (const char *)p + (long long)indices[i] * scale,
                       sizeof lane);
    }
    result[i] = lane;
  }
  return (__m512d)result;
}

static inline __m512i _mm512_i64gather_epi64(__m512i index, const void *p,
                                             int scale) {
  __v8di result = {0};
  __v8di indices = (__v8di)index;
  for (int i = 0; i < 8; ++i) {
    long long lane;
    __builtin_memcpy(&lane, (const char *)p + (long long)indices[i] * scale,
                     sizeof lane);
    result[i] = lane;
  }
  return (__m512i)result;
}

static inline __m512i _mm512_mask_i64gather_epi64(__m512i other, __mmask8 mask,
                                                  __m512i index, const void *p,
                                                  int scale) {
  __v8di result = {0}, others = (__v8di)other;
  __v8di indices = (__v8di)index;
  for (int i = 0; i < 8; ++i) {
    long long lane = others[i];
    if (mask >> i & 1) {
      __builtin_memcpy(&lane, (const char *)p + (long long)indices[i] * scale,
                       sizeof lane);
    }
    result[i] = lane;
  }
  return (__m512i)result;
}

static inline __m512 _mm512_i32gather_ps(__m512i index, const void *p,
                                         int scale) {
  __v16sf result = {0};
  __v16si indices = (__v16si)index;
  for (int i = 0; i < 16; ++i) {
    float lane;
    __builtin_memcpy(&lane, (const char *)p + (long long)indices[i] * scale,
                     sizeof lane);
    result[i] = lane;
  }
  return (__m512)result;
}

static inline __m512 _mm512_mask_i32gather_ps(__m512 other, __mmask16 mask,
                                              __m512i index, const void *p,
                                              int scale) {
  __v16sf result = {0}, others = (__v16sf)other;
  __v16si indices = (__v16si)index;
  for (int i = 0; i < 16; ++i) {
    float lane = others[i];
    if (mask >> i & 1) {
      __builtin_memcpy(&lane, (const char *)p + (long long)indices[i] * scale,
                       sizeof lane);
    }
    result[i] = lane;
  }
  return (__m512)result;
}

static inline __m512i _mm512_i32gather_epi32(__m512i index, const void *p,
                                             int scale) {
  __v16si result = {0};
  __v16si indices = (__v16si)index;
  for (int i = 0; i < 16; ++i) {
    int lane;
    __builtin_memcpy(&lane, (const char *)p + (long long)indices[i] * scale,
                     sizeof lane);
    result[i] = lane;
  }
  return (__m512i)result;
}

static inline __m512i _mm512_mask_i32gather_epi32(__m512i other, __mmask16 mask,
                                                  __m512i index, const void *p,
                                                  int scale) {
  __v16si result = {0}, others = (__v16si)other;
  __v16si indices = (__v16si)index;
  for (int i = 0; i < 16; ++i) {
    int lane = others[i];
    if (mask >> i & 1) {
      __builtin_memcpy(&lane, (const char *)p + (long long)indices[i] * scale,
                       sizeof lane);
    }
    result[i] = lane;
  }
  return (__m512i)result;
}

static inline __m512d _mm512_i32gather_pd(__m256i index, const void *p,
                                          int scale) {
  __v8df result = {0};
  __v8si indices = (__v8si)index;
  for (int i = 0; i < 8; ++i) {
    double lane;
    __builtin_memcpy(&lane, (const char *)p + (long long)indices[i] * scale,
                     sizeof lane);
    result[i] = lane;
  }
  return (__m512d)result;
}

static inline __m512d _mm512_mask_i32gather_pd(__m512d other, __mmask8 mask,
                                               __m256i index, const void *p,
                                               int scale) {
  __v8df result = {0}, others = (__v8df)other;
  __v8si indices = (__v8si)index;
  for (int i = 0; i < 8; ++i) {
    double lane = others[i];
    if (mask >> i & 1) {
      __builtin_memcpy(&lane, (const char *)p + (long long)indices[i] * scale,
                       sizeof lane);
    }
    result[i] = lane;
  }
  return (__m512d)result;
}

static inline __m512i _mm512_i32gather_epi64(__m256i index, const void *p,
                                             int scale) {
  __v8di result = {0};
  __v8si indices = (__v8si)index;
  for (int i = 0; i < 8; ++i) {
    long long lane;
    __builtin_memcpy(&lane, (const char *)p + (long long)indices[i] * scale,
                     sizeof lane);
    result[i] = lane;
  }
  return (__m512i)result;
}

static inline __m512i _mm512_mask_i32gather_epi64(__m512i other, __mmask8 mask,
                                                  __m256i index, const void *p,
                                                  int scale) {
  __v8di result = {0}, others = (__v8di)other;
  __v8si indices = (__v8si)index;
  for (int i = 0; i < 8; ++i) {
    long long lane = others[i];
    if (mask >> i & 1) {
      __builtin_memcpy(&lane, (const char *)p + (long long)indices[i] * scale,
                       sizeof lane);
    }
    result[i] = lane;
  }
  return (__m512i)result;
}

static inline void _mm512_i64scatter_ps(void *p, __m512i index, __m256 value,
                                        int scale) {
  __v8sf lanes = (__v8sf)value;
  __v8di indices = (__v8di)index;
  for (int i = 0; i < 8; ++i) {
    float lane = lanes[i];
    __builtin_memcpy((char *)p + (long long)indices[i] * scale, &lane,
                     sizeof lane);
  }
}

static inline void _mm512_mask_i64scatter_ps(void *p, __mmask8 mask,
                                             __m512i index, __m256 value,
                                             int scale) {
  __v8sf lanes = (__v8sf)value;
  __v8di indices = (__v8di)index;
  for (int i = 0; i < 8; ++i) {
    if (mask >> i & 1) {
      float lane = lanes[i];
      __builtin_memcpy((char *)p + (long long)indices[i] * scale, &lane,
                       sizeof lane);
    }
  }
}

static inline void _mm512_i64scatter_epi32(void *p, __m512i index,
                                           __m256i value, int scale) {
  __v8si lanes = (__v8si)value;
  __v8di indices = (__v8di)index;
  for (int i = 0; i < 8; ++i) {
    int lane = lanes[i];
    __builtin_memcpy((char *)p + (long long)indices[i] * scale, &lane,
                     sizeof lane);
  }
}

static inline void _mm512_mask_i64scatter_epi32(void *p, __mmask8 mask,
                                                __m512i index, __m256i value,
                                                int scale) {
  __v8si lanes = (__v8si)value;
  __v8di indices = (__v8di)index;
  for (int i = 0; i < 8; ++i) {
    if (mask >> i & 1) {
      int lane = lanes[i];
      __builtin_memcpy((char *)p + (long long)indices[i] * scale, &lane,
                       sizeof lane);
    }
  }
}

static inline void _mm512_i64scatter_pd(void *p, __m512i index, __m512d value,
                                        int scale) {
  __v8df lanes = (__v8df)value;
  __v8di indices = (__v8di)index;
  for (int i = 0; i < 8; ++i) {
    double lane = lanes[i];
    __builtin_memcpy((char *)p + (long long)indices[i] * scale, &lane,
                     sizeof lane);
  }
}

static inline void _mm512_mask_i64scatter_pd(void *p, __mmask8 mask,
                                             __m512i index, __m512d value,
                                             int scale) {
  __v8df lanes = (__v8df)value;
  __v8di indices = (__v8di)index;
  for (int i = 0; i < 8; ++i) {
    if (mask >> i & 1) {
      double lane = lanes[i];
      __builtin_memcpy((char *)p + (long long)indices[i] * scale, &lane,
                       sizeof lane);
    }
  }
}

static inline void _mm512_i64scatter_epi64(void *p, __m512i index,
                                           __m512i value, int scale) {
  __v8di lanes = (__v8di)value;
  __v8di indices = (__v8di)index;
  for (int i = 0; i < 8; ++i) {
    long long lane = lanes[i];
    __builtin_memcpy((char *)p + (long long)indices[i] * scale, &lane,
                     sizeof lane);
  }
}

static inline void _mm512_mask_i64scatter_epi64(void *p, __mmask8 mask,
                                                __m512i index, __m512i value,
                                                int scale) {
  __v8di lanes = (__v8di)value;
  __v8di indices = (__v8di)index;
  for (int i = 0; i < 8; ++i) {
    if (mask >> i & 1) {
      long long lane = lanes[i];
      __builtin_memcpy((char *)p + (long long)indices[i] * scale, &lane,
                       sizeof lane);
    }
  }
}

static inline void _mm512_i32scatter_ps(void *p, __m512i index, __m512 value,
                                        int scale) {
  __v16sf lanes = (__v16sf)value;
  __v16si indices = (__v16si)index;
  for (int i = 0; i < 16; ++i) {
    float lane = lanes[i];
    __builtin_memcpy((char *)p + (long long)indices[i] * scale, &lane,
                     sizeof lane);
  }
}

static inline void _mm512_mask_i32scatter_ps(void *p, __mmask16 mask,
                                             __m512i index, __m512 value,
                                             int scale) {
  __v16sf lanes = (__v16sf)value;
  __v16si indices = (__v16si)index;
  for (int i = 0; i < 16; ++i) {
    if (mask >> i & 1) {
      float lane = lanes[i];
      __builtin_memcpy((char *)p + (long long)indices[i] * scale, &lane,
                       sizeof lane);
    }
  }
}

static inline void _mm512_i32scatter_epi32(void *p, __m512i index,
                                           __m512i value, int scale) {
  __v16si lanes = (__v16si)value;
  __v16si indices = (__v16si)index;
  for (int i = 0; i < 16; ++i) {
    int lane = lanes[i];
    __builtin_memcpy((char *)p + (long long)indices[i] * scale, &lane,
                     sizeof lane);
  }
}

static inline void _mm512_mask_i32scatter_epi32(void *p, __mmask16 mask,
                                                __m512i index, __m512i value,
                                                int scale) {
  __v16si lanes = (__v16si)value;
  __v16si indices = (__v16si)index;
  for (int i = 0; i < 16; ++i) {
    if (mask >> i & 1) {
      int lane = lanes[i];
      __builtin_memcpy((char *)p + (long long)indices[i] * scale, &lane,
                       sizeof lane);
    }
  }
}

static inline void _mm512_i32scatter_pd(void *p, __m256i index, __m512d value,
                                        int scale) {
  __v8df lanes = (__v8df)value;
  __v8si indices = (__v8si)index;
  for (int i = 0; i < 8; ++i) {
    double lane = lanes[i];
    __builtin_memcpy((char *)p + (long long)indices[i] * scale, &lane,
                     sizeof lane);
  }
}

static inline void _mm512_mask_i32scatter_pd(void *p, __mmask8 mask,
                                             __m256i index, __m512d value,
                                             int scale) {
  __v8df lanes = (__v8df)value;
  __v8si indices = (__v8si)index;
  for (int i = 0; i < 8; ++i) {
    if (mask >> i & 1) {
      double lane = lanes[i];
      __builtin_memcpy((char *)p + (long long)indices[i] * scale, &lane,
                       sizeof lane);
    }
  }
}

static inline void _mm512_i32scatter_epi64(void *p, __m256i index,
                                           __m512i value, int scale) {
  __v8di lanes = (__v8di)value;
  __v8si indices = (__v8si)index;
  for (int i = 0; i < 8; ++i) {
    long long lane = lanes[i];
    __builtin_memcpy((char *)p + (long long)indices[i] * scale, &lane,
                     sizeof lane);
  }
}

static inline void _mm512_mask_i32scatter_epi64(void *p, __mmask8 mask,
                                                __m256i index, __m512i value,
                                                int scale) {
  __v8di lanes = (__v8di)value;
  __v8si indices = (__v8si)index;
  for (int i = 0; i < 8; ++i) {
    if (mask >> i & 1) {
      long long lane = lanes[i];
      __builtin_memcpy((char *)p + (long long)indices[i] * scale, &lane,
                       sizeof lane);
    }
  }
}

static inline __m512d _mm512_i32logather_pd(__m512i index, const void *p,
                                            int scale) {
  __v8df result = {0};
  __v16si indices = (__v16si)index;
  for (int i = 0; i < 8; ++i) {
    double lane;
    __builtin_memcpy(&lane, (const char *)p + (long long)indices[i] * scale,
                     sizeof lane);
    result[i] = lane;
  }
  return (__m512d)result;
}

static inline __m512d _mm512_mask_i32logather_pd(__m512d other, __mmask8 mask,
                                                 __m512i index, const void *p,
                                                 int scale) {
  __v8df result = {0}, others = (__v8df)other;
  __v16si indices = (__v16si)index;
  for (int i = 0; i < 8; ++i) {
    double lane = others[i];
    if (mask >> i & 1) {
      __builtin_memcpy(&lane, (const char *)p + (long long)indices[i] * scale,
                       sizeof lane);
    }
    result[i] = lane;
  }
  return (__m512d)result;
}

static inline __m512i _mm512_i32logather_epi64(__m512i index, const void *p,
                                               int scale) {
  __v8di result = {0};
  __v16si indices = (__v16si)index;
  for (int i = 0; i < 8; ++i) {
    long long lane;
    __builtin_memcpy(&lane, (const char *)p + (long long)indices[i] * scale,
                     sizeof lane);
    result[i] = lane;
  }
  return (__m512i)result;
}

static inline __m512i _mm512_mask_i32logather_epi64(__m512i other,
                                                    __mmask8 mask,
                                                    __m512i index,
                                                    const void *p, int scale) {
  __v8di result = {0}, others = (__v8di)other;
  __v16si indices = (__v16si)index;
  for (int i = 0; i < 8; ++i) {
    long long lane = others[i];
    if (mask >> i & 1) {
      __builtin_memcpy(&lane, (const char *)p + (long long)indices[i] * scale,
                       sizeof lane);
    }
    result[i] = lane;
  }
  return (__m512i)result;
}

static inline void _mm512_i32loscatter_pd(void *p, __m512i index, __m512d value,
                                          int scale) {
  __v8df lanes = (__v8df)value;
  __v16si indices = (__v16si)index;
  for (int i = 0; i < 8; ++i) {
    double lane = lanes[i];
    __builtin_memcpy((char *)p + (long long)indices[i] * scale, &lane,
                     sizeof lane);
  }
}

static inline void _mm512_mask_i32loscatter_pd(void *p, __mmask8 mask,
                                               __m512i index, __m512d value,
                                               int scale) {
  __v8df lanes = (__v8df)value;
  __v16si indices = (__v16si)index;
  for (int i = 0; i < 8; ++i) {
    if (mask >> i & 1) {
      double lane = lanes[i];
      __builtin_memcpy((char *)p + (long long)indices[i] * scale, &lane,
                       sizeof lane);
    }
  }
}

static inline void _mm512_i32loscatter_epi64(void *p, __m512i index,
                                             __m512i value, int scale) {
  __v8di lanes = (__v8di)value;
  __v16si indices = (__v16si)index;
  for (int i = 0; i < 8; ++i) {
    long long lane = lanes[i];
    __builtin_memcpy((char *)p + (long long)indices[i] * scale, &lane,
                     sizeof lane);
  }
}

static inline void _mm512_mask_i32loscatter_epi64(void *p, __mmask8 mask,
                                                  __m512i index, __m512i value,
                                                  int scale) {
  __v8di lanes = (__v8di)value;
  __v16si indices = (__v16si)index;
  for (int i = 0; i < 8; ++i) {
    if (mask >> i & 1) {
      long long lane = lanes[i];
      __builtin_memcpy((char *)p + (long long)indices[i] * scale, &lane,
                       sizeof lane);
    }
  }
}

static inline __m512i _mm512_maskz_loadu_epi32(__mmask16 mask, const void *p) {
  return _mm512_mask_loadu_epi32(_mm512_setzero_si512(), mask, p);
}

static inline __m512i _mm512_maskz_loadu_epi64(__mmask8 mask, const void *p) {
  return _mm512_mask_loadu_epi64(_mm512_setzero_si512(), mask, p);
}

static inline __m512 _mm512_maskz_loadu_ps(__mmask16 mask, const void *p) {
  return _mm512_mask_loadu_ps(_mm512_setzero_ps(), mask, p);
}

static inline __m512d _mm512_maskz_loadu_pd(__mmask8 mask, const void *p) {
  return _mm512_mask_loadu_pd(_mm512_setzero_pd(), mask, p);
}

static inline __m512 _mm512_maskz_load_ps(__mmask16 mask, const void *p) {
  return _mm512_mask_load_ps(_mm512_setzero_ps(), mask, p);
}

static inline __m512d _mm512_maskz_load_pd(__mmask8 mask, const void *p) {
  return _mm512_mask_load_pd(_mm512_setzero_pd(), mask, p);
}

static inline __m512i _mm512_maskz_load_epi32(__mmask16 mask, const void *p) {
  return _mm512_mask_load_epi32(_mm512_setzero_si512(), mask, p);
}

static inline __m512i _mm512_maskz_load_epi64(__mmask8 mask, const void *p) {
  return _mm512_mask_load_epi64(_mm512_setzero_si512(), mask, p);
}

static inline __m128 _mm_maskz_load_ss(__mmask8 mask, const void *p) {
  return _mm_mask_load_ss(_mm_setzero_ps(), mask, p);
}

static inline __m128d _mm_maskz_load_sd(__mmask8 mask, const void *p) {
  return _mm_mask_load_sd(_mm_setzero_pd(), mask, p);
}

static inline __m512d _mm512_maskz_expandloadu_pd(__mmask8 mask,
                                                  const void *p) {
  return _mm512_mask_expandloadu_pd(_mm512_setzero_pd(), mask, p);
}

static inline __m512i _mm512_maskz_expandloadu_epi64(__mmask8 mask,
                                                     const void *p) {
  return _mm512_mask_expandloadu_epi64(_mm512_setzero_si512(), mask, p);
}

static inline __m512 _mm512_maskz_expandloadu_ps(__mmask16 mask,
                                                 const void *p) {
  return _mm512_mask_expandloadu_ps(_mm512_setzero_ps(), mask, p);
}

static inline __m512i _mm512_maskz_expandloadu_epi32(__mmask16 mask,
                                                     const void *p) {
  return _mm512_mask_expandloadu_epi32(_mm512_setzero_si512(), mask, p);
}

#endif
