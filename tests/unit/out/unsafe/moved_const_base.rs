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
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct SetB_int_ {
    pub s: i32,
}
impl SetB_int_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<SetB_int_>>) {
        let o = o.as_ptr() as *const SetB_int_;
        (&raw mut (*this).s).write((*o).s);
    }
    pub unsafe fn constructor_3(this: *mut Self, o: RvalueRef<SetB_int_>) {
        let o = o.as_ptr() as *mut SetB_int_;
        (&raw mut (*this).s).write((*o).s);
        (*o).s = 0_i32;
    }
}
impl CopyAssignable for SetB_int_ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        o: LvalueRef<Const<SetB_int_>>,
    ) -> LvalueRef<SetB_int_> {
        let this = this.as_ptr() as *mut SetB_int_;
        let o = o.as_ptr() as *const SetB_int_;
        (*this).s = (*o).s;
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for SetB_int_ {
    unsafe fn move_assign(this: LvalueRef<Self>, o: RvalueRef<SetB_int_>) -> LvalueRef<SetB_int_> {
        let this = this.as_ptr() as *mut SetB_int_;
        let o = o.as_ptr() as *mut SetB_int_;
        swap((&mut (*this).s).bind_lvalue(), (&mut (*o).s).bind_lvalue());
        return LvalueRef::bind(&mut (*this));
    }
}
impl Default for SetB_int_ {
    fn default() -> Self {
        unsafe { SetB_int_ { s: 0_i32 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Set {
    pub __base: SetB_int_,
}
impl Set {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Set>) {
        let _a0 = _a0.as_ptr() as *mut Set;
        SetB_int_::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
    }
    pub unsafe fn constructor_3(this: *mut Self, o: LvalueRef<Const<Set>>) {
        let o = o.as_ptr() as *const Set;
        SetB_int_::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*o).__base));
    }
    pub unsafe fn constructor_4(this: *mut Self, o: RvalueRef<Set>) {
        let o = o.as_ptr() as *mut Set;
        SetB_int_::constructor_3(&raw mut (*this).__base, RvalueRef::bind(&mut (*o).__base));
    }
}
impl Default for Set {
    fn default() -> Self {
        unsafe {
            Set {
                __base: <SetB_int_>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Gl {
    pub n: u16,
    pub a: [u16; 1],
}
impl Gl {
    pub unsafe fn second(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const Gl;
        return if ((*this).n as i32) > (1) {
            (*(*this).a.as_ptr().add((1) as usize)) as i32
        } else {
            -1_i32
        };
    }
    pub unsafe fn at1(this: LvalueRef<Const<Self>>) -> *const u16 {
        let this = this.as_ptr() as *const Gl;
        return (*this).a.as_ptr().add((1) as usize);
    }
    pub unsafe fn nth(this: LvalueRef<Const<Self>>, mut i: i32) -> i32 {
        let this = this.as_ptr() as *const Gl;
        return (*(*this).a.as_ptr().add((i) as usize)) as i32;
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: Set = <Set>::default();
    a.__base.s = 4;
    object!(b, Set::constructor_2(LvalueRef::bind(&mut a)));
    object!(c, Set::constructor_2(LvalueRef::bind(&mut a)));
    object!(d, Set::constructor_3(LvalueRef::bind(&c)));
    object!(e, Set::constructor_4(RvalueRef::bind(&mut a)));
    libc::printf(
        c"%d %d %d %d %d\n".as_ptr() as *const libc::c_char,
        a.__base.s,
        b.__base.s,
        c.__base.s,
        d.__base.s,
        e.__base.s,
    );
    assign!(d = c);
    assign!(d = RvalueRef(b));
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        d.__base.s,
        b.__base.s,
    );
    let mut buf: [u16; 3] = [2_u16, 7_u16, 9_u16];
    let mut g: *const Gl = buf.as_mut_ptr() as *const Gl;
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        Gl::second(LvalueRef::bind(&raw const (*g))),
        (*Gl::at1(LvalueRef::bind(&raw const (*g)))) as i32,
        Gl::nth(LvalueRef::bind(&raw const (*g)), 1),
    );
    0
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_0);
}
