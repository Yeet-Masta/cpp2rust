// ADDITIONAL_COMPILE_FLAGS: -march=icelake-client
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// A function of each kind of AVX-512.
#include <immintrin.h>
#include <stdio.h>
#include <string.h>
static int ints[256];
static float floats[64];
static double doubles[64];
static unsigned char mem[1024];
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
static void part0(void) {
  SHOW("_mm512_setzero_si512", _mm512_setzero_si512());
  SHOW("_mm512_broadcastd_epi32", _mm512_broadcastd_epi32(I1(0)));
  SHOW("_mm512_broadcastq_epi64", _mm512_broadcastq_epi64(I1(0)));
  SHOW("_mm512_maskz_set1_epi16",
       _mm512_maskz_set1_epi16(0x9a6b57c3u, (short)ints[10]));
  SHOW("_mm512_mask_broadcastss_ps",
       _mm512_mask_broadcastss_ps(F5(0), (__mmask16)0xa6b6, F1(2)));
  SHOW("_mm512_set4_ps",
       _mm512_set4_ps(floats[1], floats[2], floats[3], floats[4]));
  SHOW("_mm512_setr4_pd",
       _mm512_setr4_pd(doubles[1], doubles[2], doubles[3], doubles[4]));
  SHOW("_mm512_castps256_ps512", _mm512_castps256_ps512(F2(0)));
  SHOW("_mm512_int2mask", _mm512_int2mask((int)ints[9]));
  SHOW("_mm512_mask2int", _mm512_mask2int((__mmask16)0xa6b5));
  SHOW("_mm512_zextsi128_si512", _mm512_zextsi128_si512(I1(0)));
  SHOW("_mm_mask_and_epi32",
       _mm_mask_and_epi32(I1(0), (__mmask8)0xb6, I1(2), I1(3)));
  SHOW("_mm_maskz_andnot_epi64",
       _mm_maskz_andnot_epi64((__mmask8)0xb5, I1(1), I1(2)));
  SHOW("_mm256_mask_or_pd",
       _mm256_mask_or_pd(D2(0), (__mmask8)0xb6, D2(2), D2(3)));
  SHOW("_mm_maskz_xor_ps", _mm_maskz_xor_ps((__mmask8)0xb5, F1(1), F1(2)));
  SHOW("_mm512_maskz_add_pd",
       _mm512_maskz_add_pd((__mmask8)0xb5, D5(1), D5(2)));
  SHOW("_mm256_mask_mul_epi32",
       _mm256_mask_mul_epi32(I2(0), (__mmask8)0xb6, I2(2), I2(3)));
  SHOW("_mm256_maskz_sub_pd",
       _mm256_maskz_sub_pd((__mmask8)0xb5, D2(1), D2(2)));
  SHOW("_mm256_maskz_max_epu64",
       _mm256_maskz_max_epu64((__mmask8)0xb5, I2(1), I2(2)));
  SHOW("_mm512_mask_min_epi16",
       _mm512_mask_min_epi16(I5(0), 0x9a6b57c4u, I5(2), I5(3)));
  SHOW("_mm512_mask_mullo_epi32",
       _mm512_mask_mullo_epi32(I5(0), (__mmask16)0xa6b6, I5(2), I5(3)));
  SHOW("_mm512_mask_mullox_epi64",
       _mm512_mask_mullox_epi64(I5(0), (__mmask8)0xb6, I5(2), I5(3)));
  SHOW("_mm_mask_sqrt_pd", _mm_mask_sqrt_pd(D1(0), (__mmask8)0xb6, D1(2)));
  SHOW("_mm256_maskz_rsqrt14_pd",
       _mm256_maskz_rsqrt14_pd((__mmask8)0xb5, D2(1)));
  SHOW("_mm512_rcp14_pd", _mm512_rcp14_pd(D5(0)));
  SHOW("_mm512_mask_floor_pd",
       _mm512_mask_floor_pd(D5(0), (__mmask8)0xb6, D5(2)));
  SHOW("_mm512_ceil_pd", _mm512_ceil_pd(D5(0)));
  SHOW("_mm256_maskz_abs_epi64", _mm256_maskz_abs_epi64((__mmask8)0xb5, I2(1)));
  SHOW("_mm256_mask_div_ps",
       _mm256_mask_div_ps(F2(0), (__mmask8)0xb6, F2(2), F2(3)));
  SHOW("_mm512_maskz_fmadd_ps",
       _mm512_maskz_fmadd_ps((__mmask16)0xa6b5, F5(1), F5(2), F5(3)));
  SHOW("_mm_mask3_fmadd_ss",
       _mm_mask3_fmadd_ss(F1(0), F1(1), F1(2), (__mmask8)0xb8));
  SHOW("_mm512_mask_fmsub_pd",
       _mm512_mask_fmsub_pd(D5(0), (__mmask8)0xb6, D5(2), D5(3)));
  SHOW("_mm512_mask3_fmsub_pd",
       _mm512_mask3_fmsub_pd(D5(0), D5(1), D5(2), (__mmask8)0xb8));
  SHOW("_mm_maskz_fnmadd_ps",
       _mm_maskz_fnmadd_ps((__mmask8)0xb5, F1(1), F1(2), F1(3)));
  SHOW("_mm_mask3_fnmadd_ps",
       _mm_mask3_fnmadd_ps(F1(0), F1(1), F1(2), (__mmask8)0xb8));
  SHOW("_mm_maskz_fnmsub_pd",
       _mm_maskz_fnmsub_pd((__mmask8)0xb5, D1(1), D1(2), D1(3)));
  SHOW("_mm_mask3_fnmsub_pd",
       _mm_mask3_fnmsub_pd(D1(0), D1(1), D1(2), (__mmask8)0xb8));
  SHOW("_mm_maskz_fmaddsub_pd",
       _mm_maskz_fmaddsub_pd((__mmask8)0xb5, D1(1), D1(2), D1(3)));
  SHOW("_mm_mask3_fmaddsub_pd",
       _mm_mask3_fmaddsub_pd(D1(0), D1(1), D1(2), (__mmask8)0xb8));
  SHOW("_mm_maskz_fmsubadd_pd",
       _mm_maskz_fmsubadd_pd((__mmask8)0xb5, D1(1), D1(2), D1(3)));
  SHOW("_mm_mask3_fmsubadd_ps",
       _mm_mask3_fmsubadd_ps(F1(0), F1(1), F1(2), (__mmask8)0xb8));
  SHOW("_mm256_maskz_permutex2var_epi32",
       _mm256_maskz_permutex2var_epi32((__mmask8)0xb5, I2(1), I2(2), I2(3)));
  SHOW("_mm_mask2_permutex2var_pd",
       _mm_mask2_permutex2var_pd(D1(0), I1(1), (__mmask8)0xb7, D1(3)));
  SHOW("_mm512_mask_blend_epi16",
       _mm512_mask_blend_epi16(0x9a6b57c3u, I5(1), I5(2)));
  SHOW("_mm512_mask_cvttpd_epi32",
       _mm512_mask_cvttpd_epi32(I2(0), (__mmask8)0xb6, D5(2)));
  SHOW("_mm512_cvtpd_ps", _mm512_cvtpd_ps(D5(0)));
  SHOW("_mm512_cvtpslo_pd", _mm512_cvtpslo_pd(F5(0)));
  SHOW("_mm512_mask_cvtpd_pslo",
       _mm512_mask_cvtpd_pslo(F5(0), (__mmask8)0xb6, D5(2)));
  SHOW("_mm512_cvtph_ps", _mm512_cvtph_ps(I2(0)));
  SHOW("_mm512_mask_unpackhi_epi32",
       _mm512_mask_unpackhi_epi32(I5(0), (__mmask16)0xa6b6, I5(2), I5(3)));
  SHOW("_mm256_mask_unpacklo_pd",
       _mm256_mask_unpacklo_pd(D2(0), (__mmask8)0xb6, D2(2), D2(3)));
  SHOW("_mm512_knot", _mm512_knot((__mmask16)0xa6b5));
  SHOW("_mm512_mask_rorv_epi64",
       _mm512_mask_rorv_epi64(I5(0), (__mmask8)0xb6, I5(2), I5(3)));
  SHOW("_mm256_maskz_rolv_epi32",
       _mm256_maskz_rolv_epi32((__mmask8)0xb5, I2(1), I2(2)));
  SHOW("_mm512_slli_epi32", _mm512_slli_epi32(I5(0), 1));
  SHOW("_mm_maskz_srli_epi32", _mm_maskz_srli_epi32((__mmask8)0xb5, I1(1), 1));
  SHOW("_mm_mask_mov_epi8", _mm_mask_mov_epi8(I1(0), (__mmask16)0xa6b6, I1(2)));
  SHOW("_mm512_movedup_pd", _mm512_movedup_pd(D5(0)));
  SHOW("_mm256_mask_getexp_ps",
       _mm256_mask_getexp_ps(F2(0), (__mmask8)0xb6, F2(2)));
  SHOW("_mm512_kmov", _mm512_kmov((__mmask16)0xa6b5));
}
static void part1(void) {
  SHOW("_mm512_sll_epi32", _mm512_sll_epi32(I5(0), I1(1)));
  SHOW("_mm256_maskz_sllv_epi32",
       _mm256_maskz_sllv_epi32((__mmask8)0xb5, I2(1), I2(2)));
  SHOW("_mm_maskz_sra_epi16",
       _mm_maskz_sra_epi16((__mmask8)0xb5, I1(1), I1(2)));
  SHOW("_mm512_srav_epi16", _mm512_srav_epi16(I5(0), I5(1)));
  SHOW("_mm_maskz_srl_epi32",
       _mm_maskz_srl_epi32((__mmask8)0xb5, I1(1), I1(2)));
  SHOW("_mm256_mask_srlv_epi16",
       _mm256_mask_srlv_epi16(I2(0), (__mmask16)0xa6b6, I2(2), I2(3)));
  SHOW("_mm512_permutevar_pd", _mm512_permutevar_pd(D5(0), I5(1)));
  SHOW("_mm_mask_scalef_pd",
       _mm_mask_scalef_pd(D1(0), (__mmask8)0xb6, D1(2), D1(3)));
  SHOW("_mm512_srai_epi16", _mm512_srai_epi16(I5(0), 1));
  SHOW("_mm512_broadcast_f64x2", _mm512_broadcast_f64x2(D1(0)));
  SHOW("_mm512_mask_cvtsepi32_epi16",
       _mm512_mask_cvtsepi32_epi16(I2(0), (__mmask16)0xa6b6, I5(2)));
  SHOW("_mm512_maskz_cvtusepi64_epi32",
       _mm512_maskz_cvtusepi64_epi32((__mmask8)0xb5, I5(1)));
  SHOW("_mm512_permutexvar_pd", _mm512_permutexvar_pd(I5(0), D5(1)));
  SHOW("_mm512_kand", _mm512_kand((__mmask16)0xa6b5, (__mmask16)0xa6b6));
  SHOW("_mm512_kandn", _mm512_kandn((__mmask16)0xa6b5, (__mmask16)0xa6b6));
  SHOW("_mm512_kor", _mm512_kor((__mmask16)0xa6b5, (__mmask16)0xa6b6));
  SHOW("_mm512_kortestc",
       _mm512_kortestc((__mmask16)0xa6b5, (__mmask16)0xa6b6));
  SHOW("_mm512_kortestz",
       _mm512_kortestz((__mmask16)0xa6b5, (__mmask16)0xa6b6));
  SHOW("_kortestc_mask64_u8",
       _kortestc_mask64_u8(0x9a6b57c35d2e1f84ull, 0x9a6b57c35d2e1f85ull));
  SHOW("_kortestz_mask32_u8", _kortestz_mask32_u8(0x9a6b57c3u, 0x9a6b57c4u));
  SHOW("_mm512_kunpackb",
       _mm512_kunpackb((__mmask16)0xa6b5, (__mmask16)0xa6b6));
  SHOW("_mm512_kxnor", _mm512_kxnor((__mmask16)0xa6b5, (__mmask16)0xa6b6));
  SHOW("_mm512_kxor", _mm512_kxor((__mmask16)0xa6b5, (__mmask16)0xa6b6));
  SHOW("_cvtu64_mask64", _cvtu64_mask64((unsigned long long)ints[9]));
  SHOW("_mm_mask_compress_epi64",
       _mm_mask_compress_epi64(I1(0), (__mmask8)0xb6, I1(2)));
  SHOW("_mm256_mask_test_epi8_mask",
       _mm256_mask_test_epi8_mask(0x9a6b57c3u, I2(1), I2(2)));
  SHOW("_mm512_testn_epi64_mask", _mm512_testn_epi64_mask(I5(0), I5(1)));
  SHOW("_mm512_movehdup_ps", _mm512_movehdup_ps(F5(0)));
  SHOW("_mm512_moveldup_ps", _mm512_moveldup_ps(F5(0)));
  SHOW("_mm_maskz_move_sd", _mm_maskz_move_sd((__mmask8)0xb5, D1(1), D1(2)));
  SHOW("_mm256_mask_expand_ps",
       _mm256_mask_expand_ps(F2(0), (__mmask8)0xb6, F2(2)));
  SHOW("_mm512_set_epi16",
       _mm512_set_epi16(
           (short)ints[9], (short)ints[10], (short)ints[11], (short)ints[12],
           (short)ints[13], (short)ints[14], (short)ints[15], (short)ints[16],
           (short)ints[17], (short)ints[18], (short)ints[19], (short)ints[20],
           (short)ints[21], (short)ints[22], (short)ints[23], (short)ints[24],
           (short)ints[25], (short)ints[26], (short)ints[27], (short)ints[28],
           (short)ints[29], (short)ints[30], (short)ints[31], (short)ints[32],
           (short)ints[33], (short)ints[34], (short)ints[35], (short)ints[36],
           (short)ints[37], (short)ints[38], (short)ints[39], (short)ints[40]));
  SHOW("_mm512_setr_epi32",
       _mm512_setr_epi32(
           (int)ints[9], (int)ints[10], (int)ints[11], (int)ints[12],
           (int)ints[13], (int)ints[14], (int)ints[15], (int)ints[16],
           (int)ints[17], (int)ints[18], (int)ints[19], (int)ints[20],
           (int)ints[21], (int)ints[22], (int)ints[23], (int)ints[24]));
  SHOW("_mm256_mask_reduce_add_epi16",
       _mm256_mask_reduce_add_epi16((__mmask16)0xa6b5, I2(1)));
  SHOW("_mm512_reduce_mul_pd", _mm512_reduce_mul_pd(D5(0)));
  SHOW("_mm_mask_reduce_and_epi16",
       _mm_mask_reduce_and_epi16((__mmask8)0xb5, I1(1)));
  SHOW("_mm512_reduce_or_epi64", _mm512_reduce_or_epi64(I5(0)));
  SHOW("_mm512_mask_reduce_max_epu32",
       _mm512_mask_reduce_max_epu32((__mmask16)0xa6b5, I5(1)));
  SHOW("_mm_mask_reduce_min_epi16",
       _mm_mask_reduce_min_epi16((__mmask8)0xb5, I1(1)));
  SHOW("_knot_mask32", _knot_mask32(0x9a6b57c3u));
  SHOW("_kand_mask64",
       _kand_mask64(0x9a6b57c35d2e1f84ull, 0x9a6b57c35d2e1f85ull));
  SHOW("_kandn_mask8", _kandn_mask8((__mmask8)0xb5, (__mmask8)0xb6));
  SHOW("_kor_mask32", _kor_mask32(0x9a6b57c3u, 0x9a6b57c4u));
  SHOW("_kxnor_mask64",
       _kxnor_mask64(0x9a6b57c35d2e1f84ull, 0x9a6b57c35d2e1f85ull));
  SHOW("_kxor_mask8", _kxor_mask8((__mmask8)0xb5, (__mmask8)0xb6));
  SHOW("_ktestc_mask16_u8",
       _ktestc_mask16_u8((__mmask16)0xa6b5, (__mmask16)0xa6b6));
  SHOW("_ktestz_mask8_u8", _ktestz_mask8_u8((__mmask8)0xb5, (__mmask8)0xb6));
  SHOW("_kadd_mask64",
       _kadd_mask64(0x9a6b57c35d2e1f84ull, 0x9a6b57c35d2e1f85ull));
  SHOW("_mm512_packs_epi32", _mm512_packs_epi32(I5(0), I5(1)));
  SHOW("_mm_mask_packus_epi32",
       _mm_mask_packus_epi32(I1(0), (__mmask8)0xb6, I1(2), I1(3)));
  SHOW("_mm256_mask_adds_epi8",
       _mm256_mask_adds_epi8(I2(0), 0x9a6b57c4u, I2(2), I2(3)));
  SHOW("_mm_maskz_avg_epu8",
       _mm_maskz_avg_epu8((__mmask16)0xa6b5, I1(1), I1(2)));
  SHOW("_mm_maskz_shuffle_epi8",
       _mm_maskz_shuffle_epi8((__mmask16)0xa6b5, I1(1), I1(2)));
  SHOW("_mm512_mask_subs_epu8",
       _mm512_mask_subs_epu8(I5(0), 0x9a6b57c35d2e1f85ull, I5(2), I5(3)));
  SHOW("_mm512_mulhrs_epi16", _mm512_mulhrs_epi16(I5(0), I5(1)));
  SHOW("_mm_maskz_mulhi_epu16",
       _mm_maskz_mulhi_epu16((__mmask8)0xb5, I1(1), I1(2)));
  SHOW("_mm512_maddubs_epi16", _mm512_maddubs_epi16(I5(0), I5(1)));
  SHOW("_mm512_madd_epi16", _mm512_madd_epi16(I5(0), I5(1)));
  SHOW("_mm512_kunpackd",
       _mm512_kunpackd(0x9a6b57c35d2e1f84ull, 0x9a6b57c35d2e1f85ull));
  SHOW("_mm512_kunpackw", _mm512_kunpackw(0x9a6b57c3u, 0x9a6b57c4u));
}
static void part2(void) {
  SHOW("_mm512_movepi8_mask", _mm512_movepi8_mask(I5(0)));
  SHOW("_mm256_movm_epi16", _mm256_movm_epi16((__mmask16)0xa6b5));
  SHOW("_mm512_broadcastb_epi8", _mm512_broadcastb_epi8(I1(0)));
  SHOW("_mm512_broadcastw_epi16", _mm512_broadcastw_epi16(I1(0)));
  SHOW("_mm512_sad_epu8", _mm512_sad_epu8(I5(0), I5(1)));
  SHOW("_mm512_maskz_popcnt_epi32",
       _mm512_maskz_popcnt_epi32((__mmask16)0xa6b5, I5(1)));
  SHOW("_mm512_mask_bitshuffle_epi64_mask",
       _mm512_mask_bitshuffle_epi64_mask(0x9a6b57c35d2e1f84ull, I5(1), I5(2)));
  SHOW("_mm_mask_conflict_epi64",
       _mm_mask_conflict_epi64(I1(0), (__mmask8)0xb6, I1(2)));
  SHOW("_mm_maskz_lzcnt_epi64", _mm_maskz_lzcnt_epi64((__mmask8)0xb5, I1(1)));
  SHOW("_mm512_broadcastmb_epi64", _mm512_broadcastmb_epi64((__mmask8)0xb5));
  SHOW("_mm_broadcastmw_epi32", _mm_broadcastmw_epi32((__mmask16)0xa6b5));
  SHOW("_mm_dpbusd_epi32", _mm_dpbusd_epi32(I1(0), I1(1), I1(2)));
  SHOW("_mm_maskz_dpbusds_epi32",
       _mm_maskz_dpbusds_epi32((__mmask8)0xb5, I1(1), I1(2), I1(3)));
  SHOW("_mm256_maskz_dpwssd_epi32",
       _mm256_maskz_dpwssd_epi32((__mmask8)0xb5, I2(1), I2(2), I2(3)));
  SHOW("_mm512_maskz_dpwssds_epi32",
       _mm512_maskz_dpwssds_epi32((__mmask16)0xa6b5, I5(1), I5(2), I5(3)));
  SHOW("_mm512_madd52hi_epu64", _mm512_madd52hi_epu64(I5(0), I5(1), I5(2)));
  SHOW("_mm256_mask_madd52lo_epu64",
       _mm256_mask_madd52lo_epu64(I2(0), (__mmask8)0xb6, I2(2), I2(3)));
  SHOW("_mm_maskz_multishift_epi64_epi8",
       _mm_maskz_multishift_epi64_epi8((__mmask16)0xa6b5, I1(1), I1(2)));
  SHOW("_mm256_shldv_epi16", _mm256_shldv_epi16(I2(0), I2(1), I2(2)));
  SHOW("_mm512_mask_shrdv_epi64",
       _mm512_mask_shrdv_epi64(I5(0), (__mmask8)0xb6, I5(2), I5(3)));
  SHOW("_mm256_aesenc_epi128", _mm256_aesenc_epi128(I2(0), I2(1)));
  SHOW("_mm512_aesdec_epi128", _mm512_aesdec_epi128(I5(0), I5(1)));
  SHOW("_mm256_aesenclast_epi128", _mm256_aesenclast_epi128(I2(0), I2(1)));
  SHOW("_mm512_aesdeclast_epi128", _mm512_aesdeclast_epi128(I5(0), I5(1)));
  SHOW("_mm_gf2p8mul_epi8", _mm_gf2p8mul_epi8(I1(0), I1(1)));
  SHOW("_mm_mask_max_round_ss",
       _mm_mask_max_round_ss(F1(0), (__mmask8)0xb6, F1(2), F1(3), 8));
  SHOW("_mm512_maskz_min_round_pd",
       _mm512_maskz_min_round_pd((__mmask8)0xb5, D5(1), D5(2), 8));
  SHOW("_mm_sqrt_round_ss", _mm_sqrt_round_ss(F1(0), F1(1), 8));
  SHOW("_mm_mask_add_round_sd",
       _mm_mask_add_round_sd(D1(0), (__mmask8)0xb6, D1(2), D1(3), 8));
  SHOW("_mm512_maskz_sub_round_ps",
       _mm512_maskz_sub_round_ps((__mmask16)0xa6b5, F5(1), F5(2), 8));
  SHOW("_mm512_mul_round_pd", _mm512_mul_round_pd(D5(0), D5(1), 8));
  SHOW("_mm_mask_div_round_ss",
       _mm_mask_div_round_ss(F1(0), (__mmask8)0xb6, F1(2), F1(3), 8));
  SHOW("_mm_maskz_roundscale_sd",
       _mm_maskz_roundscale_sd((__mmask8)0xb5, D1(1), D1(2), 1));
  SHOW("_mm512_mask_roundscale_round_pd",
       _mm512_mask_roundscale_round_pd(D5(0), (__mmask8)0xb6, D5(2), 1, 8));
  SHOW("_mm_mask_fmadd_round_sd",
       _mm_mask_fmadd_round_sd(D1(0), (__mmask8)0xb6, D1(2), D1(3), 8));
  SHOW("_mm512_mask3_fmadd_round_ps",
       _mm512_mask3_fmadd_round_ps(F5(0), F5(1), F5(2), (__mmask16)0xa6b8, 8));
  SHOW("_mm512_fmsub_round_pd", _mm512_fmsub_round_pd(D5(0), D5(1), D5(2), 8));
  SHOW("_mm_mask_fnmadd_round_ss",
       _mm_mask_fnmadd_round_ss(F1(0), (__mmask8)0xb6, F1(2), F1(3), 8));
  SHOW("_mm_mask3_fnmadd_round_ss",
       _mm_mask3_fnmadd_round_ss(F1(0), F1(1), F1(2), (__mmask8)0xb8, 8));
  SHOW("_mm_fnmsub_round_sd", _mm_fnmsub_round_sd(D1(0), D1(1), D1(2), 8));
  SHOW(
      "_mm512_mask_fmaddsub_round_ps",
      _mm512_mask_fmaddsub_round_ps(F5(0), (__mmask16)0xa6b6, F5(2), F5(3), 8));
  SHOW("_mm512_mask3_fmaddsub_round_ps",
       _mm512_mask3_fmaddsub_round_ps(F5(0), F5(1), F5(2), (__mmask16)0xa6b8,
                                      8));
  SHOW("_mm512_fmsubadd_round_pd",
       _mm512_fmsubadd_round_pd(D5(0), D5(1), D5(2), 8));
  SHOW("_mm512_mask3_fmsub_round_ps",
       _mm512_mask3_fmsub_round_ps(F5(0), F5(1), F5(2), (__mmask16)0xa6b8, 8));
  SHOW("_mm512_mask3_fmsubadd_round_pd",
       _mm512_mask3_fmsubadd_round_pd(D5(0), D5(1), D5(2), (__mmask8)0xb8, 8));
  SHOW("_mm_mask3_fnmsub_round_sd",
       _mm_mask3_fnmsub_round_sd(D1(0), D1(1), D1(2), (__mmask8)0xb8, 8));
  SHOW("_mm_alignr_epi64", _mm_alignr_epi64(I1(0), I1(1), 1));
  SHOW("_mm256_maskz_extracti32x4_epi32",
       _mm256_maskz_extracti32x4_epi32((__mmask8)0xb5, I2(1), 1));
  SHOW("_mm512_cmp_round_ps_mask",
       _mm512_cmp_round_ps_mask(F5(0), F5(1), 1, 8));
  SHOW("_mm256_mask_cmp_epu64_mask",
       _mm256_mask_cmp_epu64_mask((__mmask8)0xb5, I2(1), I2(2), 1));
  SHOW("_mm256_cmpeq_epi16_mask", _mm256_cmpeq_epi16_mask(I2(0), I2(1)));
  SHOW("_mm512_mask_cmplt_ps_mask",
       _mm512_mask_cmplt_ps_mask((__mmask16)0xa6b5, F5(1), F5(2)));
  SHOW("_mm512_cmple_epi64_mask", _mm512_cmple_epi64_mask(I5(0), I5(1)));
  SHOW("_mm512_mask_cmpunord_pd_mask",
       _mm512_mask_cmpunord_pd_mask((__mmask8)0xb5, D5(1), D5(2)));
  SHOW("_mm256_cmpneq_epi64_mask", _mm256_cmpneq_epi64_mask(I2(0), I2(1)));
  SHOW("_mm512_mask_cmpnlt_ps_mask",
       _mm512_mask_cmpnlt_ps_mask((__mmask16)0xa6b5, F5(1), F5(2)));
  SHOW("_mm512_cmpnle_ps_mask", _mm512_cmpnle_ps_mask(F5(0), F5(1)));
  SHOW("_mm512_mask_cmpord_pd_mask",
       _mm512_mask_cmpord_pd_mask((__mmask8)0xb5, D5(1), D5(2)));
  SHOW("_mm512_mask_cvtt_roundpd_epu32",
       _mm512_mask_cvtt_roundpd_epu32(I2(0), (__mmask8)0xb6, D5(2), 8));
  SHOW("_mm512_maskz_cvt_roundpd_epi64",
       _mm512_maskz_cvt_roundpd_epi64((__mmask8)0xb5, D5(1), 8));
}
static void part3(void) {
  SHOW("_mm512_cvt_roundps_ph", _mm512_cvt_roundps_ph(F5(0), 8));
  SHOW("_mm512_mask_cvt_roundph_ps",
       _mm512_mask_cvt_roundph_ps(F5(0), (__mmask16)0xa6b6, I2(2), 8));
  SHOW("_mm512_cmpge_epu8_mask", _mm512_cmpge_epu8_mask(I5(0), I5(1)));
  SHOW("_mm_mask_cmpgt_epi8_mask",
       _mm_mask_cmpgt_epi8_mask((__mmask16)0xa6b5, I1(1), I1(2)));
  SHOW("_mm256_mask_rol_epi32",
       _mm256_mask_rol_epi32(I2(0), (__mmask8)0xb6, I2(2), 1));
  SHOW("_mm256_maskz_ror_epi64",
       _mm256_maskz_ror_epi64((__mmask8)0xb5, I2(1), 1));
  SHOW("_mm_fixupimm_round_sd",
       _mm_fixupimm_round_sd(D1(0), D1(1), I1(2), 1, 8));
  SHOW("_mm_mask_fixupimm_pd",
       _mm_mask_fixupimm_pd(D1(0), (__mmask8)0xb6, D1(2), I1(3), 1));
  SHOW("_mm512_maskz_getexp_round_pd",
       _mm512_maskz_getexp_round_pd((__mmask8)0xb5, D5(1), 8));
  SHOW("_mm_getmant_round_ss", _mm_getmant_round_ss(F1(0), F1(1), 1, 0, 8));
  SHOW("_mm512_mask_getmant_ps",
       _mm512_mask_getmant_ps(F5(0), (__mmask16)0xa6b6, F5(2), 1, 0));
  SHOW("_mm_comi_round_ss", _mm_comi_round_ss(F1(0), F1(1), 1, 8));
  SHOW("_mm_ternarylogic_epi64",
       _mm_ternarylogic_epi64(I1(0), I1(1), I1(2), 1));
  SHOW("_mm_maskz_permute_pd", _mm_maskz_permute_pd((__mmask8)0xb5, D1(1), 1));
  SHOW("_mm512_maskz_scalef_round_pd",
       _mm512_maskz_scalef_round_pd((__mmask8)0xb5, D5(1), D5(2), 8));
  SHOW("_mm256_inserti64x2", _mm256_inserti64x2(I2(0), I1(1), 1));
  SHOW("_mm512_mask_permutex_epi64",
       _mm512_mask_permutex_epi64(I5(0), (__mmask8)0xb6, I5(2), 1));
  SHOW("_kshiftli_mask8", _kshiftli_mask8((__mmask8)0xb5, 1));
  SHOW("_kshiftri_mask64", _kshiftri_mask64(0x9a6b57c35d2e1f84ull, 1));
  SHOW("_mm512_shufflehi_epi16", _mm512_shufflehi_epi16(I5(0), 1));
  SHOW("_mm512_shufflelo_epi16", _mm512_shufflelo_epi16(I5(0), 1));
  SHOW("_mm512_bslli_epi128", _mm512_bslli_epi128(I5(0), 1));
  SHOW("_mm512_bsrli_epi128", _mm512_bsrli_epi128(I5(0), 1));
  SHOW("_mm256_maskz_dbsad_epu8",
       _mm256_maskz_dbsad_epu8((__mmask16)0xa6b5, I2(1), I2(2), 1));
  SHOW("_mm_range_pd", _mm_range_pd(D1(0), D1(1), 1));
  SHOW("_mm_mask_range_round_ss",
       _mm_mask_range_round_ss(F1(0), (__mmask8)0xb6, F1(2), F1(3), 1, 8));
  SHOW("_mm512_maskz_reduce_pd",
       _mm512_maskz_reduce_pd((__mmask8)0xb5, D5(1), 1));
  SHOW("_mm_reduce_round_sd", _mm_reduce_round_sd(D1(0), D1(1), 1, 8));
  SHOW("_mm512_mask_fpclass_ps_mask",
       _mm512_mask_fpclass_ps_mask((__mmask16)0xa6b5, F5(1), 1));
  SHOW("_mm512_maskz_shldi_epi32",
       _mm512_maskz_shldi_epi32((__mmask16)0xa6b5, I5(1), I5(2), 1));
  SHOW("_mm_shrdi_epi64", _mm_shrdi_epi64(I1(0), I1(1), 1));
  SHOW("_mm512_clmulepi64_epi128", _mm512_clmulepi64_epi128(I5(0), I5(1), 1));
  SHOW("_mm256_maskz_gf2p8affineinv_epi64_epi8",
       _mm256_maskz_gf2p8affineinv_epi64_epi8(0x9a6b57c3u, I2(1), I2(2), 1));
  SHOW("_mm_maskz_gf2p8affine_epi64_epi8",
       _mm_maskz_gf2p8affine_epi64_epi8((__mmask16)0xa6b5, I1(1), I1(2), 1));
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
        __builtin_cpu_supports("avx512ifma") &&
        __builtin_cpu_supports("gfni") &&
        __builtin_cpu_supports("vpclmulqdq"))) {
    puts("no AVX-512");
    return 0;
  }
  init();
  part0();
  part1();
  part2();
  part3();
  return 0;
}
