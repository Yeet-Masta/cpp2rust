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
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
pub struct MoveOnly {
    pub v: i32,
}
impl MoveOnly {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
    }
    pub unsafe fn constructor_3(this: *mut Self, o: RvalueRef<MoveOnly>) {
        let o = o.as_ptr() as *mut MoveOnly;
        (&raw mut (*this).v).write((*o).v);
        (*o).v = 0;
    }
}
impl MoveAssignable for MoveOnly {
    unsafe fn move_assign(this: LvalueRef<Self>, o: RvalueRef<MoveOnly>) -> LvalueRef<MoveOnly> {
        let this = this.as_ptr() as *mut MoveOnly;
        let o = o.as_ptr() as *mut MoveOnly;
        if (this) == (o) {
            return LvalueRef::bind(&mut (*this));
        }
        (*this).v = (*o).v;
        (*o).v = 0;
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
pub struct ConstMoveAssign {
    pub mark: i32,
}
impl ConstMoveAssign {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn operator_assign_2(
        this: LvalueRef<Self>,
        o: RvalueRef<ConstMoveAssign>,
    ) -> LvalueRef<ConstMoveAssign> {
        let this = this.as_ptr() as *mut ConstMoveAssign;
        let o = o.as_ptr() as *mut ConstMoveAssign;
        (*this).mark = ((*o).mark) + (1);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_assign_3(
        this: LvalueRef<Self>,
        o: RvalueRef<Const<ConstMoveAssign>>,
    ) -> LvalueRef<ConstMoveAssign> {
        let this = this.as_ptr() as *mut ConstMoveAssign;
        let o = o.as_ptr() as *const ConstMoveAssign;
        (*this).mark = ((*o).mark) + (10);
        return LvalueRef::bind(&mut (*this));
    }
}
impl Default for ConstMoveAssign {
    fn default() -> Self {
        unsafe { ConstMoveAssign { mark: 0 } }
    }
}
pub unsafe fn make_0(__return: *mut MoveOnly, mut v: i32) {
    object!(m, MoveOnly::constructor_1(v));
    MoveOnly::constructor_3(__return, RvalueRef::bind(&mut m));
    return;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(a, MoveOnly::constructor_1(1));
    object!(b, MoveOnly::constructor_1(2));
    object!(c, MoveOnly::constructor_1(3));
    assign!(a = RvalueRef(b));
    assert!((a.v) == (2));
    assert!((b.v) == (0));
    {
        temporary!(__tmp_0: MoveOnly = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_0, MoveOnly::constructor_1(&raw mut __tmp_0, 3));
            assign!(b = RvalueRef(__tmp_0))
        }
    };
    assign!(c = RvalueRef(*((assign!(a = RvalueRef(b))).as_ptr() as *mut MoveOnly)));
    assert!(((b.v) == (0)) && ((a.v) == (0)) && ((c.v) == (3)));
    {
        temporary!(__tmp_1: MoveOnly = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_1, MoveOnly::constructor_1(&raw mut __tmp_1, 5));
            assign!(a = RvalueRef(__tmp_1))
        }
    };
    assert!((a.v) == (5));
    {
        temporary!(__tmp_2: MoveOnly = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_2, make_0(&raw mut __tmp_2, 6,));
            assign!(a = RvalueRef(__tmp_2))
        }
    };
    assert!((a.v) == (6));
    {
        let _o: *mut MoveOnly = &mut a;
        assign!(a = RvalueRef(*_o))
    };
    assert!((a.v) == (6));
    object!(vec_, CxxVector<MoveOnly>, |vec_| Constructor::construct(
        vec_,
        ()
    ));
    {
        temporary!(__tmp_3: MoveOnly = ZeroInitialization::zero_init());
        CxxVector::push_back(
            (&mut vec_).bind_lvalue(),
            (temporary!(__tmp_3, MoveOnly::constructor_1(&raw mut __tmp_3, 7))).bind_rvalue(),
        )
    };
    object!(d, MoveOnly::constructor_1(8));
    assign!((*(vec_).element(0_usize)) = RvalueRef(d));
    assert!(((*(vec_).element(0_usize)).v) == (8));
    assert!((d.v) == (0));
    let mut m: ConstMoveAssign = <ConstMoveAssign>::default();
    let mut m1: ConstMoveAssign = <ConstMoveAssign>::default();
    let mut m2: ConstMoveAssign = <ConstMoveAssign>::default();
    let cm: ConstMoveAssign = <ConstMoveAssign>::default();
    ConstMoveAssign::operator_assign_2(LvalueRef::bind(&raw mut m1), RvalueRef::bind(&mut m));
    ConstMoveAssign::operator_assign_3(LvalueRef::bind(&raw mut m2), RvalueRef::bind(&cm));
    assert!((m1.mark) == (1));
    assert!((m2.mark) == (10));
    return 0;
}
pub unsafe fn allocator_allocate_1(
    self_: LvalueRef<CxxAllocator<MoveOnly>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut MoveOnly {
    let self_ = self_.as_ptr() as *mut CxxAllocator<MoveOnly>;
    return <CxxAllocator<MoveOnly> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_2(_a0: LvalueRef<Const<CxxAllocator<MoveOnly>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<MoveOnly>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<MoveOnly>() as u64) as usize;
}
pub unsafe fn allocator_construct_3(
    _a0: LvalueRef<CxxAllocator<MoveOnly>>,
    mut object: *mut MoveOnly,
    args: RvalueRef<MoveOnly>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<MoveOnly>;
    let args = args.as_ptr() as *mut MoveOnly;
    {
        let __p: *mut MoveOnly = (object as *mut ::libc::c_void).cast();
        MoveOnly::constructor_3(__p, RvalueRef::bind(args));
        __p
    };
}
pub unsafe fn allocator_destroy_4(
    _a0: LvalueRef<CxxAllocator<MoveOnly>>,
    mut object: *mut MoveOnly,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<MoveOnly>;
}
impl Constructor<(RvalueRef<Self>,)> for MoveOnly {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        MoveOnly::constructor_3(__return, RvalueRef::bind(args));
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
