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
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Two__lambda_at_lambda_overload_set_cpp_19_12____lambda_at_lambda_overload_set_cpp_20_12__
{
    pub __base: FnPtr<fn(i32) -> i32>,
    pub __base_1: FnPtr<fn(f64) -> f64>,
}
impl Two__lambda_at_lambda_overload_set_cpp_19_12____lambda_at_lambda_overload_set_cpp_20_12__ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut a: FnPtr<fn(i32) -> i32>,
        mut b: FnPtr<fn(f64) -> f64>,
    ) {
        (&raw mut (*this).__base).write(a.copy_from());
        (&raw mut (*this).__base_1).write(b.copy_from());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, CopyAssignable, MoveAssignable)]
pub struct Over__lambda_at_lambda_overload_set_cpp_23_10____lambda_at_lambda_overload_set_cpp_27_10___Plain_
{
    pub __base: FnPtr<fn(i32) -> i32>,
    pub __base_1: FnPtr<fn(*mut Vec<libc::c_char>, LvalueRef<Const<Vec<libc::c_char>>>)>,
    pub __base_2: Plain,
}
impl Over__lambda_at_lambda_overload_set_cpp_23_10____lambda_at_lambda_overload_set_cpp_27_10___Plain_ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Over__lambda_at_lambda_overload_set_cpp_23_10____lambda_at_lambda_overload_set_cpp_27_10___Plain_ >, ) { let _a0 = (_a0.as_ptr() as *mut Over__lambda_at_lambda_overload_set_cpp_23_10____lambda_at_lambda_overload_set_cpp_27_10___Plain_ ); (&raw mut (*this).__base).write(( * _a0 ) . __base .move_from() ); (&raw mut (*this).__base_1).write(( * _a0 ) . __base_1 .move_from() ); (&raw mut (*this).__base_2).write(( * _a0 ) . __base_2 ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Over__lambda_at_lambda_overload_set_cpp_32_10____lambda_at_lambda_overload_set_cpp_32_44__
{
    pub __base: FnPtr<Generic>,
    pub __base_1: FnPtr<fn(*const libc::c_char) -> libc::c_char>,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Over__lambda_at_lambda_overload_set_cpp_35_10____lambda_at_lambda_overload_set_cpp_35_44__
{
    pub __base: FnPtr<fn(i32) -> i32>,
    pub __base_1: FnPtr<fn(f64) -> i32>,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Over__lambda_at_lambda_overload_set_cpp_19_12__ {
    pub __base: FnPtr<fn(i32) -> i32>,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Plain {
    __empty: u8,
}
impl Plain {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut c: libc::c_char) -> i32 {
        let this = (this.as_ptr() as *const Plain);
        return ((c as i32) + (1));
    }
}
pub unsafe fn call_0(
    f: LvalueRef<Const<Over__lambda_at_lambda_overload_set_cpp_23_10____lambda_at_lambda_overload_set_cpp_27_10___Plain_ >>,
    mut x: i32,
) -> i32 {
    let f = (f.as_ptr() as *const Over__lambda_at_lambda_overload_set_cpp_23_10____lambda_at_lambda_overload_set_cpp_27_10___Plain_ );
    return (*f).__base.call(x);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut base: i32 = 10;
    let mut pre: Vec<libc::c_char> = std::slice::from_raw_parts(
        (c"p:".as_ptr()),
        (0..).take_while(|&i| *(c"p:".as_ptr()).add(i) != 0).count() + 1,
    )
    .to_vec();
    let _dtor_pre = DestroyGuard::new(&raw mut pre);
    let mut a: FnPtr<fn(i32) -> i32> = FnPtr::<fn(i32) -> i32>::new(|mut i: i32| -> i32 {
        unsafe {
            return ((i) * (2));
        }
    });
    let mut b: FnPtr<fn(f64) -> f64> = lambda!(
        {
            let base: i32 = base;
        },
        |mut d: f64| -> f64 {
            return ((d) + (base as f64));
        }
    );
    object!(two, Two__lambda_at_lambda_overload_set_cpp_19_12____lambda_at_lambda_overload_set_cpp_20_12__::constructor_1(a .copy_from() , b .copy_from() ));
    libc::printf(
        c"%d %g\n".as_ptr() as *const libc::c_char,
        (two.__base.call(4)),
        (two.__base_1.call(1.5_f64)),
    );
    let mut o : Over__lambda_at_lambda_overload_set_cpp_23_10____lambda_at_lambda_overload_set_cpp_27_10___Plain_ = Over__lambda_at_lambda_overload_set_cpp_23_10____lambda_at_lambda_overload_set_cpp_27_10___Plain_ { __base : lambda! ( { let base : *mut i32 = & mut base ;
} , | mut i : i32 , | -> i32 { ( * base ) += i ;
return ( * base ) ;
} ) .move_from() , __base_1 : lambda! ( { let pre : Vec<libc::c_char> = (pre ).clone() ;
} , | __return: *mut Vec<libc::c_char> , s: LvalueRef<Const<Vec<libc::c_char> >>, | { let s = (s.as_ptr() as *const Vec<libc::c_char> ); __return .write ( {let mut __s = ((pre ).clone()); __s.append_chars((( * s ) ).chars()); __s} ) ;
return ;
;
} ) .move_from() , __base_2 : <Plain >::default() , } ;
    let _dtor_o = DestroyGuard::new(&raw mut o);
    {
        temporary!(__tmp_1: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_0: Vec<libc::c_char> = ZeroInitialization::zero_init());
        libc::printf(
            c"%d %s %d\n".as_ptr() as *const libc::c_char,
            (o.__base.call(5)),
            ((*temporary!(
                __tmp_0,
                ({
                    temporary!(
                        __tmp_1 = std::slice::from_raw_parts(
                            (c"x".as_ptr()),
                            (0..).take_while(|&i| *(c"x".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec()
                    );
                    o.__base_1
                        .call(&raw mut __tmp_0, LvalueRef::bind(&mut __tmp_1))
                })
            ))
            .as_ptr()),
            (Plain::operator_call(
                LvalueRef::bind(&raw const o.__base_2),
                ('a' as libc::c_char),
            )),
        )
    };
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (base),
        (call_0(LvalueRef::bind(&o), 1)),
    );
    let mut copy : Over__lambda_at_lambda_overload_set_cpp_23_10____lambda_at_lambda_overload_set_cpp_27_10___Plain_ = o .clone() ;
    let _dtor_copy = DestroyGuard::new(&raw mut copy);
    {
        temporary!(__tmp_3: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_2: Vec<libc::c_char> = ZeroInitialization::zero_init());
        libc::printf(
            c"%d %s\n".as_ptr() as *const libc::c_char,
            (copy.__base.call(2)),
            ((*temporary!(
                __tmp_2,
                ({
                    temporary!(
                        __tmp_3 = std::slice::from_raw_parts(
                            (c"y".as_ptr()),
                            (0..).take_while(|&i| *(c"y".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec()
                    );
                    copy.__base_1
                        .call(&raw mut __tmp_2, LvalueRef::bind(&mut __tmp_3))
                })
            ))
            .as_ptr()),
        )
    };
    let mut g : Over__lambda_at_lambda_overload_set_cpp_32_10____lambda_at_lambda_overload_set_cpp_32_44__ = Over__lambda_at_lambda_overload_set_cpp_32_10____lambda_at_lambda_overload_set_cpp_32_44__ { __base : lambda! ( Generic , { } , | mut x : f64 , | -> usize { return ::std::mem::size_of::<f64>() ;
} ) .move_from() , __base_1 : FnPtr::<fn(*const libc::c_char ,) -> libc::c_char >::new ( | mut s : *const libc::c_char , | -> libc::c_char { unsafe { return ( * s . offset ( ( 0 ) as isize ) ) ;
} } ) .move_from() , } ;
    libc::printf(
        c"%d %c\n".as_ptr() as *const libc::c_char,
        (g.__base.spec::<fn(f64) -> usize>(0).call(1_f64) as i32),
        (g.__base_1.call(c"hey".as_ptr()) as i32),
    );
    let mut n: i32 = 0;
    let mut m : Over__lambda_at_lambda_overload_set_cpp_35_10____lambda_at_lambda_overload_set_cpp_35_44__ = Over__lambda_at_lambda_overload_set_cpp_35_10____lambda_at_lambda_overload_set_cpp_35_44__ { __base : lambda! ( { let n : i32 = n ;
} , | mut _a0 : i32 , | -> i32 { return ( * n .prefix_inc() ) ;
} ) .move_from() , __base_1 : FnPtr::<fn(f64 ,) -> i32 >::new ( | mut _a0 : f64 , | -> i32 { unsafe { return 0 ;
} } ) .move_from() , } ;
    m.__base.call(1);
    m.__base.call(1);
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (m.__base.call(1)),
        (n),
    );
    temporary!(__tmp_4: Over__lambda_at_lambda_overload_set_cpp_19_12__ = ZeroInitialization::zero_init());
    let ref_: *const Over__lambda_at_lambda_overload_set_cpp_19_12__ = temporary!(
        __tmp_4 = Over__lambda_at_lambda_overload_set_cpp_19_12__ {
            __base: a.copy_from(),
        }
    );
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        ((*ref_).__base.call(21)),
    );
    let as_base: *const FnPtr<fn(i32) -> i32> = &(*ref_).__base;
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        ((*as_base).call(3)),
    );
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
