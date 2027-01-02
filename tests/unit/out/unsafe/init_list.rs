#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn f_0(list: ParameterObject<CxxInitializerList<i32>>) {
    let list = list.as_ptr() as *mut CxxInitializerList<i32>;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Pair {
    pub a: i32,
    pub b: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Holder {
    pub p: Pair,
}
impl Holder {
    pub unsafe fn operator_assign_1(
        this: LvalueRef<Self>,
        o: RvalueRef<Pair>,
    ) -> LvalueRef<Holder> {
        let this = this.as_ptr() as *mut Holder;
        let o = o.as_ptr() as *mut Pair;
        (*this).p = *o;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).p).write(Pair { a: 0, b: 0 });
    }
}
pub unsafe fn sum_1(p: LvalueRef<Const<Pair>>) -> i32 {
    let p = p.as_ptr() as *const Pair;
    return ((*p).a) + ((*p).b);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Seven {
    pub v: i32,
}
impl Seven {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Seven {
    fn default() -> Self {
        unsafe { Seven { v: 7 } }
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut i1: i32 = 3;
    let mut i2: i32 = 0_i32;
    let mut carr1: [i32; 2] = [1, 2];
    let mut carr2: [i32; 3] = [1, 0_i32, 0_i32];
    let mut arr: [i32; 3] = [1, 2, 3];
    object!(vec_, CxxVector<i32>, |vec_| Constructor::construct(
        vec_,
        (
            (&mut (CxxInitializerList::new(&mut ([1, 2, 3,]) as *const i32, 3)))
                .bind_parameter_object(),
        )
    ));
    {
        temporary!(__tmp_1: [ i32 ; 4] = ZeroInitialization::zero_init());
        temporary!(__tmp_0: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_0 =
                    CxxInitializerList::new(temporary!(__tmp_1 = [1, 2, 3, 4,]) as *const i32, 4)
            );
            f_0(ParameterObject::bind(&mut __tmp_0))
        }
    };
    let mut p: Pair = Pair { a: 1, b: 2 };
    object!(h, Holder::constructor_1());
    Holder::operator_assign_1(LvalueRef::bind(&raw mut h), RvalueRef::bind(&mut p));
    assert!(((h.p.a) == (1)) && ((h.p.b) == (2)));
    assert!((sum_1(LvalueRef::bind(&p),)) == (3));
    let mut sevens: [Seven; 4] = [Seven { v: 7 }; 4];
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (4) {
            'for_body: {
                assert!((sevens[(i) as usize].v) == (7));
            }
            i.postfix_inc();
        }
    }
    return 0;
}
pub unsafe fn allocator_allocate_2(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i32>;
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_3(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_construct_4(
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
pub unsafe fn allocator_construct_5(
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
pub unsafe fn allocator_destroy_6(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
pub unsafe fn __cpp2rust_init_globals() {}
