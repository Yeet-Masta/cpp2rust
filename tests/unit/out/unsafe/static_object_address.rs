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
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Base {
    pub __vptr: VPtr<Base_VTable>,
    pub value: i32,
    pub self_: *mut Base,
}
pub struct Base_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut Base, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut Base),
    pub __destroy: unsafe fn(*mut Base),
}
impl Base {
    const __VTABLE_0: Base_VTable = Base_VTable {
        __type: TypeInfo::of::<Base>(c"4Base"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Base>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl Polymorphic for Base {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut Base) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut Base);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl Base {
    unsafe fn delete_virtual(__p: *mut Base) {
        let __p = (__p as *mut Base);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Base {
    unsafe fn destroy_virtual(this: LvalueRef<Base>) {
        let __p = (this.as_ptr() as *mut Base);
        let __p = (__p as *mut Base);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Base {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Base>>) {
        let _a0 = (_a0.as_ptr() as *const Base);
        (&raw mut (*this).__vptr).write(VPtr::new(&Base::__VTABLE_0));
        (&raw mut (*this).value).write((*_a0).value);
        (&raw mut (*this).self_).write((*_a0).self_);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&Base::__VTABLE_0));
        (&raw mut (*this).value).write(7);
        (&raw mut (*this).self_).write(this);
    }
}
impl Destructible for Base {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Base);
        (&raw mut (*this).__vptr).write(VPtr::new(&Base::__VTABLE_0));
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
pub struct Derived {
    #[not_assigned]
    pub __vbase_ptr: *mut Base,
    pub __vbase: VirtualBase<Base>,
    pub added: i32,
}
impl Derived {
    const __VTABLE_0: Base_VTable = Base_VTable {
        __type: TypeInfo::of::<Derived>(c"7Derived"),
        __cast: |__this, __type| unsafe {
            let __p = (VirtualBase::<Base>::owner(__this as *mut _) as *mut Derived);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Derived>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Base>() {
                return (virtual_base_ptr!(__p, __vbase_ptr) as *mut Base).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (VirtualBase::<Base>::owner(__this as *mut _) as *mut Derived);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (VirtualBase::<Base>::owner(__this as *mut _) as *mut Derived);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl Upcast<Base> for Derived {
    unsafe fn upcast(__p: *mut Derived) -> *mut Base {
        (virtual_base_ptr!(__p, __vbase_ptr) as *mut Base)
    }
}
impl Polymorphic for Derived {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut Derived) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (virtual_base_ptr!(__p, __vbase_ptr) as *mut Base);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl Derived {
    unsafe fn delete_virtual(__p: *mut Derived) {
        let __p = (virtual_base_ptr!(__p, __vbase_ptr) as *mut Base);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Derived {
    unsafe fn destroy_virtual(this: LvalueRef<Derived>) {
        let __p = (this.as_ptr() as *mut Derived);
        let __p = (virtual_base_ptr!(__p, __vbase_ptr) as *mut Base);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Derived {
    pub unsafe fn constructor_1(this: *mut Self, mut added: i32) {
        Self::constructor_1_base(this, true, added)
    }
    pub unsafe fn constructor_1_base(this: *mut Self, __complete: bool, mut added: i32) {
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            Base::constructor_1((*this).__vbase_ptr);
        }
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&Derived::__VTABLE_0));
        (&raw mut (*this).added).write(added);
    }
    pub unsafe fn sum(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const Derived);
        return if ((((*(*this).__vbase_ptr).self_).cast_const())
            == (&(*(*this).__vbase_ptr) as *const Base))
        {
            (((*(*this).__vbase_ptr).value) + ((*this).added))
        } else {
            -1_i32
        };
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<Derived>>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub unsafe fn constructor_3_base(
        this: *mut Self,
        __complete: bool,
        _a0: LvalueRef<Const<Derived>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const Derived);
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            Base::constructor_2((*this).__vbase_ptr, LvalueRef::bind((*_a0).__vbase_ptr));
        }
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&Derived::__VTABLE_0));
        (&raw mut (*this).added).write((*_a0).added);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<Derived>) {
        Self::constructor_4_base(this, true, _a0)
    }
    pub unsafe fn constructor_4_base(this: *mut Self, __complete: bool, _a0: RvalueRef<Derived>) {
        let _a0 = (_a0.as_ptr() as *mut Derived);
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            Base::constructor_2((*this).__vbase_ptr, LvalueRef::bind((*_a0).__vbase_ptr));
        }
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&Derived::__VTABLE_0));
        (&raw mut (*this).added).write((*_a0).added);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct List {
    pub next: *mut List,
    pub previous: *mut List,
}
impl List {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).next).write(this);
        (&raw mut (*this).previous).write(this);
    }
    pub unsafe fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const List);
        return ((((*this).next).cast_const()) == (this));
    }
    pub unsafe fn insert(this: LvalueRef<Self>, node: LvalueRef<List>) {
        let this = (this.as_ptr() as *mut List);
        let node = (node.as_ptr() as *mut List);
        (*node).next = (*this).next;
        (*node).previous = this;
        (*(*this).next).previous = (node);
        (*this).next = (node);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Buffer {
    pub chars: [libc::c_char; 4],
    pub end: *mut libc::c_char,
}
impl Buffer {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).chars).write([(0 as libc::c_char); 4]);
        (&raw mut (*this).end).write((*this).chars.as_mut_ptr());
    }
    pub unsafe fn push(this: LvalueRef<Self>, mut c: libc::c_char) {
        let this = (this.as_ptr() as *mut Buffer);
        (*(*this).end.postfix_inc()) = c;
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> i64 {
        let this = (this.as_ptr() as *const Buffer);
        return (((*this).end as usize)
            .wrapping_sub((*this).chars.as_ptr() as usize)
            .cast_signed()
            / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Holder {
    pub id: i32,
    pub buffer: Buffer,
}
impl Holder {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).id).write(1);
        Buffer::constructor_1(&raw mut (*this).buffer);
    }
}
pub static mut first_0: std::cell::LazyCell<*mut Registered> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Registered {
    pub next: *mut Registered,
    pub id: i32,
}
impl Registered {
    pub unsafe fn constructor_1(this: *mut Self, mut id: i32) {
        (&raw mut (*this).next).write((*std::cell::LazyCell::force_mut(&mut *&raw mut first_0)));
        (&raw mut (*this).id).write(id);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut first_0)) = this;
    }
}
impl Destructible for Registered {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Registered);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut first_0)) = std::ptr::null_mut();
    }
}
pub static mut one_1: std::cell::LazyCell<Box<Derived>> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: Box<Derived> = {
            let mut __v: Box<Derived> = Box::new(ZeroInitialization::zero_init());
            Derived::constructor_1(&raw mut *__v, 3);
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                &mut **std::cell::LazyCell::force_mut(&mut *&raw mut one_1),
            ))
        });
        __static
    }
});
pub static mut two_2: std::cell::LazyCell<Box<Derived>> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: Box<Derived> = {
            let mut __v: Box<Derived> = Box::new(ZeroInitialization::zero_init());
            Derived::constructor_1(&raw mut *__v, 4);
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                &mut **std::cell::LazyCell::force_mut(&mut *&raw mut two_2),
            ))
        });
        __static
    }
});
pub static mut list_3: std::cell::LazyCell<Box<List>> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: Box<List> = Box::new(ZeroInitialization::zero_init());
        List::constructor_1(&raw mut *__v);
        __v
    }
});
pub static mut pair_4: std::cell::LazyCell<Box<[List; 2]>> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: Box<[List; 2]> = Box::new(ZeroInitialization::zero_init());
        for __tmp_0 in 0..2 {
            List::constructor_1(&raw mut (*&raw mut *__v)[__tmp_0]);
        }
        __v
    }
});
pub static mut holder_5: std::cell::LazyCell<Box<Holder>> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: Box<Holder> = Box::new(ZeroInitialization::zero_init());
        Holder::constructor_1(&raw mut *__v);
        __v
    }
});
pub static mut r1_6: std::cell::LazyCell<Box<Registered>> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: Box<Registered> = {
            let mut __v: Box<Registered> = Box::new(ZeroInitialization::zero_init());
            Registered::constructor_1(&raw mut *__v, 1);
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                &mut **std::cell::LazyCell::force_mut(&mut *&raw mut r1_6),
            ))
        });
        __static
    }
});
pub static mut r2_7: std::cell::LazyCell<Box<Registered>> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: Box<Registered> = {
            let mut __v: Box<Registered> = Box::new(ZeroInitialization::zero_init());
            Registered::constructor_1(&raw mut *__v, 2);
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                &mut **std::cell::LazyCell::force_mut(&mut *&raw mut r2_7),
            ))
        });
        __static
    }
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Class {
    __empty: u8,
}
pub static mut list_8: std::cell::LazyCell<Box<List>> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: Box<List> = Box::new(ZeroInitialization::zero_init());
        List::constructor_1(&raw mut *__v);
        __v
    }
});
pub unsafe fn count_9() -> i32 {
    std::cell::LazyCell::force(&*&raw const buffer_10);
    Buffer::push(
        LvalueRef::bind(
            &raw mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut buffer_10)),
        ),
        ('a' as libc::c_char),
    );
    return (Buffer::size(LvalueRef::bind(
        &raw const (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut buffer_10)),
    )) as i32);
}
static mut buffer_10: std::cell::LazyCell<Box<Buffer>> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: Box<Buffer> = Box::new(ZeroInitialization::zero_init());
        Buffer::constructor_1(&raw mut *__v);
        __v
    }
});
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    assert!(
        ((Derived::sum(LvalueRef::bind(
            &raw const (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut one_1))
        ),)) == (10))
    );
    assert!(
        ((Derived::sum(LvalueRef::bind(
            &raw const (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut two_2))
        ),)) == (11))
    );
    assert!(
        (List::empty(LvalueRef::bind(
            &raw const (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut list_3))
        ),))
    );
    object!(node, List::constructor_1());
    List::insert(
        LvalueRef::bind(&raw mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut list_3))),
        LvalueRef::bind(&mut node),
    );
    assert!(
        ((!(List::empty(LvalueRef::bind(
            &raw const (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut list_3))
        ),)))
            && ((node.next)
                == (&raw mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut list_3))
                    as *mut List))
            && (((*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut list_3)).previous)
                == (&mut node as *mut List)))
    );
    assert!(
        ((List::empty(LvalueRef::bind(
            &raw const (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut pair_4))
                [(0) as usize]
        ),)) && (List::empty(LvalueRef::bind(
            &raw const (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut pair_4))
                [(1) as usize]
        ),)))
    );
    assert!(
        (List::empty(LvalueRef::bind(
            &raw const (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut list_8))
        ),))
    );
    Buffer::push(
        LvalueRef::bind(
            &raw mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut holder_5)).buffer,
        ),
        ('x' as libc::c_char),
    );
    assert!(
        (((Buffer::size(LvalueRef::bind(
            &raw const (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut holder_5)).buffer
        ),)) == (1_i64))
            && (((*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut holder_5))
                .buffer
                .chars[(0) as usize] as i32)
                == (('x' as libc::c_char) as i32)))
    );
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut first_0))
            == (&raw mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut r2_7))
                as *mut Registered))
            && (((*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut r2_7)).next)
                == (&raw mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut r1_6))
                    as *mut Registered))
            && (((*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut r1_6)).next).is_null()))
    );
    assert!((((count_9()) == (1)) && ((count_9()) == (2))));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const first_0);
    std::cell::LazyCell::force(&*&raw const one_1);
    std::cell::LazyCell::force(&*&raw const two_2);
    std::cell::LazyCell::force(&*&raw const list_3);
    std::cell::LazyCell::force(&*&raw const pair_4);
    std::cell::LazyCell::force(&*&raw const holder_5);
    std::cell::LazyCell::force(&*&raw const r1_6);
    std::cell::LazyCell::force(&*&raw const r2_7);
    std::cell::LazyCell::force(&*&raw const list_8);
}
