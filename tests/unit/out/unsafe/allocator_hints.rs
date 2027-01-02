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
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut c: CxxAllocator<i32> = CxxAllocator::zero_init();
    let _dtor_c = DestroyGuard::new(&raw mut c);
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        ((allocator_max_size_1(LvalueRef::bind(&c)) as usize)
            == (<CxxAllocator<i32> as AllocatorTraits>::max_size((&mut c).bind_lvalue_const())))
            as i32,
    );
    let mut a: CxxAllocator<Vec<libc::c_char>> = CxxAllocator::zero_init();
    let _dtor_a = DestroyGuard::new(&raw mut a);
    let mut p: *mut Vec<libc::c_char> =
        <CxxAllocator<Vec<libc::c_char>> as Cpp17Allocator>::allocate(
            (&mut a).bind_lvalue(),
            2_usize,
        );
    allocator_construct_2(LvalueRef::bind(&mut a), p, &std::mem::transmute(*b"text\0"));
    {
        let _object: *mut Vec<libc::c_char> = p.offset((1) as isize);
        let _args: *mut Vec<libc::c_char> = &mut (*p);
        allocator_construct_3(LvalueRef::bind(&mut a), _object, LvalueRef::bind(_args))
    };
    libc::printf(
        c"%s %s %d\n".as_ptr() as *const libc::c_char,
        (*(p).cast_const()).as_ptr(),
        (*p.offset((1) as isize)).as_ptr(),
        ((allocator_address_4(LvalueRef::bind(&a), LvalueRef::bind(&mut (*p)))) == (p)) as i32,
    );
    allocator_destroy_5(LvalueRef::bind(&mut a), p);
    allocator_destroy_5(LvalueRef::bind(&mut a), p.offset((1) as isize));
    <CxxAllocator<Vec<libc::c_char>> as Cpp17Allocator>::deallocate(
        (&mut a).bind_lvalue(),
        p,
        2_usize,
    );
    let i: i32 = 4;
    let mut b: CxxAllocator<i32> = CxxAllocator::zero_init();
    let _dtor_b = DestroyGuard::new(&raw mut b);
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        ((allocator_address_6(LvalueRef::bind(&b), LvalueRef::bind(&i))) == (&i as *const i32))
            as i32,
    );
    0
}
pub unsafe fn allocator_max_size_1(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_address_4(
    _a0: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    object: LvalueRef<Vec<libc::c_char>>,
) -> *mut Vec<libc::c_char> {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    let object = object.as_ptr() as *mut Vec<libc::c_char>;
    return object;
}
pub unsafe fn allocator_address_6(
    _a0: LvalueRef<Const<CxxAllocator<i32>>>,
    object: LvalueRef<Const<i32>>,
) -> *const i32 {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    let object = object.as_ptr() as *const i32;
    return object;
}
pub unsafe fn allocator_construct_2(
    _a0: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut object: *mut Vec<libc::c_char>,
    args: *const [libc::c_char; 5],
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    {
        let __p: *mut Vec<libc::c_char> = (object as *mut ::libc::c_void).cast();
        (__p).write({
            let mut __tmp_0 = { (*args).as_ptr() };
            std::slice::from_raw_parts(
                __tmp_0,
                (0..).take_while(|&i| *(__tmp_0).add(i) != 0).count() + 1,
            )
            .to_vec()
        });
        __p
    };
}
pub unsafe fn allocator_construct_3(
    _a0: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut object: *mut Vec<libc::c_char>,
    args: LvalueRef<Vec<libc::c_char>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    let args = args.as_ptr() as *mut Vec<libc::c_char>;
    {
        let __p: *mut Vec<libc::c_char> = (object as *mut ::libc::c_void).cast();
        (__p).write((*args).clone());
        __p
    };
}
pub unsafe fn allocator_destroy_5(
    _a0: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut object: *mut Vec<libc::c_char>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    Destructible::destroy(ReferenceBinding::bind_lvalue(object));
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_0);
}
