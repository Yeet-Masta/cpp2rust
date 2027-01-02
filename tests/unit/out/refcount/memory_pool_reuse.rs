extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(64)]
pub struct Pool_Item {
    #[offset(0)]
    #[byte_size(64)]
    #[array_len(64)]
    __bytes: Box<[u8]>,
}
impl Pool_Item {
    pub fn next(this: Ptr<Self>) -> Ptr<Ptr<Pool_Item>> {
        this.reinterpret_cast()
    }
    pub fn data(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(256)]
pub struct Pool_Block {
    #[offset(0)]
    #[byte_size(256)]
    #[array_len(4)]
    pub items: Box<[Pool_Item]>,
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(40)]
pub struct Pool {
    #[offset(0)]
    #[byte_size(24)]
    blocks_: CxxVector<Ptr<Pool_Block>>,
    #[offset(24)]
    #[byte_size(8)]
    free_: Ptr<Pool_Item>,
    #[offset(32)]
    pub reused: i32,
}
impl Pool {
    pub fn allocate(this: LvalueRef<Self>) -> AnyPtr {
        let this = this.as_pointer();
        if !(!(field!(this, free_).cloned()).is_null()) {
            let mut block: Ptr<Pool_Block> = Ptr::alloc(<Pool_Block>::default());
            CxxVector::push_back((field_ptr!(this, blocks_)).bind_lvalue(), (block).clone());
            {
                let mut i: i32 = 0;
                'loop_: while i < 3 {
                    'for_body: {
                        Pool_Item::next(array_field_ptr!(block, items).offset((i) as isize))
                            .write(array_field_ptr!(block, items).offset((i + 1) as isize));
                    }
                    i.prefix_inc();
                }
            }
            Pool_Item::next(array_field_ptr!(block, items).offset((3) as isize))
                .write(Ptr::<Pool_Item>::null());
            field!(this, free_).write(array_field_ptr!(block, items));
        } else {
            field!(this, reused).with_mut(|__v| {
                __v.prefix_inc();
            });
        }
        let mut item: Ptr<Pool_Item> = field!(this, free_).cloned();
        field!(this, free_).write(Pool_Item::next(item.clone()).read());
        return (item).to_any();
    }
    pub fn release(this: LvalueRef<Self>, mut memory: AnyPtr) {
        let this = this.as_pointer();
        let mut item: Ptr<Pool_Item> = memory.reinterpret_cast::<Pool_Item>();
        Pool_Item::next(item.clone()).write(field!(this, free_).cloned());
        field!(this, free_).write((item).clone());
    }
    pub fn constructor_1(this: Ptr<Self>) {
        CxxVector::construct(field_ptr!(this, blocks_), ());
        field!(this, free_).write(Ptr::<Pool_Item>::null());
        field!(this, reused).write(0);
    }
}
impl Destructible for Pool {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __begin1: Value<RandomAccessIterator<Ptr<Pool_Block>>> =
                Rc::new(RefCell::new(((*this.upgrade().deref()).blocks_).begin()));
            let __end1: Value<RandomAccessIterator<Ptr<Pool_Block>>> =
                Rc::new(RefCell::new(((*this.upgrade().deref()).blocks_).end()));
            'loop_: for _ in Iterator::new(
                (__begin1.as_pointer()).bind_lvalue(),
                (__end1.as_pointer()).bind_lvalue_const(),
            ) {
                let mut block: Ptr<Pool_Block> =
                    (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                        .as_pointer()
                        .read();
                block.delete();
            }
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, blocks_)));
    }
}
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct Node {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<Node_VTable>,
    #[offset(8)]
    #[byte_size(8)]
    pub pool: Ptr<Pool>,
}
pub struct Node_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<Node>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<Node>),
    pub __destroy: fn(Ptr<Node>),
    pub name: fn(LvalueRef<Const<Node>>, Ptr<Vec<i8>>),
}
impl Node {
    const __VTABLE_0: Node_VTable = Node_VTable {
        __type: TypeInfo::of::<Node>(c"4Node"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            None
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        name: |__this, __a0| pure_virtual_call(),
    };
    pub fn name_virtual(this: LvalueRef<Const<Node>>, __a0: Ptr<Vec<i8>>) {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().name;
        __f(this, __a0)
    }
}
impl Node {
    fn delete_virtual(__p: Ptr<Node>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Node {
    fn destroy_virtual(this: LvalueRef<Node>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Node {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Node>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&Node::__VTABLE_0));
        field!(this, pool).write(field!(_a0, pool).cloned());
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&Node::__VTABLE_0));
        field!(this, pool).write(Ptr::<Pool>::null());
    }
}
impl Destructible for Node {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&Node::__VTABLE_0));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(48)]
pub struct Text {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: Node,
    #[offset(16)]
    #[byte_size(32)]
    pub text: Vec<i8>,
}
impl Text {
    const __VTABLE_0: Node_VTable = Node_VTable {
        __type: TypeInfo::of::<Text>(c"4Text"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<Text>(offset_of_field!(Text, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Text>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<Text>(offset_of_field!(Text, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<Text>(offset_of_field!(Text, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        name: |__this, __a0| {
            Text::name(
                LvalueRef::bind(
                    (__this.const_cast()).derived_ptr::<Text>(offset_of_field!(Text, __base)),
                ),
                __a0,
            )
        },
    };
    pub fn name_virtual(this: LvalueRef<Const<Text>>, __a0: Ptr<Vec<i8>>) {
        Node::name_virtual(
            LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
}
impl Text {
    fn delete_virtual(__p: Ptr<Text>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Text {
    fn destroy_virtual(this: LvalueRef<Text>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Text {
    pub fn constructor_1(this: Ptr<Self>, t: ParameterObject<Vec<i8>>) {
        let t = t.as_pointer();
        Node::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&Text::__VTABLE_0));
        field!(this, text).write(t.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
    pub fn name(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        __return.write({
            let mut __s = (Ptr::<i8>::from_string_literal(b"text ")).to_c_bytes();
            __s.extend_from_slice(&(*this.upgrade().deref()).text);
            __s
        });
        return;
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<Text>>) {
        let _a0 = _a0.const_cast();
        Node::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Text::__VTABLE_0));
        field!(this, text).write(((*_a0.upgrade().deref()).text).clone());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<Text>) {
        let _a0 = _a0.as_pointer();
        Node::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Text::__VTABLE_0));
        field!(this, text).write(field!(_a0, text).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(24)]
pub struct Number {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: Node,
    #[offset(16)]
    pub value: i32,
}
impl Number {
    const __VTABLE_0: Node_VTable = Node_VTable {
        __type: TypeInfo::of::<Number>(c"6Number"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<Number>(offset_of_field!(Number, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Number>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<Number>(offset_of_field!(Number, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<Number>(offset_of_field!(Number, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        name: |__this, __a0| {
            Number::name(
                LvalueRef::bind(
                    (__this.const_cast()).derived_ptr::<Number>(offset_of_field!(Number, __base)),
                ),
                __a0,
            )
        },
    };
    pub fn name_virtual(this: LvalueRef<Const<Number>>, __a0: Ptr<Vec<i8>>) {
        Node::name_virtual(
            LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
}
impl Number {
    fn delete_virtual(__p: Ptr<Number>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Number {
    fn destroy_virtual(this: LvalueRef<Number>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Number {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        Node::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&Number::__VTABLE_0));
        field!(this, value).write(v);
    }
    pub fn name(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        __return.write(
            i32::format_into(field!(this, value).read(), &mut std::fmt::NumBuffer::new())
                .bytes()
                .map(|__b| __b as i8)
                .chain([0])
                .collect::<Vec<_>>(),
        );
        return;
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<Number>>) {
        let _a0 = _a0.const_cast();
        Node::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Number::__VTABLE_0));
        field!(this, value).write(field!(_a0, value).read());
    }
}
impl Destructible for Number {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(this, __base), __vptr).write(VPtr::new(&Number::__VTABLE_0));
        printf!(b"~%d ", field!(this, value).read());
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
pub fn create_1(pool: LvalueRef<Pool>, args: ParameterObject<Vec<i8>>) -> Ptr<Node> {
    let args = args.as_pointer();
    let pool = pool.as_pointer();
    const _: () = assert!(48usize <= 64_usize, "sizeof(T) <= 64");;
    let mut node: Ptr<Text> = {
        temporary!(__tmp_0: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __p =
                ({ Pool::allocate(LvalueRef::bind((pool).clone())) }).reinterpret_cast::<Text>();
            Text::constructor_1(
                __p.clone(),
                ParameterObject::bind(temporary!(
                    __tmp_0 = Rc::new(RefCell::new((*args.upgrade().deref()).clone()))
                )),
            );
            __p
        }
    };
    field!(field!(node, __base), pool).write((pool).clone());
    return (node).map_non_null(|__p| field_ptr!(__p, __base));
}
pub fn create_2(pool: LvalueRef<Pool>, mut args: i32) -> Ptr<Node> {
    let pool = pool.as_pointer();
    const _: () = assert!(24usize <= 64_usize, "sizeof(T) <= 64");;
    let mut node: Ptr<Number> = {
        let __p =
            ({ Pool::allocate(LvalueRef::bind((pool).clone())) }).reinterpret_cast::<Number>();
        Number::constructor_1(__p.clone(), args);
        __p
    };
    field!(field!(node, __base), pool).write((pool).clone());
    return (node).map_non_null(|__p| field_ptr!(__p, __base));
}
pub fn destroy_3(mut node: Ptr<Node>) {
    let mut pool: Ptr<Pool> = field!(node, pool).cloned();
    {
        Node::destroy_virtual(LvalueRef::bind((node).clone()))
    };
    {
        Pool::release(LvalueRef::bind((pool).clone()), (node).to_any())
    };
}
pub fn operator_lt_4(_a0: LvalueRef<Const<Anything>>, _a1: LvalueRef<Const<Anything>>) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return false;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Anything {}
pub fn room_5(c: LvalueRef<Const<Box<[i8]>>>, mut used: usize) -> bool {
    let c = c.const_cast();
    return ((16 as usize).wrapping_sub(used) < 13_usize)
        && ({ (used).wrapping_add(1_usize) } < { (16 as usize).wrapping_sub(1_usize) });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(pool, Pool::constructor_1());
    {
        let mut round: i32 = 0;
        'loop_: while round < 3 {
            'for_body: {
                let mut a: Ptr<Node> = {
                    temporary!(__tmp_1: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(
                            __tmp_1 = Rc::new(RefCell::new({
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"abc")).to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        );
                        create_1(
                            LvalueRef::bind(pool.as_pointer()),
                            ParameterObject::bind(__tmp_1.as_pointer()),
                        )
                    }
                };
                let mut b: Ptr<Node> = { create_2(LvalueRef::bind(pool.as_pointer()), round) };
                {
                    temporary!(__tmp_2: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_3: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    printf!(
                        b"%s, %s\n",
                        temporary!(__tmp_2, {
                            Node::name_virtual(LvalueRef::bind((a).clone()), __tmp_2.as_pointer())
                        })
                        .decay(),
                        temporary!(__tmp_3, {
                            Node::name_virtual(LvalueRef::bind((b).clone()), __tmp_3.as_pointer())
                        })
                        .decay()
                    )
                };
                {
                    destroy_3((a).clone())
                };
                let mut c: Ptr<Node> = { create_2(LvalueRef::bind(pool.as_pointer()), 10 + round) };
                let mut d: Ptr<Node> = {
                    temporary!(__tmp_4: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(
                            __tmp_4 = Rc::new(RefCell::new(
                                vec!['x' as i8; (30_usize) as usize]
                                    .iter()
                                    .cloned()
                                    .chain(std::iter::once(0))
                                    .collect::<Vec<_>>()
                            ))
                        );
                        create_1(
                            LvalueRef::bind(pool.as_pointer()),
                            ParameterObject::bind(__tmp_4.as_pointer()),
                        )
                    }
                };
                {
                    temporary!(__tmp_5: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_6: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    printf!(
                        b"%s, %s\n",
                        temporary!(__tmp_5, {
                            Node::name_virtual(LvalueRef::bind((c).clone()), __tmp_5.as_pointer())
                        })
                        .decay(),
                        temporary!(__tmp_6, {
                            Node::name_virtual(LvalueRef::bind((d).clone()), __tmp_6.as_pointer())
                        })
                        .decay()
                    )
                };
                {
                    destroy_3((d).clone())
                };
                {
                    destroy_3((b).clone())
                };
                {
                    destroy_3((c).clone())
                };
            }
            round.prefix_inc();
        }
    }
    printf!(b"\n%d\n", { (*pool.borrow()).reused });
    let p: Value<(Value<Vec<i8>>, Value<Anything>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new({
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"k")).to_c_bytes();
            __bytes.push(0);
            __bytes
        })),
        Rc::new(RefCell::new(<Anything>::default())),
    )));
    let _dtor_p = DestroyGuard::new(&p);
    let q: Value<(Value<Vec<i8>>, Value<Anything>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new({
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"l")).to_c_bytes();
            __bytes.push(0);
            __bytes
        })),
        Rc::new(RefCell::new(<Anything>::default())),
    )));
    let _dtor_q = DestroyGuard::new(&q);
    printf!(
        b"%d %d\n",
        (LessThanComparable::is_less(
            (p.as_pointer()).bind_lvalue_const(),
            (q.as_pointer()).bind_lvalue_const()
        )) as i32,
        (LessThanComparable::is_less(
            (q.as_pointer()).bind_lvalue_const(),
            (p.as_pointer()).bind_lvalue_const()
        )) as i32
    );
    let buffer: Value<Box<[i8]>> = Rc::new(RefCell::new(Box::<[i8]>::from([0_i8; 16])));
    printf!(
        b"%d\n",
        ({ room_5(LvalueRef::bind(buffer.as_pointer()), 5_usize,) }) as i32
    );
    0
}
pub fn allocator_allocate_6(
    self_: LvalueRef<CxxAllocator<Ptr<Pool_Block>>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<Ptr<Pool_Block>> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<Ptr<Pool_Block>> as Cpp17Allocator>::allocate(
        ((self_).clone()).bind_lvalue(),
        n,
    );
}
pub fn allocator_max_size_7(_a0: LvalueRef<Const<CxxAllocator<Ptr<Pool_Block>>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(8usize as u64)
        as usize;
}
pub fn allocator_construct_8(
    _a0: LvalueRef<CxxAllocator<Ptr<Pool_Block>>>,
    mut object: Ptr<Ptr<Pool_Block>>,
    args: LvalueRef<Const<Ptr<Pool_Block>>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Ptr<Pool_Block>>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_9(
    _a0: LvalueRef<CxxAllocator<Ptr<Pool_Block>>>,
    mut object: Ptr<Ptr<Pool_Block>>,
    args: RvalueRef<Ptr<Pool_Block>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Ptr<Pool_Block>>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_destroy_10(
    _a0: LvalueRef<CxxAllocator<Ptr<Pool_Block>>>,
    mut object: Ptr<Ptr<Pool_Block>>,
) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_operator_EqualEqual_11(
    _a0: LvalueRef<Const<CxxAllocator<Ptr<Pool_Block>>>>,
    _a1: LvalueRef<Const<CxxAllocator<Ptr<Pool_Block>>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Anything {
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return
            .write({ operator_lt_4(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
    }
}
pub fn __cpp2rust_init_globals() {}
