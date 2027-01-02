extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn __bsrd_0(mut a: i32) -> i32 {
    return 31 - (a as u32).leading_zeros() as i32;
}
pub fn __bswapq_1(mut a: i64) -> i64 {
    return ((a as u64).swap_bytes()) as i64;
}
pub fn __rolw_2(mut a: u16, mut count: i32) -> u16 {
    return (((a as i32) << (count & 15)) | ((a as i32) >> (-count & 15))) as u16;
}
pub fn __rold_3(mut a: u32, mut count: i32) -> u32 {
    return (a << (count & 31)) | (a >> (-count & 31));
}
pub fn _mm_storeu_pd_4(mut p: Ptr<f64>, value: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>) {
    let value: Value<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(value));
    {
        let mut __tmp_0 = { (p).to_any() };
        (__tmp_0).memcpy(
            &((value.as_pointer()).to_any()),
            (::std::mem::size_of::<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>()),
        );
        (__tmp_0).clone()
    };
}
pub fn _mm_loadu_si128_5(
    mut p: Ptr<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>,
) -> ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> {
    let result: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        <Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>>::default();
    {
        let mut __tmp_1 = { (result.as_pointer()).to_any() };
        (__tmp_1).memcpy(
            &((p).to_any()),
            (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>()),
        );
        (__tmp_1).clone()
    };
    return (*result.borrow()).clone();
}
pub fn _mm_store_si128_6(
    mut p: Ptr<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>,
    value: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
) {
    let value: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(value));
    {
        let mut __tmp_2 = { (p).to_any() };
        (__tmp_2).memcpy(
            &((value.as_pointer()).to_any()),
            (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>()),
        );
        (__tmp_2).clone()
    };
}
pub fn _mm256_loadu_si256_7(
    mut p: Ptr<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>,
) -> ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> {
    let result: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> =
        <Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>>::default();
    {
        let mut __tmp_3 = { (result.as_pointer()).to_any() };
        (__tmp_3).memcpy(
            &((p).to_any()),
            (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>()),
        );
        (__tmp_3).clone()
    };
    return (*result.borrow()).clone();
}
pub fn __tzcnt_u32_8(mut a: u32) -> u32 {
    return if a != 0 {
        ((a).trailing_zeros() as i32) as u32
    } else {
        32_u32
    };
}
pub fn __blsr_u32_9(mut a: u32) -> u32 {
    return a & ((a).wrapping_sub(1_u32));
}
pub fn operator_add_10(mut a: Vec8, mut b: Vec8) -> Vec8 {
    return {
        let __v: Value<Vec8> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Vec8::constructor_2(
            __v.as_pointer(),
            ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_add_ps(
                (a.v.clone()).into(),
                (b.v.clone()).into()
            ))),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn operator_mul_11(mut a: Vec8, mut b: Vec8) -> Vec8 {
    return {
        let __v: Value<Vec8> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Vec8::constructor_2(
            __v.as_pointer(),
            ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_mul_ps(
                (a.v.clone()).into(),
                (b.v.clone()).into()
            ))),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(32)]
#[byte_align(32)]
pub struct Vec8 {
    #[offset(0)]
    #[byte_size(32)]
    pub v: ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>,
}
impl Vec8 {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, x: ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>) {
        let x: Value<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>> = Rc::new(RefCell::new(x));
        field!(this, v).write((*x.borrow()).clone());
    }
    pub fn constructor_3(this: Ptr<Self>, mut x: f32) {
        field!(this, v).write(::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_set1_ps(
            (x) as _
        ))));
    }
    pub fn operator_add_assign(this: LvalueRef<Self>, mut o: Vec8) -> LvalueRef<Vec8> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            ({
                let __rhs = { operator_add_10({ (*this.upgrade().deref()).clone() }, o) };
                this.write(__rhs);
                this
            })
            .clone(),
        );
    }
    pub fn sum(this: LvalueRef<Const<Self>>) -> f32 {
        let this = this.const_cast();
        let lo: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> =
            Rc::new(RefCell::new(::libcc2rs::Vector::from(::libcc2rs::simd!(
                _mm256_castps256_ps128((field!(this, v).cloned()).into())
            ))));
        let hi: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> =
            Rc::new(RefCell::new(::libcc2rs::Vector::from(::libcc2rs::simd!(
                _mm256_extractf128_ps((field!(this, v).cloned()).into(), 1)
            ))));
        let __rhs = ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_add_ps(
            ((*lo.borrow()).clone()).into(),
            ((*hi.borrow()).clone()).into()
        )));
        (*lo.borrow_mut()) = __rhs;
        let __rhs = ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_hadd_ps(
            ((*lo.borrow()).clone()).into(),
            ((*lo.borrow()).clone()).into()
        )));
        (*lo.borrow_mut()) = __rhs;
        let __rhs = ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_hadd_ps(
            ((*lo.borrow()).clone()).into(),
            ((*lo.borrow()).clone()).into()
        )));
        (*lo.borrow_mut()) = __rhs;
        return ::libcc2rs::simd!(_mm_cvtss_f32(((*lo.borrow()).clone()).into())) as f32;
    }
}
impl Default for Vec8 {
    fn default() -> Self {
        {
            Vec8 {
                v: ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_setzero_ps())),
            }
        }
    }
}
pub fn rotate_12(
    x: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
) -> ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> {
    let x: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(x));
    return ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_or_si128(
        (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_slli_epi32(
            ((*x.borrow()).clone()).into(),
            7
        ))))
        .into(),
        (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_srli_epi32(
            ((*x.borrow()).clone()).into(),
            25
        ))))
        .into()
    )));
}
pub fn print_13(v: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>) {
    let v: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(v));
    let b: Value<Box<[u8]>> = Rc::new(RefCell::new((0..16).map(|_| 0_u8).collect::<Box<[u8]>>()));
    {
        _mm_store_si128_6(
            b.decay()
                .reinterpret_cast::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>(),
            { (*v.borrow()).clone() },
        )
    };
    {
        let __begin1: Value<Ptr<u8>> = Rc::new(RefCell::new(b.decay()));
        let __end1: Value<Ptr<u8>> = Rc::new(RefCell::new(b.decay().offset((16_i64) as isize)));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut x: i32 = ((*__begin1.borrow()).read()) as i32;
            printf!(b"%02x", x);
        }
    }
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
}
pub fn count_14(data: LvalueRef<Const<CxxVector<i8>>>, mut c: i8) -> i32 {
    let data = data.const_cast();
    let mut total: i32 = 0;
    let mut i: usize = 0_usize;
    let needle: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> = Rc::new(RefCell::new(
        ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_set1_epi8((c) as _))),
    ));
    'loop_: while { (i).wrapping_add(32_usize) } <= { (*data.upgrade().deref()).size() } {
        'for_body: {
            let block: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> =
                Rc::new(RefCell::new({
                    _mm256_loadu_si256_7(
                        ({ (*data.upgrade().deref()).element(i) })
                            .reinterpret_cast::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>(
                            ),
                    )
                }));
            total += ({
                (::libcc2rs::simd!(_mm256_movemask_epi8(
                    (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_cmpeq_epi8(
                        ((*block.borrow()).clone()).into(),
                        ((*needle.borrow()).clone()).into()
                    ))))
                    .into()
                )) as i32) as u32
            })
            .count_ones() as i32;
        }
        i = { (i).wrapping_add(32_usize) };
    }
    'loop_: while { i } < { (*data.upgrade().deref()).size() } {
        'for_body: {
            total +=
                ({ (({ (*data.upgrade().deref()).element(i) }).read()) as i32 } == { c as i32 })
                    as i32;
        }
        i.prefix_inc();
    }
    return total;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let total: Value<Vec8> = Rc::new(RefCell::new(<Vec8>::default()));
    {
        let mut i: i32 = 1;
        'loop_: while i <= 4 {
            'for_body: {
                Vec8::operator_add_assign(LvalueRef::bind(total.as_pointer()), {
                    operator_mul_11(
                        {
                            let __v: Value<Vec8> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            Vec8::constructor_3(__v.as_pointer(), i as f32);
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        },
                        {
                            let __v: Value<Vec8> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            Vec8::constructor_3(__v.as_pointer(), 0.5_f32);
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        },
                    )
                });
            }
            i.prefix_inc();
        }
    }
    printf!(
        b"%g\n",
        ({ Vec8::sum(LvalueRef::bind(total.as_pointer()),) }) as f64
    );
    {
        print_13({
            rotate_12(::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_set1_epi32(
                16909188
            ))))
        })
    };
    object!(data, CxxVector<i8>, |data| CxxVector::construct(
        data.clone(),
        (100_usize, 'x' as i8)
    ));
    {
        let mut i: i32 = 0;
        'loop_: while i < 100 {
            'for_body: {
                ({ (*data.borrow()).element(i as usize) }).write('y' as i8);
            }
            i += 7;
        }
    }
    printf!(b"%d\n", {
        count_14(LvalueRef::bind(data.as_pointer()), 'y' as i8)
    });
    let rows: Value<Box<[::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>]>> =
        Rc::new(RefCell::new(Box::<
            [::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>],
        >::from([
            ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_setr_ps(
                (1_f32) as _,
                (2_f32) as _,
                (3_f32) as _,
                (4_f32) as _
            ))),
            ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_set1_ps((2_f32) as _))),
        ])));
    let __rhs = ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_div_ps(
        (((*rows.borrow())[0_usize]).clone()).into(),
        (((*rows.borrow())[1_usize]).clone()).into()
    )));
    (*rows.borrow_mut())[0_usize] = __rhs;
    printf!(
        b"%g %g\n",
        (*rows.borrow())[0_usize].lanes[(1) as usize] as f64,
        (*rows.borrow())[0_usize].lanes[(3) as usize] as f64
    );
    object!(
        mut pile,
        (CxxVector<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>),
        |pile| CxxVector::construct(
            pile,
            (
                3_usize,
                ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_set1_pd((1.25_f64) as _)))
            )
        )
    );
    {
        let mut __tmp_4 = {
            ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_round_pd(
                ((pile).element(0_usize).read()).into(),
                8
            )))
        };
        CxxVector::push_back(&mut pile, __tmp_4)
    };
    printf!(
        b"%zu %g %g\n",
        (pile).size(),
        ((pile).element(0_usize).read()).lanes[(2) as usize],
        ((pile).element(3_usize).read()).lanes[(0) as usize]
    );
    {
        print_13(::libcc2rs::Vector::from(::libcc2rs::simd!(
            _mm_clmulepi64_si128(
                (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_set_epi64x(3, 5)))).into(),
                (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_set_epi64x(7, 9)))).into(),
                1
            )
        )))
    };
    let half: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
        ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_cvtps_ph(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_setr_ps(
                (1_f32) as _,
                (0.5_f32) as _,
                (-2_i32 as f32) as _,
                (65504_f32) as _
            ))))
            .into(),
            0
        ))),
    ));
    {
        print_13({ (*half.borrow()).clone() })
    };
    printf!(
        b"%g\n",
        ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_cvtph_ps(
            ((*half.borrow()).clone()).into()
        )))
        .lanes[(3) as usize] as f64
    );
    printf!(
        b"%u %u %u %d\n",
        ::libcc2rs::simd!(_lzcnt_u32(1)) as u32,
        { __tzcnt_u32_8(8_u32,) },
        { __blsr_u32_9(12_u32,) },
        { __bsrd_0(1000,) }
    );
    printf!(
        b"%x %x %llx\n",
        { __rold_3(2147483649_u32, 4,) },
        ({ __rolw_2(32769_u16, 1,) }) as i32,
        { __bswapq_1((1) as i64,) }
    );
    let mut length: i32 = ::libcc2rs::simd!(_mm_cmpistri(
        ({
            _mm_loadu_si128_5(
                Ptr::<i8>::from_string_literal(b"hello, world!!!")
                    .reinterpret_cast::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>(),
            )
        })
        .into(),
        (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_set1_epi8(119)))).into(),
        0
    )) as i32;
    printf!(
        b"%d %d %d\n",
        length,
        {
            ::libcc2rs::simd!(_mm_testz_si128(
                ((*half.borrow()).clone()).into(),
                (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_setzero_si128()))).into()
            )) as i32
        },
        ::libcc2rs::simd!(_mm_comilt_ss(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_set_ss((1_f32) as _)))).into(),
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_set_ss((2_f32) as _)))).into()
        )) as i32
    );
    {
        print_13(::libcc2rs::Vector::from(::libcc2rs::simd!(
            _mm_insert_epi16(
                (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_setzero_si128()))).into(),
                65535,
                3
            )
        )))
    };
    let sel: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
        ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_cmp_ps(
            (((*rows.borrow())[0_usize]).clone()).into(),
            (((*rows.borrow())[1_usize]).clone()).into(),
            17
        ))),
    ));
    printf!(
        b"%d %d\n",
        { ::libcc2rs::simd!(_mm_movemask_ps(((*sel.borrow()).clone()).into())) as i32 },
        ::libcc2rs::simd!(_mm_extract_epi16(((*half.borrow()).clone()).into(), 3)) as i32
    );
    let mut t0: u64 = ::libcc2rs::simd!(_rdtsc()) as u64;
    let mut t1: u64 = ::libcc2rs::simd!(_rdtsc()) as u64;
    printf!(b"%d\n", (t1 >= t0) as i32);
    let twice : Value<FnPtr<fn(::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> ,) -> ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> > > = Rc::new(RefCell::new(FnPtr::<fn(::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> ,) -> ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> >::new ( | x : ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> , | -> ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> { { let x : Value<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> >  = Rc::new(RefCell::new(x)) ;
return ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_add_pd((( *x.borrow()  ).clone()).into(), (( *x.borrow()  ).clone()).into()))) ;
} } ) )) ;
    printf!(
        b"%g\n",
        ::libcc2rs::simd!(_mm_cvtsd_f64(
            ({
                (*twice.borrow()).call(::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_set1_pd(
                    (21_f64) as _
                ))))
            })
            .into()
        )) as f64
    );
    let shifted: Value<Box<[f64]>> =
        Rc::new(RefCell::new((0..2).map(|_| 0_f64).collect::<Box<[f64]>>()));
    {
        _mm_storeu_pd_4(
            shifted.decay(),
            ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_castsi128_pd(
                (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_slli_epi64(
                    (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_set1_epi64x(1)))).into(),
                    62
                ))))
                .into()
            ))),
        )
    };
    printf!(b"%g\n", (*shifted.borrow())[(0) as usize]);
    0
}
pub fn allocator_allocate_15(
    self_: LvalueRef<CxxAllocator<i8>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<i8> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<i8> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_16(
    self_: LvalueRef<CxxAllocator<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32> > as Cpp17Allocator>::allocate(((self_ ).clone()).bind_lvalue(),  n  ) ;
}
pub fn allocator_max_size_17(_a0: LvalueRef<Const<CxxAllocator<i8>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i8>() as u64) as usize;
}
pub fn allocator_max_size_18(
    _a0: LvalueRef<Const<CxxAllocator<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>>>,
) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(
        (::std::mem::size_of::<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>() as u64),
    ) as usize;
}
pub fn allocator_construct_19(
    _a0: LvalueRef<CxxAllocator<i8>>,
    mut object: Ptr<i8>,
    args: LvalueRef<Const<i8>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i8>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_20(
    _a0: LvalueRef<CxxAllocator<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>>,
    mut object: Ptr<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>,
    args: LvalueRef<Const<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any())
            .reinterpret_cast::<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_21(
    _a0: LvalueRef<CxxAllocator<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>>,
    mut object: Ptr<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>,
    args: RvalueRef<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any())
            .reinterpret_cast::<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_22(
    _a0: LvalueRef<CxxAllocator<i8>>,
    mut object: Ptr<i8>,
    args: RvalueRef<i8>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i8>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_destroy_23(_a0: LvalueRef<CxxAllocator<i8>>, mut object: Ptr<i8>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_24(
    _a0: LvalueRef<CxxAllocator<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>>,
    mut object: Ptr<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>,
) {
    let _a0 = _a0.as_pointer();
}
pub fn __cpp2rust_init_globals() {}
