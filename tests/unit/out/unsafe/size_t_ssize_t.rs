#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_unsigned_longarrarr_ {
    __empty: u8,
}
impl std_default_delete_unsigned_longarrarr_ {
    pub unsafe fn operator_call_3_unsigned_long(this: LvalueRef<Const<Self>>, mut p: *mut u64) {
        let this = (this.as_ptr() as *const std_default_delete_unsigned_longarrarr_);
        const _: () = assert!(
            ((::std::mem::size_of::<u64>()) > (0_usize)),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<u64>(),
                )))
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_unsigned_long_ {
    __empty: u8,
}
impl std_default_delete_unsigned_long_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut u64) {
        let this = (this.as_ptr() as *const std_default_delete_unsigned_long_);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<u64>()) > (0_usize)),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_longarrarr___true_ {
    pub pointer_: *mut u64,
}
impl std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_longarrarr___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut u64) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut u64) {
        let this = (this.as_ptr() as *mut std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_longarrarr___true_ );
        let mut deleter: std_default_delete_unsigned_longarrarr_ =
            <std_default_delete_unsigned_longarrarr_>::default();
        std_default_delete_unsigned_longarrarr_::operator_call_3_unsigned_long(
            LvalueRef::bind(&raw const deleter),
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_ {
    pub pointer_: *mut u64,
}
impl std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut u64) {
        let this = (this.as_ptr() as *mut std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_ );
        let mut deleter: std_default_delete_unsigned_long_ =
            <std_default_delete_unsigned_long_>::default();
        std_default_delete_unsigned_long_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
    pub unsafe fn __reset(this: LvalueRef<Self>, mut p: *mut u64) {
        let this = (this.as_ptr() as *mut std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_ );
        let mut old: *mut u64 = (*this).pointer_;
        (*this).pointer_ = p;
        if !((old).is_null()) {
            std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_ :: __destroy ( LvalueRef::bind(this ) , old , ) ;
        }
    }
}
impl Default for std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_ {
    fn default() -> Self {
        unsafe {
            std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_ {
                pointer_: std::ptr::null_mut(),
            }
        }
    }
}
impl std_unique_ptr_unsigned_longarrarr__std_default_delete_unsigned_longarrarr__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut u64) {
        std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_longarrarr___true_::constructor_2(&raw mut (*this).data_, p ) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_unsigned_longarrarr__std_default_delete_unsigned_longarrarr__ {
    data_: std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_longarrarr___true_,
}
impl std_unique_ptr_unsigned_longarrarr__std_default_delete_unsigned_longarrarr__ {
    pub unsafe fn operator_index(this: LvalueRef<Const<Self>>, mut i: usize) -> LvalueRef<u64> {
        let this = (this.as_ptr()
            as *const std_unique_ptr_unsigned_longarrarr__std_default_delete_unsigned_longarrarr__);
        return LvalueRef::bind(&mut (*(*this).data_.pointer_.offset((i) as isize)));
    }
}
impl Destructible for std_unique_ptr_unsigned_longarrarr__std_default_delete_unsigned_longarrarr__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr()
            as *mut std_unique_ptr_unsigned_longarrarr__std_default_delete_unsigned_longarrarr__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut u64 = (*this).data_.pointer_;
                std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_longarrarr___true_ :: __destroy ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__ {
    pub unsafe fn constructor_1_1(this: *mut Self) {
        (&raw mut (*this).data_).write(<std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_ >::default() );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__ {
    data_: std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_,
}
impl std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__ {
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<u64> {
        let this = (this.as_ptr()
            as *const std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__);
        return LvalueRef::bind(&mut (*(*this).data_.pointer_));
    }
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> *mut u64 {
        let this = (this.as_ptr()
            as *const std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__);
        return (*this).data_.pointer_;
    }
    pub unsafe fn reset(this: LvalueRef<Self>, mut p: *mut u64) {
        let this = (this.as_ptr()
            as *mut std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__);
        std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_::__reset(
            LvalueRef::bind(&raw mut (*this).data_),
            p,
        );
    }
}
impl Destructible for std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr()
            as *mut std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut u64 = (*this).data_.pointer_;
                std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_ :: __destroy ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
pub unsafe fn make_unique_0(
    __return: *mut std_unique_ptr_unsigned_longarrarr__std_default_delete_unsigned_longarrarr__,
    mut size: usize,
) {
    std_unique_ptr_unsigned_longarrarr__std_default_delete_unsigned_longarrarr__::constructor_3_1(
        __return,
        Box::leak((0..size).map(|_| 0_u64).collect::<Box<[u64]>>()).as_mut_ptr(),
    );
    return;
}
pub unsafe fn add_sizes_1(mut a: usize, mut b: usize) -> usize {
    return (a).wrapping_add(b);
}
pub unsafe fn take_ulong_2(mut x: u64) -> u64 {
    return x;
}
pub unsafe fn sub_signed_3(mut a: isize, mut b: isize) -> isize {
    return ((a) - (b));
}
pub unsafe fn size_t_in_rules_4() {
    let mut s: [usize; 2] = [1_usize, 2_usize];
    swap(
        ((&mut s[(0) as usize] as *mut usize).cast::<u64>()).bind_lvalue(),
        ((&mut s[(1) as usize] as *mut usize).cast::<u64>()).bind_lvalue(),
    );
    let mut a: usize = 1_usize;
    let mut b: usize = 2_usize;
    swap(
        ((&mut a as *mut usize).cast::<u64>()).bind_lvalue(),
        ((&mut b as *mut usize).cast::<u64>()).bind_lvalue(),
    );
    assert!((((s[(0) as usize]) == (2_usize)) && ((a) == (2_usize))));
    let mut src: [i32; 3] = [1, 2, 3];
    let mut dst: [usize; 3] = [0_usize; 3];
    {
        temporary!(__tmp_0: *mut i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_1: *mut i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_2: *mut u64 = ZeroInitialization::zero_init());
        {
            let mut __v: *mut u64 = ZeroInitialization::zero_init();
            {
                let __first = (temporary!(__tmp_0 = src.as_mut_ptr()))
                    .bind_parameter_object()
                    .as_ptr();
                let __last = (temporary!(__tmp_1 = src.as_mut_ptr().offset((3) as isize)))
                    .bind_parameter_object()
                    .as_ptr();
                let __out = (temporary!(__tmp_2 = (dst.as_mut_ptr() as *mut usize).cast::<u64>()))
                    .bind_parameter_object()
                    .as_ptr();
                while NotEqualComparable::is_not_equal(
                    __first.bind_lvalue_const(),
                    __last.bind_lvalue_const(),
                ) {
                    <u64 as AssignableFrom<_>>::assign_from(
                        Indirection::indirection(__out.bind_lvalue_const()),
                        Indirection::indirection(__first.bind_lvalue_const()),
                    );
                    PrefixIncrement::prefix_increment(__first.bind_lvalue());
                    PrefixIncrement::prefix_increment(__out.bind_lvalue());
                }
                Constructor::construct((&raw mut __v), (__out.bind_rvalue(),));
            };
        }
    };
    assert!(((dst[(2) as usize]) == (3_usize)));
    let mut ar: [u64; 3] = ([1_u64, 2_u64, 3_u64]);
    object!(ar2, ([u64; 3]), |ar2| Constructor::construct(
        (ar2),
        ((&raw const *(&mut ar)).bind_lvalue_const(),)
    ));
    {
        for __i in 0..3 {
            assign!((ar2)[__i] = (ar)[__i]);
        }
    };
    object!(ar3, ([u64; 3]), |ar3| for __i in 0..3 {
        Constructor::construct(
            &raw mut (*(ar3))[__i],
            ((&raw mut (ar2)[__i]).bind_rvalue(),),
        );
    });
    {
        for __i in 0..3 {
            assign!((ar3)[__i] = RvalueRef((ar)[__i]));
        }
    };
    assert!((((ar3)[1]) == (2_u64)));
    let mut mx: usize = ((<u64>::MAX) as usize);
    let mut mn: usize = ((<u64>::MIN) as usize);
    assert!(((mx) > (mn)));
    let mut m: Map<u64, (u64, u64)> = Map::new();
    let _dtor_m = DestroyGuard::new(&raw mut m);
    (*(m).subscript_move((&mut (1_u64)), || 0_u64)) = 2_u64;
    let mut key: usize = 3_usize;
    (*(m).subscript_move(((&mut key as *mut usize).cast::<u64>()), || 0_u64)) = 4_u64;
    assert!(
        (NotEqualComparable::is_not_equal(
            (&mut ((m).find((&1_u64)))).bind_lvalue_const(),
            (&mut ((m).end())).bind_lvalue_const()
        ))
    );
    {
        temporary!(__tmp_3: BidirectionalIterator<(u64, u64)> = ZeroInitialization::zero_init());
        assert!(
            (((*Indirection::indirection(
                (temporary!(__tmp_3 = (m).begin())).bind_lvalue_const()
            )
            .as_ptr())
            .0) == (1_u64))
        )
    };
    object!(m2, (Map<u64, (u64, u64)>), |m2| Constructor::construct(
        (m2),
        ((&raw mut (m)).bind_rvalue(),)
    ));
    assert!((((m2).len()) == (2_usize)));
    let mut p: (u64, u64) = ((1 as u64), (2 as u64));
    assert!(((*(p).get_mut::<0>()) == (1_u64)));
    object!(p2, ((u64, u64)), |p2| Constructor::construct(
        (p2),
        ((&mut (((3), (4)))).bind_rvalue(),)
    ));
    let mut pi: (i32, i32) = ((5), (6));
    object!(p3, ((u64, u64)), |p3| Constructor::construct(
        (p3),
        ((&mut pi).bind_lvalue_const(),)
    ));
    AssignableFrom::assign_from((&mut p).bind_lvalue(), (&mut pi).bind_lvalue_const()).as_ptr();
    AssignableFrom::assign_from((&mut p).bind_lvalue(), (&mut (((7), (8)))).bind_rvalue()).as_ptr();
    assert!((((((p).0) == (7_u64)) && (((p2).1) == (4_u64))) && (((p3).0) == (5_u64))));
    object!(
        ua,
        (std_unique_ptr_unsigned_longarrarr__std_default_delete_unsigned_longarrarr__),
        |ua| make_unique_0(ua, 3_usize,)
    );
    ( * ((std_unique_ptr_unsigned_longarrarr__std_default_delete_unsigned_longarrarr__ :: operator_index ( LvalueRef::bind(&raw const ua ) , 1_usize , ) ).as_ptr() as *mut u64 ) ) = 4_u64 ;
    assert!((( ( ( * ((std_unique_ptr_unsigned_longarrarr__std_default_delete_unsigned_longarrarr__ :: operator_index ( LvalueRef::bind(&raw const ua ) , 1_usize , ) ).as_ptr() as *mut u64 ) ) ) == ( 4_u64 ) ) ));
    object!(
        u,
        std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__::constructor_1_1()
    );
    std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__::reset(
        LvalueRef::bind(&raw mut u),
        (Box::leak(Box::new((3_usize as u64))) as *mut u64),
    );
    let mut up: *mut usize =
        (std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__::get(LvalueRef::bind(
            &raw const u,
        )) as *mut u64)
            .cast::<usize>();
    assert!((( ( ( ( * up ) ) == ( 3_usize ) ) ) && ( ( ( ( * ((std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__ :: operator_deref ( LvalueRef::bind(&raw const u ) , ) ).as_ptr() as *mut u64 ) ) ) == ( 3_u64 ) ) ) ));
    object!(v, (CxxVector<u64>), |v| Constructor::construct(
        (v),
        ((3_usize),)
    ));
    CxxVector::resize((&mut v).bind_lvalue(), (5_usize));
    {
        temporary!(__tmp_4: RandomAccessIterator<u64> = ZeroInitialization::zero_init());
        CxxVector::erase(
            (&mut v).bind_lvalue(),
            (temporary!(
                __tmp_4,
                Constructor::construct(
                    (&raw mut __tmp_4),
                    ((&mut ((v).begin())).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
        )
    };
    object!(v2, (CxxVector<u64>), |v2| {
        temporary!(__tmp_5: *mut i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_6: *mut i32 = ZeroInitialization::zero_init());
        {
            Constructor::construct((v2), ());
            let mut __pos = (*(v2)).end();
            CxxVector::<u64, CxxAllocator<u64>>::insert_iterators(
                (v2).bind_lvalue(),
                ParameterObject::bind(&raw mut __pos),
                (temporary!(__tmp_5 = src.as_mut_ptr())).bind_parameter_object(),
                (temporary!(__tmp_6 = src.as_mut_ptr().offset((3) as isize)))
                    .bind_parameter_object(),
            );
        }
    });
    assert!(((((v).size()) == (4_usize)) && ((*(v2).element((1_usize))) == (2_u64))));
    let mut k: usize = 9_usize;
    CxxVector::push_back((&mut v).bind_lvalue(), (k as u64));
    &mut *CxxVector::emplace_back((&mut v).bind_lvalue(), (k as u64));
    {
        temporary!(__tmp_7: RandomAccessIterator<u64> = ZeroInitialization::zero_init());
        temporary!(__tmp_8: RandomAccessIterator<u64> = ZeroInitialization::zero_init());
        {
            let __it = (temporary!(__tmp_7 = (v).begin()))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(__tmp_8 = (v).end()))
                .bind_parameter_object()
                .as_ptr();
            while NotEqualComparable::is_not_equal(
                __it.bind_lvalue_const(),
                __last.bind_lvalue_const(),
            ) {
                <u64 as AssignableFrom<_>>::assign_from(
                    Indirection::indirection(__it.bind_lvalue_const()),
                    (&(k as u64)).bind_lvalue_const(),
                );
                PrefixIncrement::prefix_increment(__it.bind_lvalue());
            }
        }
    };
    swap(
        (&mut *(v).element((0_usize))).bind_lvalue(),
        ((&mut k as *mut usize).cast::<u64>()).bind_lvalue(),
    );
    let mut big: usize = {
        temporary!(__tmp_9: u64 = ZeroInitialization::zero_init());
        (({
            temporary!(__tmp_9 = (k as u64));
            (*{
                let __a: *const _ = (&mut *(v).element((1_usize)));
                let __b: *const _ = (&mut __tmp_9);
                if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                    __b
                } else {
                    __a
                }
            })
        }) as usize)
    };
    let elem: *mut usize = &mut *(&raw mut (*(v).element((2_usize)))).cast::<usize>();
    (*elem) = k;
    k = ((*(v).back()) as usize);
    (m2).emplace(map_emplace_constructed::<
        (u64, u64),
        CxxAllocator<(u64, u64)>,
        _,
        _,
    >((
        <LvalueRef<u64>>::bind(&mut *(&raw mut k).cast::<u64>()),
        <LvalueRef<u64>>::bind(&mut *(&raw mut k).cast::<u64>()),
    )));
    {
        temporary!(__tmp_10: BidirectionalIterator<(u64, u64)> = ZeroInitialization::zero_init());
        assert!(
            ((((*Indirection::indirection(
                (temporary!(__tmp_10 = (m2).find((&(k as u64))))).bind_lvalue_const()
            )
            .as_ptr())
            .1) as usize)
                == (k))
        )
    };
    (*(m2).subscript((&(k as u64)), || 0_u64)) = (big as u64);
    let mv: *mut usize =
        &mut *(&raw mut (*(m2).subscript((&(k as u64)), || 0_u64))).cast::<usize>();
    (*mv) = 1_usize;
    ar3[(0_usize)] = (k as u64);
    k = (ar3[(1_usize)] as usize);
    let mut pk: (u64, u64) = ((k as u64), (k as u64));
    (pk).0 = (k as u64);
    (*((std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__::operator_deref(
        LvalueRef::bind(&raw const u),
    ))
    .as_ptr() as *mut u64)) = (k as u64);
    ( * ((std_unique_ptr_unsigned_longarrarr__std_default_delete_unsigned_longarrarr__ :: operator_index ( LvalueRef::bind(&raw const ua ) , 0_usize , ) ).as_ptr() as *mut u64 ) ) = ( k as u64 ) ;
    object!(v3, (CxxVector<u64>), |v3| Constructor::construct(
        (v3),
        (
            (&mut (CxxInitializerList::new((&mut ([(k as u64), (k as u64),]) as *const u64), 2)))
                .bind_parameter_object(),
        )
    ));
    {
        temporary!(__tmp_11: RandomAccessIterator<u64> = ZeroInitialization::zero_init());
        CxxVector::insert(
            (&mut v3).bind_lvalue(),
            (temporary!(
                __tmp_11,
                Constructor::construct(
                    (&raw mut __tmp_11),
                    ((&mut ((v3).begin())).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (k as u64),
        )
    };
    CxxVector::resize_value(
        (&mut v3).bind_lvalue(),
        (5_usize),
        (&mut (k as u64)).bind_lvalue_const(),
    );
    {
        temporary!(__tmp_13: RandomAccessIterator<u64> = ZeroInitialization::zero_init());
        temporary!(__tmp_14: RandomAccessIterator<u64> = ZeroInitialization::zero_init());
        temporary!(__tmp_12: RandomAccessIterator<u64> = ZeroInitialization::zero_init());
        assert!(
            (NotEqualComparable::is_not_equal(
                (temporary!(__tmp_12, {
                    let __it = (temporary!(__tmp_13 = (v3).begin()))
                        .bind_parameter_object()
                        .as_ptr();
                    let __last = (temporary!(__tmp_14 = (v3).end()))
                        .bind_parameter_object()
                        .as_ptr();
                    while NotEqualComparable::is_not_equal(
                        __it.bind_lvalue_const(),
                        __last.bind_lvalue_const(),
                    ) && !Cpp17EqualityComparable::is_equal(
                        Indirection::indirection(__it.bind_lvalue_const()),
                        (&(k as u64)).bind_lvalue_const(),
                    ) {
                        PrefixIncrement::prefix_increment(__it.bind_lvalue());
                    }
                    Constructor::construct((&raw mut __tmp_12), (__it.bind_rvalue(),));
                }))
                .bind_lvalue_const(),
                (&mut ((v3).end())).bind_lvalue_const()
            ))
        )
    };
    assert!((((((v3).size()) == (5_usize)) && ((big) >= (k))) && ((((pk).1) as usize) == (k))));
    object!(
        ci,
        (RandomAccessIterator<u64>),
        |ci| Constructor::construct((ci), ((&mut ((v).begin())).bind_lvalue_const(),))
    );
    assert!(
        ((*((Indirection::indirection((&mut ci).bind_lvalue_const())).as_ptr() as *const u64))
            == (9_u64))
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut n: usize = (::std::mem::size_of::<i32>() as usize).wrapping_add(4_usize);
    assert!(((n) == ((::std::mem::size_of::<i32>() as usize).wrapping_add(4_usize))));
    let mut ul: u64 = 10_u64;
    let mut sz: usize = 20_usize;
    let mut mixed: usize = ((sz as u64).wrapping_add(ul) as usize);
    assert!(((mixed) == (30_usize)));
    assert!(((sz) > (ul as usize)));
    assert!(((ul as usize) < (sz)));
    assert!((!((sz) == (ul as usize))));
    let mut chain: usize = ((((sz as u64).wrapping_add(ul)).wrapping_add(5_u64))
        .wrapping_add((::std::mem::size_of::<i64>() as u64)) as usize);
    assert!(
        ((chain)
            == (((((20) + (10)) + (5)) as usize)
                .wrapping_add((::std::mem::size_of::<i64>() as usize))))
    );
    let mut acc: usize = 100_usize;
    acc = ((acc as u64).wrapping_add((::std::mem::size_of::<f64>() as u64))) as usize;
    acc = (acc).wrapping_mul(2_usize);
    acc = ((acc as u64).wrapping_sub(ul)) as usize;
    assert!(
        ((acc)
            == (((((100_usize).wrapping_add((::std::mem::size_of::<f64>() as usize))) as usize)
                .wrapping_mul(2_usize) as usize)
                .wrapping_sub(10_usize)))
    );
    sz = (sz).wrapping_add(1_usize);
    assert!(((sz) == (21_usize)));
    let mut fr: usize = add_sizes_1(
        ((::std::mem::size_of::<i32>() as u64).wrapping_add((sz as u64)) as usize),
        (ul as usize),
    );
    assert!(
        ((fr)
            == (((::std::mem::size_of::<i32>() as usize).wrapping_add(21_usize) as usize)
                .wrapping_add(10_usize)))
    );
    let mut fr2: u64 = take_ulong_2((sz as u64));
    assert!(((fr2) == (21_u64)));
    let mut lo: usize = (({
        temporary!(__tmp_15: u64 = ZeroInitialization::zero_init());
        temporary!(__tmp_16: u64 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_15 = (sz as u64));
            temporary!(__tmp_16 = (::std::mem::size_of::<i64>() as u64).wrapping_add(ul));
            (*{
                let __a: *const _ = (&mut __tmp_15);
                let __b: *const _ = (&mut __tmp_16);
                if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) {
                    __b
                } else {
                    __a
                }
            })
        }
    }) as usize);
    let mut hi: usize = (({
        temporary!(__tmp_17: u64 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_17 = (::std::mem::size_of::<i32>() as u64).wrapping_add((sz as u64)));
            (*{
                let __a: *const _ = (&mut __tmp_17);
                let __b: *const _ = (&mut ul);
                if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                    __b
                } else {
                    __a
                }
            })
        }
    }) as usize);
    assert!(((lo) == ((::std::mem::size_of::<i64>() as usize).wrapping_add(10_usize))));
    assert!(((hi) == ((::std::mem::size_of::<i32>() as usize).wrapping_add(21_usize))));
    let mut bound: usize = (({
        temporary!(__tmp_18: u64 = ZeroInitialization::zero_init());
        temporary!(__tmp_19: u64 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_18 = (sz as u64));
            temporary!(__tmp_19 = (4_usize as u64));
            (*{
                let __a: *const _ = (&mut __tmp_18);
                let __b: *const _ = (&mut __tmp_19);
                if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) {
                    __b
                } else {
                    __a
                }
            })
        }
    }) as usize);
    assert!(((bound) == (4_usize)));
    let mut data: [i32; 8] = [0_i32; 8];
    let mut count: usize = (::std::mem::size_of::<[i32; 8]>() as usize)
        .wrapping_div((::std::mem::size_of::<i32>() as usize));
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (count)) {
            'for_body: {
                data[(i)] = (((i).wrapping_mul(2_usize)) as i32);
            }
            i.postfix_inc();
        }
    }
    let mut total: usize = 0_usize;
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (count)) {
            'for_body: {
                total = (total).wrapping_add((data[(i)] as usize));
            }
            i.postfix_inc();
        }
    }
    assert!(((total) == (56_usize)));
    let mut cond: usize = (if ((sz) > (ul as usize)) {
        (sz as u64).wrapping_add((::std::mem::size_of::<i32>() as u64))
    } else {
        ul
    } as usize);
    assert!(((cond) == ((21_usize).wrapping_add((::std::mem::size_of::<i32>() as usize)))));
    let mut arr: [usize; 4] = [0_usize, 1_usize, 2_usize, 3_usize];
    let mut idx: usize = (if ((::std::mem::size_of::<i32>()) > (2_usize)) {
        2
    } else {
        0
    } as usize);
    assert!(((arr[(idx)]) == (2_usize)));
    let mut s1: isize = 5_isize;
    let mut s2: isize = 12_isize;
    let mut sd: isize = sub_signed_3(s1, s2);
    assert!(((sd) == (-7_i32 as isize)));
    assert!(((sd) < (0_isize)));
    let mut l: i64 = 3_i64;
    let mut sm: isize = (((s2 as i64) + (l)) as isize);
    assert!(((sm) == (15_isize)));
    assert!(((sm) > (l as isize)));
    let mut smin: isize = {
        temporary!(__tmp_20: i64 = ZeroInitialization::zero_init());
        temporary!(__tmp_21: i64 = ZeroInitialization::zero_init());
        (({
            temporary!(__tmp_20 = (sd as i64));
            temporary!(__tmp_21 = (sm as i64));
            (*{
                let __a: *const _ = (&mut __tmp_20);
                let __b: *const _ = (&mut __tmp_21);
                if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) {
                    __b
                } else {
                    __a
                }
            })
        }) as isize)
    };
    let mut smax: isize = {
        temporary!(__tmp_22: i64 = ZeroInitialization::zero_init());
        temporary!(__tmp_23: i64 = ZeroInitialization::zero_init());
        (({
            temporary!(__tmp_22 = (sd as i64));
            temporary!(__tmp_23 = (sm as i64));
            (*{
                let __a: *const _ = (&mut __tmp_22);
                let __b: *const _ = (&mut __tmp_23);
                if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                    __b
                } else {
                    __a
                }
            })
        }) as isize)
    };
    assert!(((smin) == (-7_i32 as isize)));
    assert!(((smax) == (15_isize)));
    let mut delta: isize = ((sz as isize) - (ul as isize));
    assert!(((delta) == (11_isize)));
    let mut a64: i64 = 100_i64;
    let mut b: isize = 30_isize;
    a64 -= (b as i64);
    assert!(((a64) == (70_i64)));
    a64 += (b as i64);
    assert!(((a64) == (100_i64)));
    let mut c: isize = (-20_i32 as isize);
    a64 -= (c as i64);
    assert!(((a64) == (120_i64)));
    assert!(((((n).wrapping_rem(7_usize)) as i32) == (1)));
    let mx: usize = 5_usize;
    let mut mins: [usize; 4] = {
        temporary!(__tmp_24: u64 = ZeroInitialization::zero_init());
        temporary!(__tmp_25: u64 = ZeroInitialization::zero_init());
        temporary!(__tmp_26: u64 = ZeroInitialization::zero_init());
        temporary!(__tmp_27: u64 = ZeroInitialization::zero_init());
        [
            0_usize,
            (({
                temporary!(__tmp_24 = 1_u64);
                temporary!(__tmp_25 = (mx as u64));
                (*{
                    let __a: *const _ = (&mut __tmp_24);
                    let __b: *const _ = (&mut __tmp_25);
                    if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const())
                    {
                        __b
                    } else {
                        __a
                    }
                })
            }) as usize),
            (({
                temporary!(__tmp_26 = (mx as u64));
                temporary!(__tmp_27 = ((mx).wrapping_sub(3_usize) as u64));
                (*{
                    let __a: *const _ = (&mut __tmp_26);
                    let __b: *const _ = (&mut __tmp_27);
                    if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const())
                    {
                        __b
                    } else {
                        __a
                    }
                })
            }) as usize),
            mx,
        ]
    };
    assert!(((mins[(1) as usize]) == (1_usize)));
    assert!(((mins[(2) as usize]) == (2_usize)));
    let mut pr: (u64, i32) = ((sz as u64), (1));
    assert!((((pr).0) == (21_u64)));
    let sizes: [usize; 4] = [1_usize, 2_usize, 3_usize, 4_usize];
    let mut sizes_end: *const usize =
        ((sizes).as_ptr().add((sizes).len()) as *const u64).cast::<usize>();
    assert!(
        ((((sizes_end as usize)
            .wrapping_sub(sizes.as_ptr() as usize)
            .cast_signed()
            / ::std::mem::size_of::<usize>().cast_signed()) as i64)
            == (4_i64))
    );
    assert!(((*(sizes_end.offset(-((1) as isize)))) == (4_usize)));
    let mut set: ::libc::fd_set = std::mem::zeroed::<::libc::fd_set>();
    libc::FD_ZERO((&mut set as *mut ::libc::fd_set));
    libc::FD_SET((3), (&mut set as *mut ::libc::fd_set));
    assert!((libc::FD_ISSET((3), ((&mut set as *mut ::libc::fd_set).cast_const())) as i32 != 0));
    (*libcc2rs::cpp2rust_errno_unsafe()) = 42;
    assert!(((*libcc2rs::cpp2rust_errno_unsafe()) == (42)));
    assert!(((u32::from_be((u32::to_be((7_u32))))) == (7_u32)));
    size_t_in_rules_4();
    return 0;
}
pub struct OrphanRuleMarker;
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(u64, u64)>,
        (LvalueRef<u64>, LvalueRef<u64>),
        OrphanRuleMarker,
    > for (u64, u64)
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<(u64, u64)>>,
        p: *mut (u64, u64),
        __args: (LvalueRef<u64>, LvalueRef<u64>),
    ) {
        let (args_2, args_3) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<(u64, u64)>);
        let args_2 = (args_2.as_ptr() as *mut u64);
        let args_3 = (args_3.as_ptr() as *mut u64);
        &({
            let __p: *mut (u64, u64) = (p as *mut ::libc::c_void).cast();
            (__p).write(((*args_2), (*args_3)));
            __p
        });
    }
}
impl MoveAssignable for std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__::move_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_unique_ptr_unsigned_longarrarr__std_default_delete_unsigned_longarrarr__
{
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_unsigned_longarrarr__std_default_delete_unsigned_longarrarr__::move_assign is never defined"
        )
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
