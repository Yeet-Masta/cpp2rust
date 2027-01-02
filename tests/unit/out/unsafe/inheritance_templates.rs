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
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct A {
    pub a: i32,
    pub name: Vec<libc::c_char>,
}
impl A {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut a: i32,
        n: ParameterObject<Vec<libc::c_char>>,
    ) {
        let n = n.as_ptr() as *mut Vec<libc::c_char>;
        (&raw mut (*this).a).write(a);
        (&raw mut (*this).name).write((*n).clone());
    }
    pub unsafe fn id(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const A;
        return (*this).a;
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<A>) {
        let _a0 = _a0.as_ptr() as *mut A;
        (&raw mut (*this).a).write((*_a0).a);
        (&raw mut (*this).name).write(std::mem::replace(&mut (*_a0).name, vec![0]));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct B {
    pub __base: A,
    pub b: i32,
}
impl B {
    pub unsafe fn constructor_1(this: *mut Self, mut x: i32) {
        {
            temporary!(__tmp_0: Vec<libc::c_char> = ZeroInitialization::zero_init());
            A::constructor_1(
                &raw mut (*this).__base,
                x,
                ParameterObject::bind(temporary!(
                    __tmp_0 = std::slice::from_raw_parts(
                        c"B".as_ptr(),
                        (0..).take_while(|&i| *(c"B".as_ptr()).add(i) != 0).count() + 1
                    )
                    .to_vec()
                )),
            )
        };
        (&raw mut (*this).b).write((x) * (2));
    }
    pub unsafe fn id(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const B;
        return ((A::id(LvalueRef::bind(&raw const (*this).__base))) * (100)) + ((*this).b);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<B>) {
        let _a0 = _a0.as_ptr() as *mut B;
        A::constructor_4(&raw mut (*this).__base, RvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).b).write((*_a0).b);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct C {
    pub __base: B,
    pub a: i32,
}
impl C {
    pub unsafe fn constructor_1(this: *mut Self) {
        B::constructor_1(&raw mut (*this).__base, 7);
        (&raw mut (*this).a).write(3);
    }
    pub unsafe fn both(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const C;
        return (((*this).a) * (1000)) + ((*this).__base.__base.a);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<C>) {
        let _a0 = _a0.as_ptr() as *mut C;
        B::constructor_4(&raw mut (*this).__base, RvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).a).write((*_a0).a);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct P {
    pub x: i32,
    pub y: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Q {
    pub __base: P,
    pub z: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Q2 {
    pub __base: P,
    pub z: i32,
    pub w: i32,
}
impl Q2 {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Q2 {
    fn default() -> Self {
        unsafe {
            Q2 {
                __base: <P>::default(),
                z: 5,
                w: 6,
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Empty {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct F {
    pub __base: EmptyBase<Empty>,
    pub v: i32,
}
pub unsafe fn up_1(mut c: *mut C) -> *mut A {
    return base_ptr!(c, __base.__base) as *mut A;
}
pub unsafe fn sum_2(mut p: *const P) -> i32 {
    return if !(p).is_null() {
        ((*p).x) + ((*p).y)
    } else {
        -1_i32
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Base_int_ {
    pub v: i32,
}
impl Base_int_ {
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const Base_int_;
        return (*this).v;
    }
    pub unsafe fn twice(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut Base_int_;
        return (Base_int_::get(LvalueRef::bind((this).cast_const())))
            + (Base_int_::get(LvalueRef::bind((this).cast_const())));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Base_double_ {
    pub v: f64,
}
impl Base_double_ {
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.as_ptr() as *const Base_double_;
        return (*this).v;
    }
    pub unsafe fn twice(this: LvalueRef<Self>) -> f64 {
        let this = this.as_ptr() as *mut Base_double_;
        return (Base_double_::get(LvalueRef::bind((this).cast_const())))
            + (Base_double_::get(LvalueRef::bind((this).cast_const())));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Der_int_ {
    pub __base: Base_int_,
}
impl Der_int_ {
    pub unsafe fn thrice(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut Der_int_;
        return (Base_int_::twice(LvalueRef::bind(&raw mut (*this).__base))) + ((*this).__base.v);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Der_double_ {
    pub __base: Base_double_,
}
impl Der_double_ {
    pub unsafe fn thrice(this: LvalueRef<Self>) -> f64 {
        let this = this.as_ptr() as *mut Der_double_;
        return (Base_double_::twice(LvalueRef::bind(&raw mut (*this).__base)))
            + ((*this).__base.v);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(c, C::constructor_1());
    libc::printf(
        c"%d %d %d %s\n".as_ptr() as *const libc::c_char,
        B::id(LvalueRef::bind(&raw const c.__base)),
        C::both(LvalueRef::bind(&raw const c)),
        A::id(LvalueRef::bind(&raw const c.__base.__base)),
        (c.__base.__base.name).as_ptr(),
    );
    let mut a: *mut A = up_1(&mut c as *mut C);
    (*a).a = 9;
    {
        let __s = ::std::slice::from_raw_parts(c"!".as_ptr(), libc::strlen(c"!".as_ptr())).to_vec();
        ((*a).name).append_chars(&__s);
    };
    libc::printf(
        c"%d %d %s %d\n".as_ptr() as *const libc::c_char,
        B::id(LvalueRef::bind(&raw const c.__base)),
        C::both(LvalueRef::bind(&raw const c)),
        (c.__base.__base.name).as_ptr(),
        (*(derived_ptr!(a, C, __base.__base) as *mut C)).a,
    );
    let mut n: *mut A = up_1(std::ptr::null_mut());
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        ((n).is_null()) as i32,
    );
    let mut q: Q = Q {
        __base: P { x: 1, y: 2 },
        z: 3,
    };
    let mut r: Q = Q {
        __base: P { x: 4, y: 5 },
        z: 6,
    };
    let mut t: Q2 = Q2 {
        __base: P { x: 1, y: 1 },
        z: 5,
        w: 6,
    };
    libc::printf(
        c"%d %d %d %d\n".as_ptr() as *const libc::c_char,
        (q.__base.x) + (q.z),
        (r.__base.y) + (r.z),
        sum_2(&q.__base as *const P),
        ((t.__base.x) + (t.z)) + (t.w),
    );
    let mut arr: [Q; 3] = [
        Q {
            __base: P { x: 1, y: 2 },
            z: 3,
        },
        Q {
            __base: P { x: 4, y: 5 },
            z: 6,
        },
        Q {
            __base: P { x: 7, y: 8 },
            z: 9,
        },
    ];
    let mut s: i32 = 0;
    {
        let mut __begin1: *mut Q = arr.as_mut_ptr();
        let mut __end1: *mut Q = arr.as_mut_ptr().offset((3_i64) as isize);
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let e: *mut Q = &mut (*__begin1);
            let p: *mut P = &mut (*e).__base;
            s += ((*p).x) * ((*p).y);
            (*p).x.postfix_inc();
        }
    }
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        s,
        arr[(2) as usize].__base.x,
    );
    object!(v, CxxVector<Q>, |v| Constructor::construct(v, (2_usize,)));
    (*(v).element(1_usize)).__base.x = 8;
    (*(v).element(1_usize)).z = 2;
    let mut pp: *mut P = &mut (*(v).element(1_usize)).__base as *mut P;
    (*pp).y = 3;
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        sum_2((pp).cast_const()),
        (*(derived_ptr!(pp, Q, __base) as *mut Q)).z,
    );
    let mut sl: P = (*(v).element(1_usize)).__base;
    sl.x = 100;
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        sl.x,
        (*(v).element(1_usize)).__base.x,
    );
    let mut f: F = <F>::default();
    f.v = 3;
    let e: *mut Empty = &mut (*(&raw const f.__base).cast_mut().cast::<Empty>());
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, f.v);
    let mut d: Der_int_ = <Der_int_>::default();
    d.__base.v = 5;
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        Der_int_::thrice(LvalueRef::bind(&raw mut d)),
    );
    let mut dd: Der_double_ = <Der_double_>::default();
    dd.__base.v = 1.5_f64;
    libc::printf(
        c"%.1f\n".as_ptr() as *const libc::c_char,
        Der_double_::thrice(LvalueRef::bind(&raw mut dd)),
    );
    let mut h: *mut C = {
        let __p: *mut C = Box::leak(Box::new(<C>::zero_init()));
        C::constructor_1(__p);
        __p
    };
    let mut ha: *mut A = base_ptr!(h, __base.__base) as *mut A;
    (*ha).a = 1;
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        C::both(LvalueRef::bind(&raw const (*(h).cast_const()))),
    );
    {
        let __p = h;
        if !__p.is_null() {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    object!(cc, C::constructor_1());
    let ca: *const A = &cc.__base.__base;
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        A::id(LvalueRef::bind(&raw const (*ca))),
    );
    let mut c2: C = c.clone();
    let _dtor_c2 = DestroyGuard::new(&raw mut c2);
    c2.__base.__base.a = 50;
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        c.__base.__base.a,
        c2.__base.__base.a,
    );
    assign!(c2 = c);
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, c2.__base.__base.a);
    assign!(c2 = RvalueRef(c));
    libc::printf(
        c"%s\n".as_ptr() as *const libc::c_char,
        (c2.__base.__base.name).as_ptr(),
    );
    0
}
pub unsafe fn allocator_allocate_3(
    self_: LvalueRef<CxxAllocator<Q>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut Q {
    let self_ = self_.as_ptr() as *mut CxxAllocator<Q>;
    return <CxxAllocator<Q> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_4(_a0: LvalueRef<Const<CxxAllocator<Q>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Q>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<Q>() as u64) as usize;
}
pub unsafe fn allocator_construct_5(_a0: LvalueRef<CxxAllocator<Q>>, mut object: *mut Q) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Q>;
    {
        let __p: *mut Q = (object as *mut ::libc::c_void).cast();
        (__p).write(<Q>::default());
        __p
    };
}
pub unsafe fn allocator_destroy_6(_a0: LvalueRef<CxxAllocator<Q>>, mut object: *mut Q) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Q>;
}
impl Constructor<()> for Q {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
