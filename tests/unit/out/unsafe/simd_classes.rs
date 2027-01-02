#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn __bsrd_0(mut a: i32) -> i32 {
    return (31) - ((a as u32).leading_zeros() as i32);
}
pub unsafe fn __bswapq_1(mut a: i64) -> i64 {
    return ((a as u64).swap_bytes()) as i64;
}
pub unsafe fn __rolw_2(mut a: u16, mut count: i32) -> u16 {
    return (((a as i32) << ((count) & (15))) | ((a as i32) >> ((-count) & (15)))) as u16;
}
pub unsafe fn __rold_3(mut a: u32, mut count: i32) -> u32 {
    return ((a) << ((count) & (31))) | ((a) >> ((-count) & (31)));
}
pub unsafe fn _mm_storeu_pd_4(
    mut p: *mut f64,
    mut value: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>,
) {
    {
        let mut __tmp_0 = { p as *mut ::libc::c_void };
        let mut __tmp_1 = {
            (&mut value as *mut ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>)
                as *const ::libc::c_void
        };
        if (::std::mem::size_of::<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>()) != 0 {
            ::std::ptr::copy_nonoverlapping(
                __tmp_1,
                __tmp_0,
                (::std::mem::size_of::<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>()),
            )
        }
        (__tmp_0)
    };
}
pub unsafe fn _mm_loadu_si128_5(
    mut p: *const ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
) -> ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> {
    let mut result: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> =
        <::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>::default();
    {
        let mut __tmp_2 = {
            (&mut result as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>)
                as *mut ::libc::c_void
        };
        let mut __tmp_3 = { p as *const ::libc::c_void };
        if (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>()) != 0 {
            ::std::ptr::copy_nonoverlapping(
                __tmp_3,
                __tmp_2,
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>()),
            )
        }
        (__tmp_2)
    };
    return result;
}
pub unsafe fn _mm_store_si128_6(
    mut p: *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mut value: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
) {
    {
        let mut __tmp_4 = { p as *mut ::libc::c_void };
        let mut __tmp_5 = {
            (&mut value as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>)
                as *const ::libc::c_void
        };
        if (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>()) != 0 {
            ::std::ptr::copy_nonoverlapping(
                __tmp_5,
                __tmp_4,
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>()),
            )
        }
        (__tmp_4)
    };
}
pub unsafe fn _mm256_loadu_si256_7(
    mut p: *const ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
) -> ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> {
    let mut result: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> =
        <::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>::default();
    {
        let mut __tmp_6 = {
            (&mut result as *mut ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>)
                as *mut ::libc::c_void
        };
        let mut __tmp_7 = { p as *const ::libc::c_void };
        if (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>()) != 0 {
            ::std::ptr::copy_nonoverlapping(
                __tmp_7,
                __tmp_6,
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>()),
            )
        }
        (__tmp_6)
    };
    return result;
}
pub unsafe fn __tzcnt_u32_8(mut a: u32) -> u32 {
    return if a != 0 {
        ((a).trailing_zeros() as i32) as u32
    } else {
        32_u32
    };
}
pub unsafe fn __blsr_u32_9(mut a: u32) -> u32 {
    return (a) & ((a).wrapping_sub(1_u32));
}
pub unsafe fn operator_add_10(mut a: Vec8, mut b: Vec8) -> Vec8 {
    return {
        let mut __v: Vec8 = ZeroInitialization::zero_init();
        Vec8::constructor_2(
            &raw mut __v,
            ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_add_ps(
                ((a.v).clone()).into(),
                ((b.v).clone()).into()
            ))),
        );
        __v
    };
}
pub unsafe fn operator_mul_11(mut a: Vec8, mut b: Vec8) -> Vec8 {
    return {
        let mut __v: Vec8 = ZeroInitialization::zero_init();
        Vec8::constructor_2(
            &raw mut __v,
            ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_mul_ps(
                ((a.v).clone()).into(),
                ((b.v).clone()).into()
            ))),
        );
        __v
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Vec8 {
    pub v: ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>,
}
impl Vec8 {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut x: ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>,
    ) {
        (&raw mut (*this).v).write(x);
    }
    pub unsafe fn constructor_3(this: *mut Self, mut x: f32) {
        (&raw mut (*this).v).write(::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_set1_ps(
            (x) as _
        ))));
    }
    pub unsafe fn operator_add_assign(this: LvalueRef<Self>, mut o: Vec8) -> LvalueRef<Vec8> {
        let this = this.as_ptr() as *mut Vec8;
        return LvalueRef::bind({
            (*this) = {
                let _a: Vec8 = *this;
                operator_add_10(_a, o)
            };
            this
        });
    }
    pub unsafe fn sum(this: LvalueRef<Const<Self>>) -> f32 {
        let this = this.as_ptr() as *const Vec8;
        let mut lo: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> = ::libcc2rs::Vector::from(
            ::libcc2rs::simd!(_mm256_castps256_ps128((((*this).v).clone()).into())),
        );
        let mut hi: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> = ::libcc2rs::Vector::from(
            ::libcc2rs::simd!(_mm256_extractf128_ps((((*this).v).clone()).into(), 1)),
        );
        lo = ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_add_ps(
            ((lo).clone()).into(),
            ((hi).clone()).into()
        )));
        lo = ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_hadd_ps(
            ((lo).clone()).into(),
            ((lo).clone()).into()
        )));
        lo = ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_hadd_ps(
            ((lo).clone()).into(),
            ((lo).clone()).into()
        )));
        return ::libcc2rs::simd!(_mm_cvtss_f32(((lo).clone()).into())) as f32;
    }
}
impl Default for Vec8 {
    fn default() -> Self {
        unsafe {
            Vec8 {
                v: ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_setzero_ps())),
            }
        }
    }
}
pub unsafe fn rotate_12(
    mut x: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
) -> ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> {
    return ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_or_si128(
        (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_slli_epi32(((x).clone()).into(), 7))))
            .into(),
        (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_srli_epi32(((x).clone()).into(), 25))))
            .into()
    )));
}
pub unsafe fn print_13(mut v: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>) {
    let mut b: libcc2rs::Aligned<[u8; 16], libcc2rs::Align16> = libcc2rs::Aligned::new([0_u8; 16]);
    _mm_store_si128_6(
        (b.value.as_mut_ptr() as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>),
        v,
    );
    {
        let mut __begin1: *mut u8 = b.value.as_mut_ptr();
        let mut __end1: *mut u8 = b.value.as_mut_ptr().offset((16_i64) as isize);
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut x: i32 = (*__begin1) as i32;
            libc::printf(c"%02x".as_ptr() as *const libc::c_char, x);
        }
    }
    libc::puts(c"".as_ptr());
}
pub unsafe fn count_14(
    data: LvalueRef<Const<CxxVector<libc::c_char>>>,
    mut c: libc::c_char,
) -> i32 {
    let data = data.as_ptr() as *const CxxVector<libc::c_char>;
    let mut total: i32 = 0;
    let mut i: usize = 0_usize;
    let needle: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> =
        ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_set1_epi8((c) as _)));
    'loop_: while ((i).wrapping_add(32_usize)) <= ((*data).size()) {
        'for_body: {
            let mut block: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> = _mm256_loadu_si256_7(
                ((&(*(*data).element(i)) as *const libc::c_char) as *const libc::c_char
                    as *const ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>),
            );
            total += ((::libcc2rs::simd!(_mm256_movemask_epi8(
                (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_cmpeq_epi8(
                    ((block).clone()).into(),
                    ((needle).clone()).into()
                ))))
                .into()
            )) as i32) as u32)
                .count_ones() as i32;
        }
        i = (i).wrapping_add(32_usize);
    }
    'loop_: while (i) < ((*data).size()) {
        'for_body: {
            total += (((*(*data).element(i)) as i32) == (c as i32)) as i32;
        }
        i.prefix_inc();
    }
    return total;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut total: Vec8 = <Vec8>::default();
    {
        let mut i: i32 = 1;
        'loop_: while (i) <= (4) {
            'for_body: {
                Vec8::operator_add_assign(LvalueRef::bind(&raw mut total), {
                    let _a: Vec8 = {
                        let mut __v: Vec8 = ZeroInitialization::zero_init();
                        Vec8::constructor_3(&raw mut __v, i as f32);
                        __v
                    };
                    operator_mul_11(_a, {
                        let mut __v: Vec8 = ZeroInitialization::zero_init();
                        Vec8::constructor_3(&raw mut __v, 0.5_f32);
                        __v
                    })
                });
            }
            i.prefix_inc();
        }
    }
    libc::printf(
        c"%g\n".as_ptr() as *const libc::c_char,
        Vec8::sum(LvalueRef::bind(&raw const total)) as f64,
    );
    print_13(rotate_12(::libcc2rs::Vector::from(::libcc2rs::simd!(
        _mm_set1_epi32(16909188)
    ))));
    object!(
        data,
        CxxVector<libc::c_char>,
        |data| Constructor::construct(
            data,
            (100_usize, (&mut ('x' as libc::c_char)).bind_lvalue_const())
        )
    );
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (100) {
            'for_body: {
                (*(data).element(i as usize)) = 'y' as libc::c_char;
            }
            i += 7;
        }
    }
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        count_14(LvalueRef::bind(&data), 'y' as libc::c_char),
    );
    let mut rows: [::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>; 2] = [
        ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_setr_ps(
            (1_f32) as _,
            (2_f32) as _,
            (3_f32) as _,
            (4_f32) as _
        ))),
        ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_set1_ps((2_f32) as _))),
    ];
    rows[0_usize] = ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_div_ps(
        ((rows[0_usize]).clone()).into(),
        ((rows[1_usize]).clone()).into()
    )));
    libc::printf(
        c"%g %g\n".as_ptr() as *const libc::c_char,
        rows[0_usize].lanes[(1) as usize] as f64,
        rows[0_usize].lanes[(3) as usize] as f64,
    );
    object!(
        pile,
        (CxxVector<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>),
        |pile| Constructor::construct(
            pile,
            (
                3_usize,
                (&mut (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_set1_pd(
                    (1.25_f64) as _
                )))))
                    .bind_lvalue_const()
            )
        )
    );
    CxxVector::push_back(
        (&mut pile).bind_lvalue(),
        ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_round_pd(
            ((*(pile).element(0_usize)).clone()).into(),
            8
        ))),
    );
    libc::printf(
        c"%zu %g %g\n".as_ptr() as *const libc::c_char,
        (pile).size(),
        (*(pile).element(0_usize)).lanes[(2) as usize],
        (*(pile).element(3_usize)).lanes[(0) as usize],
    );
    print_13(::libcc2rs::Vector::from(::libcc2rs::simd!(
        _mm_clmulepi64_si128(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_set_epi64x(3, 5)))).into(),
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_set_epi64x(7, 9)))).into(),
            1
        )
    )));
    let mut half: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> =
        ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_cvtps_ph(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_setr_ps(
                (1_f32) as _,
                (0.5_f32) as _,
                (-2_i32 as f32) as _,
                (65504_f32) as _
            ))))
            .into(),
            0
        )));
    print_13(half);
    libc::printf(
        c"%g\n".as_ptr() as *const libc::c_char,
        ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_cvtph_ps(((half).clone()).into()))).lanes
            [(3) as usize] as f64,
    );
    libc::printf(
        c"%u %u %u %d\n".as_ptr() as *const libc::c_char,
        ::libcc2rs::simd!(_lzcnt_u32(1)) as u32,
        __tzcnt_u32_8(8_u32),
        __blsr_u32_9(12_u32),
        __bsrd_0(1000),
    );
    libc::printf(
        c"%x %x %llx\n".as_ptr() as *const libc::c_char,
        __rold_3(2147483649_u32, 4),
        __rolw_2(32769_u16, 1) as i32,
        __bswapq_1((1) as i64),
    );
    let mut length: i32 = ::libcc2rs::simd!(_mm_cmpistri(
        (_mm_loadu_si128_5(
            (c"hello, world!!!".as_ptr()
                as *const ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>),
        ))
        .into(),
        (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_set1_epi8(119)))).into(),
        0
    )) as i32;
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        length,
        ::libcc2rs::simd!(_mm_testz_si128(
            ((half).clone()).into(),
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_setzero_si128()))).into()
        )) as i32,
        ::libcc2rs::simd!(_mm_comilt_ss(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_set_ss((1_f32) as _)))).into(),
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_set_ss((2_f32) as _)))).into()
        )) as i32,
    );
    print_13(::libcc2rs::Vector::from(::libcc2rs::simd!(
        _mm_insert_epi16(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_setzero_si128()))).into(),
            65535,
            3
        )
    )));
    let mut sel: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> =
        ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_cmp_ps(
            ((rows[0_usize]).clone()).into(),
            ((rows[1_usize]).clone()).into(),
            17
        )));
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        ::libcc2rs::simd!(_mm_movemask_ps(((sel).clone()).into())) as i32,
        ::libcc2rs::simd!(_mm_extract_epi16(((half).clone()).into(), 3)) as i32,
    );
    let mut t0: u64 = ::libcc2rs::simd!(_rdtsc()) as u64;
    let mut t1: u64 = ::libcc2rs::simd!(_rdtsc()) as u64;
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        ((t1) >= (t0)) as i32,
    );
    let mut twice : FnPtr<fn(::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> ,) -> ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> > = FnPtr::<fn(::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> ,) -> ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> >::new ( | mut x : ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> , | -> ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> { unsafe { return ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_add_pd(((x ).clone()).into(), ((x ).clone()).into()))) ;
} } ) ;
    libc::printf(
        c"%g\n".as_ptr() as *const libc::c_char,
        ::libcc2rs::simd!(_mm_cvtsd_f64(
            (twice.call(::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_set1_pd(
                (21_f64) as _
            ))),))
            .into()
        )) as f64,
    );
    let mut shifted: [f64; 2] = [0_f64; 2];
    _mm_storeu_pd_4(
        shifted.as_mut_ptr(),
        ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_castsi128_pd(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_slli_epi64(
                (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_set1_epi64x(1)))).into(),
                62
            ))))
            .into()
        ))),
    );
    libc::printf(
        c"%g\n".as_ptr() as *const libc::c_char,
        shifted[(0) as usize],
    );
    0
}
pub unsafe fn allocator_allocate_15(
    self_: LvalueRef<CxxAllocator<libc::c_char>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut libc::c_char {
    let self_ = self_.as_ptr() as *mut CxxAllocator<libc::c_char>;
    return <CxxAllocator<libc::c_char> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_16(
    self_: LvalueRef<CxxAllocator<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32> {
    let self_ =
        (self_.as_ptr() as *mut CxxAllocator<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>);
    return <CxxAllocator<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32> > as Cpp17Allocator>::allocate((self_ ).bind_lvalue(),  n  ) ;
}
pub unsafe fn allocator_max_size_17(_a0: LvalueRef<Const<CxxAllocator<libc::c_char>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<libc::c_char>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<libc::c_char>() as u64) as usize;
}
pub unsafe fn allocator_max_size_18(
    _a0: LvalueRef<Const<CxxAllocator<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>>>,
) -> usize {
    let _a0 =
        (_a0.as_ptr() as *const CxxAllocator<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>);
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(
        (::std::mem::size_of::<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>() as u64),
    ) as usize;
}
pub unsafe fn allocator_construct_19(
    _a0: LvalueRef<CxxAllocator<libc::c_char>>,
    mut object: *mut libc::c_char,
    args: LvalueRef<Const<libc::c_char>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<libc::c_char>;
    let args = args.as_ptr() as *const libc::c_char;
    {
        let __p: *mut libc::c_char = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_20(
    _a0: LvalueRef<CxxAllocator<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>>,
    mut object: *mut ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>,
    args: LvalueRef<Const<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>>,
) {
    let _a0 =
        (_a0.as_ptr() as *mut CxxAllocator<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>);
    let args = (args.as_ptr() as *const ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>);
    {
        let __p: *mut ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32> =
            (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_21(
    _a0: LvalueRef<CxxAllocator<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>>,
    mut object: *mut ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>,
    args: RvalueRef<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>,
) {
    let _a0 =
        (_a0.as_ptr() as *mut CxxAllocator<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>);
    let args = (args.as_ptr() as *mut ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>);
    {
        let __p: *mut ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32> =
            (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_22(
    _a0: LvalueRef<CxxAllocator<libc::c_char>>,
    mut object: *mut libc::c_char,
    args: RvalueRef<libc::c_char>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<libc::c_char>;
    let args = args.as_ptr() as *mut libc::c_char;
    {
        let __p: *mut libc::c_char = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_destroy_23(
    _a0: LvalueRef<CxxAllocator<libc::c_char>>,
    mut object: *mut libc::c_char,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<libc::c_char>;
}
pub unsafe fn allocator_destroy_24(
    _a0: LvalueRef<CxxAllocator<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>>,
    mut object: *mut ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>,
) {
    let _a0 =
        (_a0.as_ptr() as *mut CxxAllocator<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>);
}
pub unsafe fn __cpp2rust_init_globals() {}
