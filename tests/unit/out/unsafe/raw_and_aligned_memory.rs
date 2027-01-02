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
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Dy {
    pub p: *mut Dy,
    pub k: i32,
}
impl Dy {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *mut Dy, mut k: i32) {
        (&raw mut (*this).p).write(p);
        (&raw mut (*this).k).write(k);
    }
}
impl Destructible for Dy {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Dy;
        libc::printf(c"~Dy%d\n".as_ptr() as *const libc::c_char, (*this).k);
    }
}
pub unsafe fn get_0() -> i32 {
    return 3;
}
pub static mut dy_1: std::cell::LazyCell<Box<Dy>> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: Box<Dy> = Box::new(ZeroInitialization::zero_init());
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                &mut **std::cell::LazyCell::force_mut(&mut *&raw mut dy_1),
            ))
        });
        __static
    }
});
unsafe fn __init_dy_1() {
    Dy::constructor_1(
        &raw mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut dy_1)),
        &raw mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut dy_1)) as *mut Dy,
        get_0(),
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Ag {
    pub s: Vec<libc::c_char>,
    pub a: *mut Ag,
}
impl Ag {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Ag>) {
        let _a0 = _a0.as_ptr() as *mut Ag;
        (&raw mut (*this).s).write(std::mem::replace(&mut (*_a0).s, vec![0]));
        (&raw mut (*this).a).write((*_a0).a);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).s).write(vec![0]);
        (&raw mut (*this).a).write(std::ptr::null_mut());
    }
}
pub static mut ag_3: std::cell::LazyCell<Ag> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: Ag = unsafe { <Ag>::zero_init() };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                std::cell::LazyCell::force_mut(&mut *&raw mut ag_3),
            ))
        });
        __static
    }
});
unsafe fn __init_ag_3() {
    {
        (&raw mut (*(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ag_3)))).s).write({
            let mut __tmp2 = std::slice::from_raw_parts(
                c"x".as_ptr(),
                (0..).take_while(|&i| *(c"x".as_ptr()).add(i) != 0).count() + 1,
            )
            .to_vec();
            __tmp2.pop();
            __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                c"y".as_ptr(),
                (0..).position(|i| *(c"y".as_ptr()).add(i) == 0).unwrap(),
            ));
            __tmp2.push(0);
            __tmp2
        });
        (&raw mut (*(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ag_3)))).a)
            .write(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ag_3)) as *mut Ag);
    };
}
#[repr(C, align(32))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Al {
    pub v: i32,
}
impl Al {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Al {
    fn default() -> Self {
        unsafe { Al { v: 7 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct SI {
    pub me: *mut SI,
    pub k: i32,
}
pub static mut si_4: std::cell::LazyCell<SI> =
    std::cell::LazyCell::new(|| unsafe { unsafe { <SI>::zero_init() } });
unsafe fn __init_si_4() {
    {
        (&raw mut (*(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut si_4)))).me)
            .write(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut si_4)) as *mut SI);
        (&raw mut (*(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut si_4)))).k).write(4);
    };
}
pub static mut arr_5: std::cell::LazyCell<[SI; 2]> =
    std::cell::LazyCell::new(|| unsafe { [<SI>::default(); 2] });
unsafe fn __init_arr_5() {
    {
        (&raw mut (*(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut arr_5))))[0]).write(
            SI {
                me: (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut arr_5))[(1) as usize]
                    as *mut SI),
                k: 1,
            },
        );
        (&raw mut (*(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut arr_5))))[1]).write(
            SI {
                me: (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut arr_5))[(0) as usize]
                    as *mut SI),
                k: 2,
            },
        );
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Node {
    pub n: Vec<libc::c_char>,
    pub up: *mut Node,
}
impl Node {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Node>) {
        let _a0 = _a0.as_ptr() as *mut Node;
        (&raw mut (*this).n).write(std::mem::replace(&mut (*_a0).n, vec![0]));
        (&raw mut (*this).up).write((*_a0).up);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).n).write(vec![0]);
        (&raw mut (*this).up).write(std::ptr::null_mut());
    }
}
pub static mut root_6: std::cell::LazyCell<Node> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: Node = Node {
            n: std::slice::from_raw_parts(
                c"root".as_ptr(),
                (0..)
                    .take_while(|&i| *(c"root".as_ptr()).add(i) != 0)
                    .count()
                    + 1,
            )
            .to_vec(),
            up: std::ptr::null_mut(),
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                std::cell::LazyCell::force_mut(&mut *&raw mut root_6),
            ))
        });
        __static
    }
});
pub static mut kid_7: std::cell::LazyCell<Node> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: Node = Node {
            n: std::slice::from_raw_parts(
                c"kid".as_ptr(),
                (0..)
                    .take_while(|&i| *(c"kid".as_ptr()).add(i) != 0)
                    .count()
                    + 1,
            )
            .to_vec(),
            up: (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut root_6)) as *mut Node),
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                std::cell::LazyCell::force_mut(&mut *&raw mut kid_7),
            ))
        });
        __static
    }
});
pub unsafe fn acc_8(a: LvalueRef<i32>, b: LvalueRef<i32>) {
    let a = a.as_ptr() as *mut i32;
    let b = b.as_ptr() as *mut i32;
    (*a) = 1;
    (*b) = 2;
    (*a) += *b;
    libc::printf(c"%d %d\n".as_ptr() as *const libc::c_char, *a, *b);
}
pub unsafe fn app_9(a: LvalueRef<Vec<libc::c_char>>, b: LvalueRef<Const<Vec<libc::c_char>>>) {
    let a = a.as_ptr() as *mut Vec<libc::c_char>;
    let b = b.as_ptr() as *const Vec<libc::c_char>;
    {
        (*a).append_chars((*b).chars());
    };
    {
        (*a).append_chars((*b).chars());
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct P {
    pub v: CxxVector<i32>,
}
impl P {
    pub unsafe fn add(this: LvalueRef<Self>, x: LvalueRef<Const<i32>>) {
        let this = this.as_ptr() as *mut P;
        let x = x.as_ptr() as *const i32;
        CxxVector::push_back((&mut (*this).v).bind_lvalue(), *x);
        CxxVector::push_back((&mut (*this).v).bind_lvalue(), *x);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<P>) {
        let _a0 = _a0.as_ptr() as *mut P;
        Constructor::construct(&raw mut (*this).v, ((&mut (*_a0).v).bind_rvalue(),));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Constructor::construct(&raw mut (*this).v, ());
    }
}
pub unsafe fn pick_10(a: LvalueRef<i32>, b: LvalueRef<i32>, mut c: bool) -> LvalueRef<i32> {
    let a = a.as_ptr() as *mut i32;
    let b = b.as_ptr() as *mut i32;
    return LvalueRef::bind(if c { a } else { b });
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    libc::printf(
        c"%d %s\n".as_ptr() as *const libc::c_char,
        (*(*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut dy_1)).p).k,
        ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut ag_3)).a).s).as_ptr(),
    );
    let mut p: *mut Al = Box::leak(Box::<Al>::new(<Al>::default())) as *mut Al;
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (*p).v,
        ((p as usize).wrapping_rem(32_usize)) as i32,
    );
    {
        let __p = p;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    let mut q: *mut i32 = Box::leak(Box::new(3)) as *mut i32;
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, *q);
    {
        let __p = q;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        (*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut si_4)).me).me).k,
        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut arr_5))[(0) as usize].me).k,
        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut arr_5))[(1) as usize].me).k,
    );
    libc::printf(
        c"%s\n".as_ptr() as *const libc::c_char,
        ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut kid_7)).up).n).as_ptr(),
    );
    let mut z: i32 = 0_i32;
    {
        let _a: *mut i32 = &mut z;
        let _b: *mut i32 = &mut z;
        acc_8(LvalueRef::bind(_a), LvalueRef::bind(_b))
    };
    let mut s: Vec<libc::c_char> = std::slice::from_raw_parts(
        c"ab".as_ptr(),
        (0..).take_while(|&i| *(c"ab".as_ptr()).add(i) != 0).count() + 1,
    )
    .to_vec();
    let _dtor_s = DestroyGuard::new(&raw mut s);
    {
        let _a: *mut Vec<libc::c_char> = &mut s;
        let _b: *const Vec<libc::c_char> = &s;
        app_9(LvalueRef::bind(_a), LvalueRef::bind(_b))
    };
    libc::printf(c"%s\n".as_ptr() as *const libc::c_char, (s).as_ptr());
    object!(pp, P::constructor_1());
    {
        temporary!(__tmp_1: [ i32 ; 1] = ZeroInitialization::zero_init());
        temporary!(__tmp_0: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        {
            CxxVector::assign_list(
                (&mut pp.v).bind_lvalue(),
                (temporary!(
                    __tmp_0 = CxxInitializerList::new(temporary!(__tmp_1 = [5,]) as *const i32, 1)
                ))
                .bind_parameter_object(),
            );
        }
    };
    CxxVector::reserve((&mut pp.v).bind_lvalue(), 9_usize);
    {
        let __object = &raw mut pp;
        let _x: *const i32 = &(*(pp.v).element(0_usize));
        P::add(LvalueRef::bind(__object), LvalueRef::bind(_x))
    };
    libc::printf(
        c"%zu %d\n".as_ptr() as *const libc::c_char,
        (pp.v).size(),
        *(pp.v).element(2_usize),
    );
    let mut a: i32 = 1;
    let mut b: i32 = 2;
    (*((pick_10(LvalueRef::bind(&mut a), LvalueRef::bind(&mut b), false)).as_ptr() as *mut i32)) =
        9;
    swap(
        ((pick_10(LvalueRef::bind(&mut a), LvalueRef::bind(&mut b), true)).as_ptr() as *mut i32)
            .bind_lvalue(),
        ((pick_10(LvalueRef::bind(&mut a), LvalueRef::bind(&mut b), false)).as_ptr() as *mut i32)
            .bind_lvalue(),
    );
    libc::printf(c"%d %d\n".as_ptr() as *const libc::c_char, a, b);
    let mut raw_: *mut ::libc::c_void =
        c_malloc((3_usize).wrapping_mul(::std::mem::size_of::<[i32; 2]>() as usize));
    let mut m: *mut [i32; 2] = raw_ as *mut [i32; 2];
    (*m.offset((1) as isize))[(1) as usize] = 6;
    (*m.offset((2) as isize))[(0) as usize] = 5;
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (*m.offset((1) as isize))[(1) as usize],
        *((*m.offset((1) as isize)).as_mut_ptr().offset((2) as isize)),
    );
    c_free(raw_);
    let mut buf: libcc2rs::Aligned<[libc::c_char; 64], libcc2rs::Align16> =
        libcc2rs::Aligned::new([0 as libc::c_char; 64]);
    let mut sp: *mut Vec<libc::c_char> = {
        let __p: *mut Vec<libc::c_char> = (buf.value.as_mut_ptr() as *mut ::libc::c_void).cast();
        (__p).write(
            std::slice::from_raw_parts(
                c"place".as_ptr(),
                (0..)
                    .take_while(|&i| *(c"place".as_ptr()).add(i) != 0)
                    .count()
                    + 1,
            )
            .to_vec(),
        );
        __p
    };
    libc::printf(
        c"%s\n".as_ptr() as *const libc::c_char,
        (*(sp).cast_const()).as_ptr(),
    );
    destroy_at_11(sp);
    let mut mm: [u128; 2] = [0; 2];
    libc::printf(
        c"%zu\n".as_ptr() as *const libc::c_char,
        ::std::mem::align_of::<[u128; 2]>(),
    );
    std::cell::LazyCell::force(&*&raw const ls_12);
    libc::printf(
        c"%s\n".as_ptr() as *const libc::c_char,
        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut ls_12))).as_ptr(),
    );
    return 0;
}
static mut __static_tmp_0: std::cell::LazyCell<Vec<libc::c_char>> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: Vec<libc::c_char> = std::slice::from_raw_parts(
                c"ext".as_ptr(),
                (0..)
                    .take_while(|&i| *(c"ext".as_ptr()).add(i) != 0)
                    .count()
                    + 1,
            )
            .to_vec();
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    std::cell::LazyCell::force_mut(&mut *&raw mut __static_tmp_0),
                ))
            });
            __static
        }
    });
static mut ls_12: std::cell::LazyCell<*const Vec<libc::c_char>> =
    std::cell::LazyCell::new(|| unsafe {
        std::cell::LazyCell::force_mut(&mut *&raw mut __static_tmp_0)
    });
pub unsafe fn allocator_operator_EqualEqual_13(
    _a0: LvalueRef<Const<CxxAllocator<i32>>>,
    _a1: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<i32>;
    return true;
}
pub unsafe fn destroy_object_14(mut location: *mut Vec<libc::c_char>) {
    {
        Destructible::destroy(ReferenceBinding::bind_lvalue(location));
    }
}
pub unsafe fn destroy_at_11(mut location: *mut Vec<libc::c_char>) {
    destroy_object_14(location);
}
pub unsafe fn allocator_allocate_15(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i32>;
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_16(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_construct_17(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: *mut i32,
    args: LvalueRef<Const<i32>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
    let args = args.as_ptr() as *const i32;
    {
        let __p: *mut i32 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_18(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: *mut i32,
    args: RvalueRef<i32>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
    let args = args.as_ptr() as *mut i32;
    {
        let __p: *mut i32 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_destroy_19(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
pub unsafe fn __cpp2rust_init_globals() {
    __init_si_4();
    __init_arr_5();
    std::cell::LazyCell::force(&*&raw const dy_1);
    __init_dy_1();
    std::cell::LazyCell::force(&*&raw const ag_3);
    __init_ag_3();
    std::cell::LazyCell::force(&*&raw const si_4);
    std::cell::LazyCell::force(&*&raw const arr_5);
    std::cell::LazyCell::force(&*&raw const root_6);
    std::cell::LazyCell::force(&*&raw const kid_7);
}
