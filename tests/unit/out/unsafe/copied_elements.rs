#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut in_place_index_0: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Id {
    pub v: u32,
}
impl Id {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut x: u32) {
        (&raw mut (*this).v).write(x);
    }
}
impl Default for Id {
    fn default() -> Self {
        unsafe { Id { v: 0_u32 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Res {
    pub id: Id,
    pub name: Vec<libc::c_char>,
}
impl Res {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Res>) {
        let _a0 = _a0.as_ptr() as *mut Res;
        (&raw mut (*this).id).write((*_a0).id);
        (&raw mut (*this).name).write(std::mem::replace(&mut (*_a0).name, vec![0]));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).id).write(<Id>::default());
        (&raw mut (*this).name).write(vec![0]);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, MoveAssignable)]
pub struct Vec_Res_ {
    pub ptr: *mut Res,
    pub size: usize,
}
impl Vec_Res_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<Vec_Res_>>) {
        let o = o.as_ptr() as *const Vec_Res_;
        this.write(<Vec_Res_>::default());
        assign!((*this) = *o);
    }
    pub unsafe fn make(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_ptr() as *mut Vec_Res_;
        (*this).ptr =
            (c_malloc((n as u64).wrapping_mul(::std::mem::size_of::<Res>() as u64) as usize))
                as *mut Res;
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (n) {
                'for_body: {
                    {
                        let __p: *mut Res = ((&mut (*(*this).ptr.offset((i) as isize)) as *mut Res)
                            as *mut ::libc::c_void)
                            .cast();
                        Res::constructor_1(__p);
                        __p
                    };
                }
                i.prefix_inc();
            }
        }
        (*this).size = n;
    }
}
impl CopyAssignable for Vec_Res_ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        o: LvalueRef<Const<Vec_Res_>>,
    ) -> LvalueRef<Vec_Res_> {
        let this = this.as_ptr() as *mut Vec_Res_;
        let o = o.as_ptr() as *const Vec_Res_;
        if ((this).cast_const()) == (o) {
            return LvalueRef::bind(&mut (*this));
        }
        (*this).ptr = (c_malloc(
            ((*o).size as u64).wrapping_mul(::std::mem::size_of::<Res>() as u64) as usize,
        )) as *mut Res;
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < ((*o).size) {
                'for_body: {
                    {
                        let __p: *mut Res = ((&mut (*(*this).ptr.offset((i) as isize)) as *mut Res)
                            as *mut ::libc::c_void)
                            .cast();
                        (__p).write((*(*o).ptr.offset((i) as isize)).clone());
                        __p
                    };
                }
                i.postfix_inc();
            }
        }
        (*this).size = (*o).size;
        return LvalueRef::bind(&mut (*this));
    }
}
impl Destructible for Vec_Res_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Vec_Res_;
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < ((*this).size) {
                'for_body: {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(
                        (*this).ptr.offset((i) as isize),
                    ));
                }
                i.postfix_inc();
            }
        }
        c_free((*this).ptr as *mut ::libc::c_void);
    }
}
impl Default for Vec_Res_ {
    fn default() -> Self {
        unsafe {
            Vec_Res_ {
                ptr: std::ptr::null_mut(),
                size: 0_usize,
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Slice {
    pub ptr: *mut Res,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Copier_Res_ {
    pub ptr: *mut Res,
}
impl Copier_Res_ {
    pub unsafe fn copy(
        this: LvalueRef<Self>,
        o: LvalueRef<Const<Copier_Res_>>,
        mut i: i32,
    ) -> *mut Res {
        let this = this.as_ptr() as *mut Copier_Res_;
        let o = o.as_ptr() as *const Copier_Res_;
        return Box::leak(Box::new((*(*o).ptr.offset((i) as isize)).clone())) as *mut Res;
    }
    pub unsafe fn copy2(this: LvalueRef<Self>, mut p: *mut Res) -> *mut Res {
        let this = this.as_ptr() as *mut Copier_Res_;
        return Box::leak(Box::new((*p).clone())) as *mut Res;
    }
}
pub unsafe fn c1_2(o: LvalueRef<Const<Slice>>, mut i: i32) -> *mut Res {
    let o = o.as_ptr() as *const Slice;
    return Box::leak(Box::new((*(*o).ptr.offset((i) as isize)).clone())) as *mut Res;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        let mut r: [Res; 2] = ZeroInitialization::zero_init();
        for __tmp_0 in 0..2 {
            Res::constructor_1(&raw mut (*&raw mut r)[__tmp_0]);
        }
        let _dtor_r = DestroyGuard::new(&raw mut r);
        {
            let mut __s =
                ::std::slice::from_raw_parts(c"q".as_ptr(), libc::strlen(c"q".as_ptr())).to_vec();
            __s.push(0);
            (r[(1) as usize].name) = __s;
        };
        let mut v: Slice = Slice {
            ptr: r.as_mut_ptr(),
        };
        let mut t: Copier_Res_ = Copier_Res_ {
            ptr: r.as_mut_ptr(),
        };
        let mut a: *mut Res = c1_2(LvalueRef::bind(&v), 1);
        let mut b: *mut Res = {
            let _o: *const Copier_Res_ = &t;
            Copier_Res_::copy(LvalueRef::bind(&raw mut t), LvalueRef::bind(_o), 1)
        };
        let mut c: *mut Res = Copier_Res_::copy2(
            LvalueRef::bind(&raw mut t),
            r.as_mut_ptr().offset((1) as isize),
        );
        libc::printf(
            c"%s%s%s\n".as_ptr() as *const libc::c_char,
            ((*a).name).as_ptr(),
            ((*b).name).as_ptr(),
            ((*c).name).as_ptr(),
        );
        {
            let __p = a;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        {
            let __p = b;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        {
            let __p = c;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
    let mut a: Vec_Res_ = <Vec_Res_>::default();
    let _dtor_a = DestroyGuard::new(&raw mut a);
    Vec_Res_::make(LvalueRef::bind(&raw mut a), 2_usize);
    {
        let mut __s =
            ::std::slice::from_raw_parts(c"x".as_ptr(), libc::strlen(c"x".as_ptr())).to_vec();
        __s.push(0);
        ((*a.ptr.offset((0) as isize)).name) = __s;
    };
    {
        let mut __s =
            ::std::slice::from_raw_parts(c"yy".as_ptr(), libc::strlen(c"yy".as_ptr())).to_vec();
        __s.push(0);
        ((*a.ptr.offset((1) as isize)).name) = __s;
    };
    (*a.ptr.offset((1) as isize)).id.v = 4_u32;
    object!(b, Vec_Res_::constructor_2(LvalueRef::bind(&a)));
    {
        let __s = ::std::slice::from_raw_parts(c"!".as_ptr(), libc::strlen(c"!".as_ptr())).to_vec();
        ((*b.ptr.offset((0) as isize)).name).append_chars(&__s);
    };
    libc::printf(
        c"%s %s %s %u\n".as_ptr() as *const libc::c_char,
        ((*a.ptr.offset((0) as isize)).name).as_ptr(),
        ((*b.ptr.offset((0) as isize)).name).as_ptr(),
        ((*b.ptr.offset((1) as isize)).name).as_ptr(),
        (*b.ptr.offset((1) as isize)).id.v,
    );
    0
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_0);
}
