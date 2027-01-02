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
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct A {
    pub __base: Vec<libc::c_char>,
}
impl A {
    pub unsafe fn constructor_1(
        this: *mut Self,
        s: ParameterObject<CxxInitializerList<libc::c_char>>,
    ) {
        let s = s.as_ptr() as *mut CxxInitializerList<libc::c_char>;
        {
            temporary!(__tmp_0: CxxInitializerList<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_1: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_0 = (*s).clone());
                temporary!(__tmp_1 = CxxAllocator::zero_init());
                basic_string_construct_2(
                    &raw mut (*this).__base,
                    ParameterObject::bind(&mut __tmp_0),
                    LvalueRef::bind(&mut __tmp_1),
                )
            }
        };
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<A>) {
        let _a0 = _a0.as_ptr() as *mut A;
        (&raw mut (*this).__base).write(std::mem::replace(&mut (*_a0).__base, vec![0]));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct B {
    pub __base: Vec<libc::c_char>,
}
impl B {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut p: *const libc::c_char,
        mut q: *const libc::c_char,
    ) {
        {
            temporary!(__tmp_2: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_2 = CxxAllocator::zero_init());
                basic_string_construct_3(
                    &raw mut (*this).__base,
                    p,
                    q,
                    LvalueRef::bind(&mut __tmp_2),
                )
            }
        };
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<B>) {
        let _a0 = _a0.as_ptr() as *mut B;
        (&raw mut (*this).__base).write(std::mem::replace(&mut (*_a0).__base, vec![0]));
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(a, A, |a| {
        temporary!(__tmp_4: [ libc::c_char ; 2] = ZeroInitialization::zero_init());
        temporary!(__tmp_3: CxxInitializerList<libc::c_char> = ZeroInitialization::zero_init());
        A::constructor_1(
            a,
            ParameterObject::bind(temporary!(
                __tmp_3 = CxxInitializerList::new(
                    temporary!(__tmp_4 = ['a' as libc::c_char, 'b' as libc::c_char,])
                        as *const libc::c_char,
                    2
                )
            )),
        )
    });
    libc::printf(c"%s\n".as_ptr() as *const libc::c_char, (a.__base).as_ptr());
    let mut s: *const libc::c_char = c"abcd".as_ptr();
    object!(b, B::constructor_1(s, s.offset((3) as isize)));
    libc::printf(c"%s\n".as_ptr() as *const libc::c_char, (b.__base).as_ptr());
    0
}
pub unsafe fn basic_string_construct_3(
    __return: *mut Vec<libc::c_char>,
    mut first: *const libc::c_char,
    mut last: *const libc::c_char,
    _a2: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
) {
    let _a2 = _a2.as_ptr() as *const CxxAllocator<libc::c_char>;
    let mut string: Vec<libc::c_char> = vec![0];
    let _dtor_string = DestroyGuard::new(&raw mut string);
    'loop_: while (first) != (last) {
        'for_body: {
            {
                let mut __tmp_5 = { *first };
                (string).pop();
                (string).push(__tmp_5);
                (string).push(0)
            };
        }
        first.prefix_inc();
    }
    __return.write(std::mem::replace(&mut string, vec![0]));
    return;
}
pub unsafe fn basic_string_construct_2(
    __return: *mut Vec<libc::c_char>,
    list: ParameterObject<CxxInitializerList<libc::c_char>>,
    _a1: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
) {
    let list = list.as_ptr() as *mut CxxInitializerList<libc::c_char>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<libc::c_char>;
    __return.write(
        std::slice::from_raw_parts((*list).begin(), (*list).size())
            .to_vec()
            .iter()
            .copied()
            .chain(std::iter::once(0))
            .collect::<Vec<_>>(),
    );
    return;
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_0);
}
