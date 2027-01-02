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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union Pool_Item {
    pub next: *mut Pool_Item,
    pub data: [libc::c_char; 64],
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Pool_Block {
    pub items: [Pool_Item; 4],
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Pool {
    blocks_: CxxVector<*mut Pool_Block>,
    free_: *mut Pool_Item,
    pub reused: i32,
}
impl Pool {
    pub unsafe fn allocate(this: LvalueRef<Self>) -> *mut ::libc::c_void {
        let this = this.as_ptr() as *mut Pool;
        if !(!((*this).free_).is_null()) {
            let mut block: *mut Pool_Block =
                Box::leak(Box::<Pool_Block>::new(<Pool_Block>::default())) as *mut Pool_Block;
            CxxVector::push_back((&mut (*this).blocks_).bind_lvalue(), block);
            {
                let mut i: i32 = 0;
                'loop_: while (i) < (3) {
                    'for_body: {
                        (*block).items[(i) as usize].next =
                            (*block).items.as_mut_ptr().offset(((i) + (1)) as isize)
                                as *mut Pool_Item;
                    }
                    i.prefix_inc();
                }
            }
            (*block).items[(3) as usize].next = std::ptr::null_mut();
            (*this).free_ = (*block).items.as_mut_ptr();
        } else {
            (*this).reused.prefix_inc();
        }
        let mut item: *mut Pool_Item = (*this).free_;
        (*this).free_ = (*item).next;
        return item as *mut ::libc::c_void;
    }
    pub unsafe fn release(this: LvalueRef<Self>, mut memory: *mut ::libc::c_void) {
        let this = this.as_ptr() as *mut Pool;
        let mut item: *mut Pool_Item = memory as *mut Pool_Item;
        (*item).next = (*this).free_;
        (*this).free_ = item;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Constructor::construct(&raw mut (*this).blocks_, ());
        (&raw mut (*this).free_).write(std::ptr::null_mut());
        (&raw mut (*this).reused).write(0);
    }
}
impl Destructible for Pool {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Pool;
        {
            let mut __begin1: RandomAccessIterator<*mut Pool_Block> = ((*this).blocks_).begin();
            let mut __end1: RandomAccessIterator<*mut Pool_Block> = ((*this).blocks_).end();
            'loop_: for _ in Iterator::new(
                (&mut __begin1).bind_lvalue(),
                (&mut __end1).bind_lvalue_const(),
            ) {
                let mut block: *mut Pool_Block =
                    *((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                        as *mut *mut Pool_Block);
                {
                    let __p = block;
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
            }
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).blocks_));
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Node {
    pub __vptr: VPtr<Node_VTable>,
    pub pool: *mut Pool,
}
pub struct Node_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut Node, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut Node),
    pub __destroy: unsafe fn(*mut Node),
    pub name: unsafe fn(LvalueRef<Const<Node>>, *mut Vec<libc::c_char>),
}
impl Node {
    const __VTABLE_0: Node_VTable = Node_VTable {
        __type: TypeInfo::of::<Node>(c"4Node"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        name: |__this, __a0| pure_virtual_call(),
    };
    pub unsafe fn name_virtual(this: LvalueRef<Const<Node>>, __a0: *mut Vec<libc::c_char>) {
        let __f = (*(this.as_ptr() as *const Node)).__vptr.get().name;
        __f(this, __a0)
    }
}
impl Node {
    unsafe fn delete_virtual(__p: *mut Node) {
        let __p = __p as *mut Node;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Node {
    unsafe fn destroy_virtual(this: LvalueRef<Node>) {
        let __p = this.as_ptr() as *mut Node;
        let __p = __p as *mut Node;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Node {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Node>>) {
        let _a0 = _a0.as_ptr() as *const Node;
        (&raw mut (*this).__vptr).write(VPtr::new(&Node::__VTABLE_0));
        (&raw mut (*this).pool).write((*_a0).pool);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&Node::__VTABLE_0));
        (&raw mut (*this).pool).write(std::ptr::null_mut());
    }
}
impl Destructible for Node {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Node;
        (&raw mut (*this).__vptr).write(VPtr::new(&Node::__VTABLE_0));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct Text {
    pub __base: Node,
    pub text: Vec<libc::c_char>,
}
impl Text {
    const __VTABLE_0: Node_VTable = Node_VTable {
        __type: TypeInfo::of::<Text>(c"4Text"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, Text, __base) as *mut Text;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Text>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, Text, __base) as *mut Text;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, Text, __base) as *mut Text;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        name: |__this, __a0| unsafe {
            Text::name(
                LvalueRef::bind(
                    derived_ptr!(__this.as_ptr() as *const Node, Text, __base) as *const Text
                ),
                __a0,
            )
        },
    };
    pub unsafe fn name_virtual(this: LvalueRef<Const<Text>>, __a0: *mut Vec<libc::c_char>) {
        Node::name_virtual(
            LvalueRef::bind(base_ptr!(this.as_ptr() as *const Text, __base) as *const Node),
            __a0,
        )
    }
}
impl Text {
    unsafe fn delete_virtual(__p: *mut Text) {
        let __p = base_ptr!(__p, __base) as *mut Node;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Text {
    unsafe fn destroy_virtual(this: LvalueRef<Text>) {
        let __p = this.as_ptr() as *mut Text;
        let __p = base_ptr!(__p, __base) as *mut Node;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Text {
    pub unsafe fn constructor_1(this: *mut Self, t: ParameterObject<Vec<libc::c_char>>) {
        let t = t.as_ptr() as *mut Vec<libc::c_char>;
        Node::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Text::__VTABLE_0));
        (&raw mut (*this).text).write(std::mem::replace(&mut (*t), vec![0]));
    }
    pub unsafe fn name(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const Text;
        __return.write({
            let mut __s =
                ::std::slice::from_raw_parts(c"text ".as_ptr(), libc::strlen(c"text ".as_ptr()))
                    .to_vec();
            __s.extend_from_slice(&(*this).text);
            __s
        });
        return;
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<Text>>) {
        let _a0 = _a0.as_ptr() as *const Text;
        Node::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Text::__VTABLE_0));
        (&raw mut (*this).text).write(((*_a0).text).clone());
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<Text>) {
        let _a0 = _a0.as_ptr() as *mut Text;
        Node::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Text::__VTABLE_0));
        (&raw mut (*this).text).write(std::mem::replace(&mut (*_a0).text, vec![0]));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Number {
    pub __base: Node,
    pub value: i32,
}
impl Number {
    const __VTABLE_0: Node_VTable = Node_VTable {
        __type: TypeInfo::of::<Number>(c"6Number"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, Number, __base) as *mut Number;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Number>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, Number, __base) as *mut Number;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, Number, __base) as *mut Number;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        name: |__this, __a0| unsafe {
            Number::name(
                LvalueRef::bind(
                    derived_ptr!(__this.as_ptr() as *const Node, Number, __base) as *const Number
                ),
                __a0,
            )
        },
    };
    pub unsafe fn name_virtual(this: LvalueRef<Const<Number>>, __a0: *mut Vec<libc::c_char>) {
        Node::name_virtual(
            LvalueRef::bind(base_ptr!(this.as_ptr() as *const Number, __base) as *const Node),
            __a0,
        )
    }
}
impl Number {
    unsafe fn delete_virtual(__p: *mut Number) {
        let __p = base_ptr!(__p, __base) as *mut Node;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Number {
    unsafe fn destroy_virtual(this: LvalueRef<Number>) {
        let __p = this.as_ptr() as *mut Number;
        let __p = base_ptr!(__p, __base) as *mut Node;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Number {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        Node::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Number::__VTABLE_0));
        (&raw mut (*this).value).write(v);
    }
    pub unsafe fn name(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const Number;
        __return.write(
            i32::format_into((*this).value, &mut std::fmt::NumBuffer::new())
                .bytes()
                .map(|__b| __b as libc::c_char)
                .chain([0])
                .collect::<Vec<_>>(),
        );
        return;
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<Number>>) {
        let _a0 = _a0.as_ptr() as *const Number;
        Node::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Number::__VTABLE_0));
        (&raw mut (*this).value).write((*_a0).value);
    }
}
impl Destructible for Number {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Number;
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Number::__VTABLE_0));
        libc::printf(c"~%d ".as_ptr() as *const libc::c_char, (*this).value);
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
pub unsafe fn create_1(
    pool: LvalueRef<Pool>,
    args: ParameterObject<Vec<libc::c_char>>,
) -> *mut Node {
    let args = args.as_ptr() as *mut Vec<libc::c_char>;
    let pool = pool.as_ptr() as *mut Pool;
    const _: () = assert!(
        (::std::mem::size_of::<Text>()) <= (64_usize),
        "sizeof(T) <= 64"
    );;
    let mut node: *mut Text = {
        temporary!(__tmp_0: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            let __p: *mut Text = (Pool::allocate(LvalueRef::bind(&raw mut (*pool)))).cast();
            Text::constructor_1(
                __p,
                ParameterObject::bind(temporary!(__tmp_0 = (*args).clone())),
            );
            __p
        }
    };
    (*node).__base.pool = pool;
    return base_ptr!(node, __base) as *mut Node;
}
pub unsafe fn create_2(pool: LvalueRef<Pool>, mut args: i32) -> *mut Node {
    let pool = pool.as_ptr() as *mut Pool;
    const _: () = assert!(
        (::std::mem::size_of::<Number>()) <= (64_usize),
        "sizeof(T) <= 64"
    );;
    let mut node: *mut Number = {
        let __p: *mut Number = (Pool::allocate(LvalueRef::bind(&raw mut (*pool)))).cast();
        Number::constructor_1(__p, args);
        __p
    };
    (*node).__base.pool = pool;
    return base_ptr!(node, __base) as *mut Node;
}
pub unsafe fn destroy_3(mut node: *mut Node) {
    let mut pool: *mut Pool = (*node).pool;
    Node::destroy_virtual(LvalueRef::bind(&raw mut (*node)));
    Pool::release(
        LvalueRef::bind(&raw mut (*pool)),
        node as *mut ::libc::c_void,
    );
}
pub unsafe fn operator_lt_4(
    _a0: LvalueRef<Const<Anything>>,
    _a1: LvalueRef<Const<Anything>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const Anything;
    let _a1 = _a1.as_ptr() as *const Anything;
    return false;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Anything {
    __empty: EmptyObject,
}
pub unsafe fn room_5(c: LvalueRef<Const<[libc::c_char; 16]>>, mut used: usize) -> bool {
    let c = c.as_ptr() as *const [libc::c_char; 16];
    return (((16 as usize).wrapping_sub(used)) < (13_usize))
        && (((used).wrapping_add(1_usize)) < ((16 as usize).wrapping_sub(1_usize)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(pool, Pool::constructor_1());
    {
        let mut round: i32 = 0;
        'loop_: while (round) < (3) {
            'for_body: {
                let mut a: *mut Node = {
                    temporary!(__tmp_1: Vec<libc::c_char> = ZeroInitialization::zero_init());
                    {
                        temporary!(
                            __tmp_1 = std::slice::from_raw_parts(
                                c"abc".as_ptr(),
                                (0..)
                                    .take_while(|&i| *(c"abc".as_ptr()).add(i) != 0)
                                    .count()
                                    + 1
                            )
                            .to_vec()
                        );
                        create_1(
                            LvalueRef::bind(&mut pool),
                            ParameterObject::bind(&mut __tmp_1),
                        )
                    }
                };
                let mut b: *mut Node = create_2(LvalueRef::bind(&mut pool), round);
                {
                    temporary!(__tmp_2: Vec<libc::c_char> = ZeroInitialization::zero_init());
                    temporary!(__tmp_3: Vec<libc::c_char> = ZeroInitialization::zero_init());
                    libc::printf(
                        c"%s, %s\n".as_ptr() as *const libc::c_char,
                        (*temporary!(
                            __tmp_2,
                            Node::name_virtual(
                                LvalueRef::bind(&raw const (*(a).cast_const())),
                                &raw mut __tmp_2,
                            )
                        ))
                        .as_ptr(),
                        (*temporary!(
                            __tmp_3,
                            Node::name_virtual(
                                LvalueRef::bind(&raw const (*(b).cast_const())),
                                &raw mut __tmp_3,
                            )
                        ))
                        .as_ptr(),
                    )
                };
                destroy_3(a);
                let mut c: *mut Node = create_2(LvalueRef::bind(&mut pool), (10) + (round));
                let mut d: *mut Node = {
                    temporary!(__tmp_4: Vec<libc::c_char> = ZeroInitialization::zero_init());
                    {
                        temporary!(
                            __tmp_4 = vec!['x' as libc::c_char; (30_usize) as usize]
                                .iter()
                                .cloned()
                                .chain(std::iter::once(0))
                                .collect::<Vec<_>>()
                        );
                        create_1(
                            LvalueRef::bind(&mut pool),
                            ParameterObject::bind(&mut __tmp_4),
                        )
                    }
                };
                {
                    temporary!(__tmp_5: Vec<libc::c_char> = ZeroInitialization::zero_init());
                    temporary!(__tmp_6: Vec<libc::c_char> = ZeroInitialization::zero_init());
                    libc::printf(
                        c"%s, %s\n".as_ptr() as *const libc::c_char,
                        (*temporary!(
                            __tmp_5,
                            Node::name_virtual(
                                LvalueRef::bind(&raw const (*(c).cast_const())),
                                &raw mut __tmp_5,
                            )
                        ))
                        .as_ptr(),
                        (*temporary!(
                            __tmp_6,
                            Node::name_virtual(
                                LvalueRef::bind(&raw const (*(d).cast_const())),
                                &raw mut __tmp_6,
                            )
                        ))
                        .as_ptr(),
                    )
                };
                destroy_3(d);
                destroy_3(b);
                destroy_3(c);
            }
            round.prefix_inc();
        }
    }
    libc::printf(c"\n%d\n".as_ptr() as *const libc::c_char, pool.reused);
    let mut p: (Vec<libc::c_char>, Anything) = (
        std::slice::from_raw_parts(
            c"k".as_ptr(),
            (0..).take_while(|&i| *(c"k".as_ptr()).add(i) != 0).count() + 1,
        )
        .to_vec(),
        <Anything>::default(),
    );
    let _dtor_p = DestroyGuard::new(&raw mut p);
    let mut q: (Vec<libc::c_char>, Anything) = (
        std::slice::from_raw_parts(
            c"l".as_ptr(),
            (0..).take_while(|&i| *(c"l".as_ptr()).add(i) != 0).count() + 1,
        )
        .to_vec(),
        <Anything>::default(),
    );
    let _dtor_q = DestroyGuard::new(&raw mut q);
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (LessThanComparable::is_less((&mut p).bind_lvalue_const(), (&mut q).bind_lvalue_const()))
            as i32,
        (LessThanComparable::is_less((&mut q).bind_lvalue_const(), (&mut p).bind_lvalue_const()))
            as i32,
    );
    let mut buffer: [libc::c_char; 16] = [0 as libc::c_char; 16];
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        room_5(LvalueRef::bind(&buffer), 5_usize) as i32,
    );
    0
}
pub unsafe fn allocator_allocate_6(
    self_: LvalueRef<CxxAllocator<*mut Pool_Block>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut *mut Pool_Block {
    let self_ = self_.as_ptr() as *mut CxxAllocator<*mut Pool_Block>;
    return <CxxAllocator<*mut Pool_Block> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_7(_a0: LvalueRef<Const<CxxAllocator<*mut Pool_Block>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<*mut Pool_Block>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<*mut Pool_Block>() as u64) as usize;
}
pub unsafe fn allocator_construct_8(
    _a0: LvalueRef<CxxAllocator<*mut Pool_Block>>,
    mut object: *mut *mut Pool_Block,
    args: LvalueRef<Const<*mut Pool_Block>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<*mut Pool_Block>;
    let args = args.as_ptr() as *const *mut Pool_Block;
    {
        let __p: *mut *mut Pool_Block = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_9(
    _a0: LvalueRef<CxxAllocator<*mut Pool_Block>>,
    mut object: *mut *mut Pool_Block,
    args: RvalueRef<*mut Pool_Block>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<*mut Pool_Block>;
    let args = args.as_ptr() as *mut *mut Pool_Block;
    {
        let __p: *mut *mut Pool_Block = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_destroy_10(
    _a0: LvalueRef<CxxAllocator<*mut Pool_Block>>,
    mut object: *mut *mut Pool_Block,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<*mut Pool_Block>;
}
pub unsafe fn allocator_operator_EqualEqual_11(
    _a0: LvalueRef<Const<CxxAllocator<*mut Pool_Block>>>,
    _a1: LvalueRef<Const<CxxAllocator<*mut Pool_Block>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<*mut Pool_Block>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<*mut Pool_Block>;
    return true;
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Anything {
    type Result = bool;
    unsafe fn less(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.as_ptr() as *const Self;
        let b = b.as_ptr() as *const Self;
        __return.write({
            let _arg0: *const Self = a;
            operator_lt_4(LvalueRef::bind(_arg0), LvalueRef::bind(b))
        });
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
