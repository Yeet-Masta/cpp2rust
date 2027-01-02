extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct MoveOnly {
    #[offset(0)]
    pub v: i32,
}
impl MoveOnly {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
    }
    pub fn constructor_3(this: Ptr<Self>, o: RvalueRef<MoveOnly>) {
        let o = o.as_pointer();
        field!(this, v).write(field!(o, v).read());
        field!(o, v).write(0);
    }
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct ConstMove {
    #[offset(0)]
    pub mark: i32,
}
impl ConstMove {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, o: RvalueRef<ConstMove>) {
        let o = o.as_pointer();
        field!(this, mark).write(field!(o, mark).read() + 1);
    }
    pub fn constructor_3(this: Ptr<Self>, o: RvalueRef<Const<ConstMove>>) {
        let o = o.const_cast();
        field!(this, mark).write(field!(o, mark).read() + 10);
    }
}
impl Default for ConstMove {
    fn default() -> Self {
        { ConstMove { mark: 0 } }
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(12)]
pub struct ThrowingMove {
    #[offset(0)]
    pub v: i32,
    #[offset(4)]
    pub copies: i32,
    #[offset(8)]
    pub moves: i32,
}
impl ThrowingMove {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
        field!(this, copies).write(0);
        field!(this, moves).write(0);
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<ThrowingMove>>) {
        let o = o.const_cast();
        field!(this, v).write(field!(o, v).read());
        field!(this, copies).write(field!(o, copies).read() + 1);
        field!(this, moves).write(field!(o, moves).read());
    }
    pub fn constructor_3(this: Ptr<Self>, o: RvalueRef<ThrowingMove>) {
        let o = o.as_pointer();
        field!(this, v).write(field!(o, v).read());
        field!(this, copies).write(field!(o, copies).read());
        field!(this, moves).write(field!(o, moves).read() + 1);
        field!(o, v).write(0);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(12)]
pub struct NoexceptMove {
    #[offset(0)]
    pub v: i32,
    #[offset(4)]
    pub copies: i32,
    #[offset(8)]
    pub moves: i32,
}
impl NoexceptMove {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
        field!(this, copies).write(0);
        field!(this, moves).write(0);
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<NoexceptMove>>) {
        let o = o.const_cast();
        field!(this, v).write(field!(o, v).read());
        field!(this, copies).write(field!(o, copies).read() + 1);
        field!(this, moves).write(field!(o, moves).read());
    }
    pub fn constructor_3(this: Ptr<Self>, o: RvalueRef<NoexceptMove>) {
        let o = o.as_pointer();
        field!(this, v).write(field!(o, v).read());
        field!(this, copies).write(field!(o, copies).read());
        field!(this, moves).write(field!(o, moves).read() + 1);
        field!(o, v).write(0);
    }
}
pub fn by_value_0(m: ParameterObject<MoveOnly>) -> i32 {
    let m = m.as_pointer();
    return field!(m, v).read();
}
pub fn make_1(__return: Ptr<MoveOnly>, mut v: i32) {
    object!(m, MoveOnly::constructor_1(v));
    MoveOnly::constructor_3(__return.clone(), RvalueRef::bind(m.as_pointer()));
    return;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(a, MoveOnly::constructor_1(1));
    object!(b, MoveOnly::constructor_3(RvalueRef::bind(a.as_pointer())));
    assert!({ (*b.borrow()).v } == 1);
    assert!({ (*a.borrow()).v } == 0);
    object!(c, MoveOnly::constructor_3(RvalueRef::bind(b.as_pointer())));
    assert!({ (*c.borrow()).v } == 1);
    assert!({ (*b.borrow()).v } == 0);
    object!(d, MoveOnly::constructor_3(RvalueRef::bind(c.as_pointer())));
    assert!({ (*d.borrow()).v } == 1);
    assert!({ (*c.borrow()).v } == 0);
    object!(e, MoveOnly, |e| ({ make_1(e.clone(), 5,) }));
    assert!({ (*e.borrow()).v } == 5);
    {
        temporary!(__tmp_0: Value<MoveOnly > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(__tmp_0, MoveOnly::constructor_1(__tmp_0.as_pointer(), 6));
                by_value_0(ParameterObject::bind(__tmp_0.as_pointer()))
            }) == 6
        )
    };
    {
        temporary!(__tmp_1: Value<MoveOnly > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(
                    __tmp_1,
                    MoveOnly::constructor_3(__tmp_1.as_pointer(), RvalueRef::bind(e.as_pointer()))
                );
                by_value_0(ParameterObject::bind(__tmp_1.as_pointer()))
            }) == 5
        )
    };
    assert!({ (*e.borrow()).v } == 0);
    object!(mut vec_, CxxVector<MoveOnly>, |vec_| CxxVector::construct(
        vec_,
        ()
    ));
    {
        temporary!(__tmp_2: Value<MoveOnly > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back(
            &mut vec_,
            (temporary!(__tmp_2, MoveOnly::constructor_1(__tmp_2.as_pointer(), 7))).bind_rvalue(),
        )
    };
    object!(f, MoveOnly::constructor_1(8));
    CxxVector::push_back(&mut vec_, (f.as_pointer()).bind_rvalue());
    assert!(
        (field!((vec_).element(0_usize), v).read() == 7)
            && (field!((vec_).element(1_usize), v).read() == 8)
    );
    assert!({ (*f.borrow()).v } == 0);
    let m: Value<ConstMove> = Rc::new(RefCell::new(<ConstMove>::default()));
    object!(
        m1,
        ConstMove::constructor_2(RvalueRef::bind(m.as_pointer()))
    );
    let cm: Value<ConstMove> = Rc::new(RefCell::new(<ConstMove>::default()));
    object!(
        m2,
        ConstMove::constructor_3(RvalueRef::bind(cm.as_pointer()))
    );
    assert!({ (*m1.borrow()).mark } == 1);
    assert!({ (*m2.borrow()).mark } == 10);
    object!(t, ThrowingMove::constructor_1(1));
    object!(
        t1,
        ThrowingMove::constructor_2(LvalueRef::bind(t.as_pointer()))
    );
    assert!({ (*t1.borrow()).v } == 1);
    assert!({ (*t1.borrow()).copies } == 1);
    assert!({ (*t1.borrow()).moves } == 0);
    assert!({ (*t.borrow()).v } == 1);
    object!(n, NoexceptMove::constructor_1(2));
    object!(
        n1,
        NoexceptMove::constructor_3(RvalueRef::bind(n.as_pointer()))
    );
    assert!({ (*n1.borrow()).v } == 2);
    assert!({ (*n1.borrow()).copies } == 0);
    assert!({ (*n1.borrow()).moves } == 1);
    assert!({ (*n.borrow()).v } == 0);
    object!(g, MoveOnly::constructor_1(3));
    object!(g1, MoveOnly::constructor_3(RvalueRef::bind(g.as_pointer())));
    assert!({ (*g1.borrow()).v } == 3);
    assert!({ (*g.borrow()).v } == 0);
    object!(mut nv, CxxVector<NoexceptMove>, |nv| CxxVector::construct(
        nv,
        ()
    ));
    {
        temporary!(__tmp_3: Value<NoexceptMove > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back(
            &mut nv,
            (temporary!(
                __tmp_3,
                NoexceptMove::constructor_1(__tmp_3.as_pointer(), 4)
            ))
            .bind_rvalue(),
        )
    };
    assert!(
        (field!((nv).element(0_usize), v).read() == 4)
            && (field!((nv).element(0_usize), moves).read() == 1)
            && (field!((nv).element(0_usize), copies).read() == 0)
    );
    return 0;
}
pub fn allocator_allocate_2(
    self_: LvalueRef<CxxAllocator<MoveOnly>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<MoveOnly> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<MoveOnly> as Cpp17Allocator>::allocate(
        ((self_).clone()).bind_lvalue(),
        n,
    );
}
pub fn allocator_allocate_3(
    self_: LvalueRef<CxxAllocator<NoexceptMove>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<NoexceptMove> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<NoexceptMove> as Cpp17Allocator>::allocate(
        ((self_).clone()).bind_lvalue(),
        n,
    );
}
pub fn allocator_max_size_4(_a0: LvalueRef<Const<CxxAllocator<MoveOnly>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(4usize as u64)
        as usize;
}
pub fn allocator_max_size_5(_a0: LvalueRef<Const<CxxAllocator<NoexceptMove>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(12usize as u64)
        as usize;
}
pub fn allocator_construct_6(
    _a0: LvalueRef<CxxAllocator<MoveOnly>>,
    mut object: Ptr<MoveOnly>,
    args: RvalueRef<MoveOnly>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<MoveOnly>();
        MoveOnly::constructor_3(__p.clone(), RvalueRef::bind((args).clone()));
        __p
    };
}
pub fn allocator_construct_7(
    _a0: LvalueRef<CxxAllocator<NoexceptMove>>,
    mut object: Ptr<NoexceptMove>,
    args: RvalueRef<NoexceptMove>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<NoexceptMove>();
        NoexceptMove::constructor_3(__p.clone(), RvalueRef::bind((args).clone()));
        __p
    };
}
pub fn allocator_destroy_8(_a0: LvalueRef<CxxAllocator<MoveOnly>>, mut object: Ptr<MoveOnly>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_9(
    _a0: LvalueRef<CxxAllocator<NoexceptMove>>,
    mut object: Ptr<NoexceptMove>,
) {
    let _a0 = _a0.as_pointer();
}
impl Constructor<(RvalueRef<Self>,)> for MoveOnly {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        MoveOnly::constructor_3(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Self>,)> for NoexceptMove {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        NoexceptMove::constructor_3(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
pub fn __cpp2rust_init_globals() {}
