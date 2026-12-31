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
pub struct itimerspec {
    pub it_interval: ::libc::timespec,
    pub it_value: ::libc::timespec,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union sigval {
    pub sival_int: i32,
    pub sival_ptr: *mut ::libc::c_void,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_Complexarrarr_ {
    __empty: u8,
}
impl std_default_delete_Complexarrarr_ {
    pub unsafe fn operator_call_3_struct_Complex(
        this: LvalueRef<Const<Self>>,
        mut p: *mut Complex,
    ) {
        let this = (this.as_ptr() as *const std_default_delete_Complexarrarr_);
        const _: () = assert!(
            ((::std::mem::size_of::<Complex>()) > (0_usize)),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<Complex>(),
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
pub struct std_default_delete_intarrarr_ {
    __empty: u8,
}
impl std_default_delete_intarrarr_ {
    pub unsafe fn operator_call_3_int(this: LvalueRef<Const<Self>>, mut p: *mut i32) {
        let this = (this.as_ptr() as *const std_default_delete_intarrarr_);
        const _: () = assert!(
            ((::std::mem::size_of::<i32>()) > (0_usize)),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<i32>(),
                )))
            }
        };
    }
}
impl std___unique_ptr_data_Complex_ptr__std_default_delete_Complexarrarr___true_ {
    pub unsafe fn constructor_4_1(
        this: *mut Self,
        mut p: *mut Complex,
        _a1: LvalueRef<std___unique_ptr_data_Complex_ptr__std_default_delete_Complexarrarr___true_>,
        mut _a2: TrueType,
    ) {
        let _a1 = (_a1.as_ptr()
            as *mut std___unique_ptr_data_Complex_ptr__std_default_delete_Complexarrarr___true_);
        (&raw mut (*this).pointer_).write(p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_Complex_ptr__std_default_delete_Complexarrarr___true_ {
    pub pointer_: *mut Complex,
}
impl std___unique_ptr_data_Complex_ptr__std_default_delete_Complexarrarr___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut Complex) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut Complex) {
        let this = (this.as_ptr()
            as *mut std___unique_ptr_data_Complex_ptr__std_default_delete_Complexarrarr___true_);
        let mut deleter: std_default_delete_Complexarrarr_ =
            <std_default_delete_Complexarrarr_>::default();
        std_default_delete_Complexarrarr_::operator_call_3_struct_Complex(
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
pub struct std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_ {
    pub pointer_: *mut i32,
}
impl std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut i32) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut i32) {
        let this = (this.as_ptr()
            as *mut std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_);
        let mut deleter: std_default_delete_intarrarr_ = <std_default_delete_intarrarr_>::default();
        std_default_delete_intarrarr_::operator_call_3_int(LvalueRef::bind(&raw const deleter), p);
    }
}
impl std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut Complex) {
        std___unique_ptr_data_Complex_ptr__std_default_delete_Complexarrarr___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__ {
    data_: std___unique_ptr_data_Complex_ptr__std_default_delete_Complexarrarr___true_,
}
impl std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__>,
    ) {
        let other = (other.as_ptr()
            as *mut std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__);
        std___unique_ptr_data_Complex_ptr__std_default_delete_Complexarrarr___true_::constructor_4_1(&raw mut (*this).data_, std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__::release ( LvalueRef::bind(&raw mut ( * other ) ) , ) , LvalueRef::bind(& mut ( * other ) . data_ ), TrueType ) ;
    }
    pub unsafe fn operator_index(this: LvalueRef<Const<Self>>, mut i: usize) -> LvalueRef<Complex> {
        let this = (this.as_ptr()
            as *const std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__);
        return LvalueRef::bind(&mut (*(*this).data_.pointer_.offset((i) as isize)));
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut Complex {
        let this = (this.as_ptr()
            as *mut std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__);
        let mut p: *mut Complex = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr()
            as *mut std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut Complex = (*this).data_.pointer_;
                std___unique_ptr_data_Complex_ptr__std_default_delete_Complexarrarr___true_::__destroy ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl std_unique_ptr_intarrarr__std_default_delete_intarrarr__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut i32) {
        std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_intarrarr__std_default_delete_intarrarr__ {
    data_: std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_,
}
impl std_unique_ptr_intarrarr__std_default_delete_intarrarr__ {
    pub unsafe fn operator_index(this: LvalueRef<Const<Self>>, mut i: usize) -> LvalueRef<i32> {
        let this =
            (this.as_ptr() as *const std_unique_ptr_intarrarr__std_default_delete_intarrarr__);
        return LvalueRef::bind(&mut (*(*this).data_.pointer_.offset((i) as isize)));
    }
}
impl Destructible for std_unique_ptr_intarrarr__std_default_delete_intarrarr__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_unique_ptr_intarrarr__std_default_delete_intarrarr__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut i32 = (*this).data_.pointer_;
                std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
pub unsafe fn make_unique_0(
    __return: *mut std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__,
    mut size: usize,
) {
    std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__::constructor_3_1(
        __return,
        Box::leak(
            (0..size)
                .map(|_| <Complex>::default())
                .collect::<Box<[Complex]>>(),
        )
        .as_mut_ptr(),
    );
    return;
}
pub unsafe fn make_unique_1(
    __return: *mut std_unique_ptr_intarrarr__std_default_delete_intarrarr__,
    mut size: usize,
) {
    std_unique_ptr_intarrarr__std_default_delete_intarrarr__::constructor_3_1(
        __return,
        Box::leak((0..size).map(|_| 0_i32).collect::<Box<[i32]>>()).as_mut_ptr(),
    );
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Complex {
    pub re: f64,
    pub img: f64,
}
pub unsafe fn Product_2(mut z1: Complex, mut z2: Complex) -> Complex {
    let mut ac: f64 = ((z1.re) * (z2.re));
    let mut bd: f64 = ((z1.img) * (z2.img));
    let mut ad: f64 = ((z1.re) * (z2.img));
    let mut bc: f64 = ((z1.img) * (z2.re));
    return Complex {
        re: ((ac) - (bd)),
        img: ((ad) + (bc)),
    };
}
pub unsafe fn Sum_3(mut z1: Complex, mut z2: Complex) -> Complex {
    let mut ac: f64 = ((z1.re) + (z2.re));
    let mut bd: f64 = ((z1.img) + (z2.img));
    return Complex { re: ac, img: bd };
}
pub unsafe fn Neg_4(mut z1: Complex) -> Complex {
    return Complex {
        re: -z1.re,
        img: -z1.img,
    };
}
pub unsafe fn fft_5(
    __return: *mut std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__,
    a: LvalueRef<std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__>,
    mut N: i32,
) {
    let a = (a.as_ptr() as *mut std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__);
    object!(
        y,
        (std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__),
        |y| make_unique_0(y, (N as usize),)
    );
    if ((N) == (1)) {
        ( * ((std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__ :: operator_index ( LvalueRef::bind(&raw const y ) , 0_usize , ) ).as_ptr() as *mut Complex ) ) = Complex { re : ( * ((std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__ :: operator_index ( LvalueRef::bind(&raw const ( * a ) ) , 0_usize , ) ).as_ptr() as *mut Complex ) ) . re , img : ( * ((std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__ :: operator_index ( LvalueRef::bind(&raw const ( * a ) ) , 0_usize , ) ).as_ptr() as *mut Complex ) ) . img , } ;
        std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__::constructor_6(
            __return,
            RvalueRef::bind(&mut y),
        );
        return;
    }
    object!(
        w,
        (std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__),
        |w| make_unique_0(w, (N as usize),)
    );
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (N)) {
            'for_body: {
                let mut alpha: f64 =
                    ((((-2_i32 as f64) * (3.141592653589793_f64)) * (i as f64)) / (N as f64));
                ( * ((std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__ :: operator_index ( LvalueRef::bind(&raw const w ) , ( i as usize ) , ) ).as_ptr() as *mut Complex ) ) = Complex { re : (alpha ).cos() , img : (alpha ).sin() , } ;
            }
            i.postfix_inc();
        }
    }
    object!(
        A0,
        (std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__),
        |A0| make_unique_0(A0, (((N) / (2)) as usize),)
    );
    object!(
        A1,
        (std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__),
        |A1| make_unique_0(A1, (((N) / (2)) as usize),)
    );
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < ((N) / (2))) {
            'for_body: {
                ( * ((std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__ :: operator_index ( LvalueRef::bind(&raw const A0 ) , ( i as usize ) , ) ).as_ptr() as *mut Complex ) ) = Complex { re : ( * ((std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__ :: operator_index ( LvalueRef::bind(&raw const ( * a ) ) , ( ( ( ( i ) * ( 2 ) ) ) as usize ) , ) ).as_ptr() as *mut Complex ) ) . re , img : ( * ((std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__ :: operator_index ( LvalueRef::bind(&raw const ( * a ) ) , ( ( ( ( i ) * ( 2 ) ) ) as usize ) , ) ).as_ptr() as *mut Complex ) ) . img , } ;
                ( * ((std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__ :: operator_index ( LvalueRef::bind(&raw const A1 ) , ( i as usize ) , ) ).as_ptr() as *mut Complex ) ) = Complex { re : ( * ((std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__ :: operator_index ( LvalueRef::bind(&raw const ( * a ) ) , ( ( ( ( ( ( i ) * ( 2 ) ) ) + ( 1 ) ) ) as usize ) , ) ).as_ptr() as *mut Complex ) ) . re , img : ( * ((std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__ :: operator_index ( LvalueRef::bind(&raw const ( * a ) ) , ( ( ( ( ( ( i ) * ( 2 ) ) ) + ( 1 ) ) ) as usize ) , ) ).as_ptr() as *mut Complex ) ) . img , } ;
            }
            i.postfix_inc();
        }
    }
    object!(
        y0,
        (std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__),
        |y0| fft_5(y0, LvalueRef::bind(&mut A0), ((N) / (2)),)
    );
    object!(
        y1,
        (std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__),
        |y1| fft_5(y1, LvalueRef::bind(&mut A1), ((N) / (2)),)
    );
    {
        let mut k: i32 = 0;
        'loop_: while ((k) < ((N) / (2))) {
            'for_body: {
                let mut yk: Complex = ({
                    let _z1: Complex  = ( * ((std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__ :: operator_index ( LvalueRef::bind(&raw const y0 ) , ( k as usize ) , ) ).as_ptr() as *mut Complex ) ) ;
                    let _z2: Complex = ({
                        let _z1: Complex  = ( * ((std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__ :: operator_index ( LvalueRef::bind(&raw const w ) , ( k as usize ) , ) ).as_ptr() as *mut Complex ) ) ;
                        let _z2: Complex  = ( * ((std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__ :: operator_index ( LvalueRef::bind(&raw const y1 ) , ( k as usize ) , ) ).as_ptr() as *mut Complex ) ) ;
                        Product_2(_z1, _z2)
                    });
                    Sum_3(_z1, _z2)
                });
                ( * ((std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__ :: operator_index ( LvalueRef::bind(&raw const y ) , ( k as usize ) , ) ).as_ptr() as *mut Complex ) ) = Complex { re : yk . re , img : yk . img , } ;
                let mut yk_n2: Complex = ({
                    let _z1: Complex  = ( * ((std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__ :: operator_index ( LvalueRef::bind(&raw const y0 ) , ( k as usize ) , ) ).as_ptr() as *mut Complex ) ) ;
                    let _z2: Complex = Neg_4(
                        ({
                            let _z1: Complex  = ( * ((std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__ :: operator_index ( LvalueRef::bind(&raw const w ) , ( k as usize ) , ) ).as_ptr() as *mut Complex ) ) ;
                            let _z2: Complex  = ( * ((std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__ :: operator_index ( LvalueRef::bind(&raw const y1 ) , ( k as usize ) , ) ).as_ptr() as *mut Complex ) ) ;
                            Product_2(_z1, _z2)
                        }),
                    );
                    Sum_3(_z1, _z2)
                });
                ( * ((std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__ :: operator_index ( LvalueRef::bind(&raw const y ) , ( ( ( ( k ) + ( ( ( N ) / ( 2 ) ) ) ) ) as usize ) , ) ).as_ptr() as *mut Complex ) ) = Complex { re : yk_n2 . re , img : yk_n2 . img , } ;
            }
            k.postfix_inc();
        }
    }
    std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__::constructor_6(
        __return,
        RvalueRef::bind(&mut y),
    );
    return;
}
pub unsafe fn magnitude_6() -> i64 {
    return (-9_i64).abs();
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut N: i32 = 4;
    object!(
        a,
        (std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__),
        |a| make_unique_0(a, (N as usize),)
    );
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (N)) {
            'for_body: {
                ( * ((std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__ :: operator_index ( LvalueRef::bind(&raw const a ) , ( i as usize ) , ) ).as_ptr() as *mut Complex ) ) = Complex { re : ( ( ( i as f64 ) ) + ( 1_f64 ) ) , img : 0_f64 , } ;
            }
            i.postfix_inc();
        }
    }
    object!(
        b,
        (std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__),
        |b| fft_5(b, LvalueRef::bind(&mut a), N,)
    );
    object!(
        reals,
        (std_unique_ptr_intarrarr__std_default_delete_intarrarr__),
        |reals| make_unique_1(reals, (N as usize),)
    );
    object!(
        imgs,
        (std_unique_ptr_intarrarr__std_default_delete_intarrarr__),
        |imgs| make_unique_1(imgs, (N as usize),)
    );
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (N)) {
            'for_body: {
                ( * ((std_unique_ptr_intarrarr__std_default_delete_intarrarr__ :: operator_index ( LvalueRef::bind(&raw const reals ) , ( i as usize ) , ) ).as_ptr() as *mut i32 ) ) = ( ( (( * ((std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__ :: operator_index ( LvalueRef::bind(&raw const b ) , ( i as usize ) , ) ).as_ptr() as *mut Complex ) ) . re ).round() ) as i32 ) ;
                ( * ((std_unique_ptr_intarrarr__std_default_delete_intarrarr__ :: operator_index ( LvalueRef::bind(&raw const imgs ) , ( i as usize ) , ) ).as_ptr() as *mut i32 ) ) = ( ( (( * ((std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__ :: operator_index ( LvalueRef::bind(&raw const b ) , ( i as usize ) , ) ).as_ptr() as *mut Complex ) ) . img ).round() ) as i32 ) ;
            }
            i.prefix_inc();
        }
    }
    assert!(
        (((*((std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
            LvalueRef::bind(&raw const reals),
            0_usize,
        ))
        .as_ptr() as *mut i32))
            == (10))
            && ((*((std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                LvalueRef::bind(&raw const imgs),
                0_usize,
            ))
            .as_ptr() as *mut i32))
                == (0))
            && ((*((std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                LvalueRef::bind(&raw const reals),
                1_usize,
            ))
            .as_ptr() as *mut i32))
                == (-2_i32))
            && ((*((std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                LvalueRef::bind(&raw const imgs),
                1_usize,
            ))
            .as_ptr() as *mut i32))
                == (2))
            && ((*((std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                LvalueRef::bind(&raw const reals),
                2_usize,
            ))
            .as_ptr() as *mut i32))
                == (-2_i32))
            && ((*((std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                LvalueRef::bind(&raw const imgs),
                2_usize,
            ))
            .as_ptr() as *mut i32))
                == (0))
            && ((*((std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                LvalueRef::bind(&raw const reals),
                3_usize,
            ))
            .as_ptr() as *mut i32))
                == (-2_i32))
            && ((*((std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                LvalueRef::bind(&raw const imgs),
                3_usize,
            ))
            .as_ptr() as *mut i32))
                == (-2_i32)))
    );
    let mut l: i64 = -5000000000_i64;
    let mut ll: i64 = -6000000000_i64;
    assert!((((l).abs()) == (5000000000_i64)));
    assert!((((ll).abs()) == (6000000000_i64)));
    let mut small: i64 = (-7_i32 as i64);
    let mut small_ll: i64 = (-8_i32 as i64);
    let mut narrowed: i32 = (((small).abs()) as i32);
    let mut narrowed_ll: i32 = (((small_ll).abs()) as i32);
    assert!(((narrowed) == (7)));
    assert!(((narrowed_ll) == (8)));
    assert!(((magnitude_6()) == (9_i64)));
    return 0;
}
impl MoveAssignable for std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_intarrarr__std_default_delete_intarrarr__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_intarrarr__std_default_delete_intarrarr__::move_assign is never defined"
        )
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
