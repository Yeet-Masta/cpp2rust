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
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
pub struct ConstMove {
    pub mark: i32,
}
impl ConstMove {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, o: RvalueRef<ConstMove>) {
        let o = o.as_ptr() as *mut ConstMove;
        (&raw mut (*this).mark).write(((*o).mark) + (1));
    }
    pub unsafe fn constructor_3(this: *mut Self, o: RvalueRef<Const<ConstMove>>) {
        let o = o.as_ptr() as *const ConstMove;
        (&raw mut (*this).mark).write(((*o).mark) + (10));
    }
}
impl Default for ConstMove {
    fn default() -> Self {
        unsafe { ConstMove { mark: 0 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct ThrowingMove {
    pub v: i32,
    pub copies: i32,
    pub moves: i32,
}
impl ThrowingMove {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
        (&raw mut (*this).copies).write(0);
        (&raw mut (*this).moves).write(0);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<ThrowingMove>>) {
        let o = o.as_ptr() as *const ThrowingMove;
        (&raw mut (*this).v).write((*o).v);
        (&raw mut (*this).copies).write(((*o).copies) + (1));
        (&raw mut (*this).moves).write((*o).moves);
    }
    pub unsafe fn constructor_3(this: *mut Self, o: RvalueRef<ThrowingMove>) {
        let o = o.as_ptr() as *mut ThrowingMove;
        (&raw mut (*this).v).write((*o).v);
        (&raw mut (*this).copies).write((*o).copies);
        (&raw mut (*this).moves).write(((*o).moves) + (1));
        (*o).v = 0;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct NoexceptMove {
    pub v: i32,
    pub copies: i32,
    pub moves: i32,
}
impl NoexceptMove {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
        (&raw mut (*this).copies).write(0);
        (&raw mut (*this).moves).write(0);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<NoexceptMove>>) {
        let o = o.as_ptr() as *const NoexceptMove;
        (&raw mut (*this).v).write((*o).v);
        (&raw mut (*this).copies).write(((*o).copies) + (1));
        (&raw mut (*this).moves).write((*o).moves);
    }
    pub unsafe fn constructor_3(this: *mut Self, o: RvalueRef<NoexceptMove>) {
        let o = o.as_ptr() as *mut NoexceptMove;
        (&raw mut (*this).v).write((*o).v);
        (&raw mut (*this).copies).write((*o).copies);
        (&raw mut (*this).moves).write(((*o).moves) + (1));
        (*o).v = 0;
    }
}
pub unsafe fn by_value_0(m: ParameterObject<MoveOnly>) -> i32 {
    let m = m.as_ptr() as *mut MoveOnly;
    return (*m).v;
}
pub unsafe fn make_1(__return: *mut MoveOnly, mut v: i32) {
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
    object!(b, MoveOnly::constructor_3(RvalueRef::bind(&mut a)));
    assert!((b.v) == (1));
    assert!((a.v) == (0));
    object!(c, MoveOnly::constructor_3(RvalueRef::bind(&mut b)));
    assert!((c.v) == (1));
    assert!((b.v) == (0));
    object!(d, MoveOnly::constructor_3(RvalueRef::bind(&mut c)));
    assert!((d.v) == (1));
    assert!((c.v) == (0));
    object!(e, MoveOnly, |e| make_1(e, 5,));
    assert!((e.v) == (5));
    {
        temporary!(__tmp_0: MoveOnly = ZeroInitialization::zero_init());
        assert!(
            ({
                temporary!(__tmp_0, MoveOnly::constructor_1(&raw mut __tmp_0, 6));
                by_value_0(ParameterObject::bind(&mut __tmp_0))
            }) == (6)
        )
    };
    {
        temporary!(__tmp_1: MoveOnly = ZeroInitialization::zero_init());
        assert!(
            ({
                temporary!(
                    __tmp_1,
                    MoveOnly::constructor_3(&raw mut __tmp_1, RvalueRef::bind(&mut e))
                );
                by_value_0(ParameterObject::bind(&mut __tmp_1))
            }) == (5)
        )
    };
    assert!((e.v) == (0));
    object!(vec_, CxxVector<MoveOnly>, |vec_| Constructor::construct(
        vec_,
        ()
    ));
    {
        temporary!(__tmp_2: MoveOnly = ZeroInitialization::zero_init());
        CxxVector::push_back(
            (&mut vec_).bind_lvalue(),
            (temporary!(__tmp_2, MoveOnly::constructor_1(&raw mut __tmp_2, 7))).bind_rvalue(),
        )
    };
    object!(f, MoveOnly::constructor_1(8));
    CxxVector::push_back((&mut vec_).bind_lvalue(), (&mut f).bind_rvalue());
    assert!((((*(vec_).element(0_usize)).v) == (7)) && (((*(vec_).element(1_usize)).v) == (8)));
    assert!((f.v) == (0));
    let mut m: ConstMove = <ConstMove>::default();
    object!(m1, ConstMove::constructor_2(RvalueRef::bind(&mut m)));
    let cm: ConstMove = <ConstMove>::default();
    object!(m2, ConstMove::constructor_3(RvalueRef::bind(&cm)));
    assert!((m1.mark) == (1));
    assert!((m2.mark) == (10));
    object!(t, ThrowingMove::constructor_1(1));
    object!(t1, ThrowingMove::constructor_2(LvalueRef::bind(&t)));
    assert!((t1.v) == (1));
    assert!((t1.copies) == (1));
    assert!((t1.moves) == (0));
    assert!((t.v) == (1));
    object!(n, NoexceptMove::constructor_1(2));
    object!(n1, NoexceptMove::constructor_3(RvalueRef::bind(&mut n)));
    assert!((n1.v) == (2));
    assert!((n1.copies) == (0));
    assert!((n1.moves) == (1));
    assert!((n.v) == (0));
    object!(g, MoveOnly::constructor_1(3));
    object!(g1, MoveOnly::constructor_3(RvalueRef::bind(&mut g)));
    assert!((g1.v) == (3));
    assert!((g.v) == (0));
    object!(nv, CxxVector<NoexceptMove>, |nv| Constructor::construct(
        nv,
        ()
    ));
    {
        temporary!(__tmp_3: NoexceptMove = ZeroInitialization::zero_init());
        CxxVector::push_back(
            (&mut nv).bind_lvalue(),
            (temporary!(__tmp_3, NoexceptMove::constructor_1(&raw mut __tmp_3, 4))).bind_rvalue(),
        )
    };
    assert!(
        (((*(nv).element(0_usize)).v) == (4))
            && (((*(nv).element(0_usize)).moves) == (1))
            && (((*(nv).element(0_usize)).copies) == (0))
    );
    return 0;
}
pub unsafe fn allocator_allocate_2(
    self_: LvalueRef<CxxAllocator<MoveOnly>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut MoveOnly {
    let self_ = self_.as_ptr() as *mut CxxAllocator<MoveOnly>;
    return <CxxAllocator<MoveOnly> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_3(
    self_: LvalueRef<CxxAllocator<NoexceptMove>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut NoexceptMove {
    let self_ = self_.as_ptr() as *mut CxxAllocator<NoexceptMove>;
    return <CxxAllocator<NoexceptMove> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_4(_a0: LvalueRef<Const<CxxAllocator<MoveOnly>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<MoveOnly>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<MoveOnly>() as u64) as usize;
}
pub unsafe fn allocator_max_size_5(_a0: LvalueRef<Const<CxxAllocator<NoexceptMove>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<NoexceptMove>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<NoexceptMove>() as u64) as usize;
}
pub unsafe fn allocator_construct_6(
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
pub unsafe fn allocator_construct_7(
    _a0: LvalueRef<CxxAllocator<NoexceptMove>>,
    mut object: *mut NoexceptMove,
    args: RvalueRef<NoexceptMove>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<NoexceptMove>;
    let args = args.as_ptr() as *mut NoexceptMove;
    {
        let __p: *mut NoexceptMove = (object as *mut ::libc::c_void).cast();
        NoexceptMove::constructor_3(__p, RvalueRef::bind(args));
        __p
    };
}
pub unsafe fn allocator_destroy_8(
    _a0: LvalueRef<CxxAllocator<MoveOnly>>,
    mut object: *mut MoveOnly,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<MoveOnly>;
}
pub unsafe fn allocator_destroy_9(
    _a0: LvalueRef<CxxAllocator<NoexceptMove>>,
    mut object: *mut NoexceptMove,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<NoexceptMove>;
}
impl Constructor<(RvalueRef<Self>,)> for MoveOnly {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        MoveOnly::constructor_3(__return, RvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for NoexceptMove {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        NoexceptMove::constructor_3(__return, RvalueRef::bind(args));
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
