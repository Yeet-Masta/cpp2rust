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
pub struct itimerspec {
    pub it_interval: ::libc::timespec,
    pub it_value: ::libc::timespec,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union sigval {
    pub sival_int: i32,
    pub sival_ptr: *mut ::libc::c_void,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_node_t_ {
    __empty: u8,
}
impl std_default_delete_node_t_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut node_t) {
        let this = (this.as_ptr() as *const std_default_delete_node_t_);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<node_t>()) > (0_usize)),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_node_t_ptr__std_default_delete_node_t___true_ {
    pub pointer_: *mut node_t,
}
impl std___unique_ptr_data_node_t_ptr__std_default_delete_node_t___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut node_t) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut node_t) {
        let this = (this.as_ptr()
            as *mut std___unique_ptr_data_node_t_ptr__std_default_delete_node_t___true_);
        let mut deleter: std_default_delete_node_t_ = <std_default_delete_node_t_>::default();
        std_default_delete_node_t_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
impl std_unique_ptr_node_t__std_default_delete_node_t__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut node_t) {
        std___unique_ptr_data_node_t_ptr__std_default_delete_node_t___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_node_t__std_default_delete_node_t__ {
    data_: std___unique_ptr_data_node_t_ptr__std_default_delete_node_t___true_,
}
impl std_unique_ptr_node_t__std_default_delete_node_t__ {
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<node_t> {
        let this = (this.as_ptr() as *const std_unique_ptr_node_t__std_default_delete_node_t__);
        return LvalueRef::bind(&mut (*(*this).data_.pointer_));
    }
}
impl Destructible for std_unique_ptr_node_t__std_default_delete_node_t__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_unique_ptr_node_t__std_default_delete_node_t__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut node_t = (*this).data_.pointer_;
                std___unique_ptr_data_node_t_ptr__std_default_delete_node_t___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
pub unsafe fn make_unique_0(
    __return: *mut std_unique_ptr_node_t__std_default_delete_node_t__,
    args: RvalueRef<node_t>,
) {
    let args = (args.as_ptr() as *mut node_t);
    std_unique_ptr_node_t__std_default_delete_node_t__::constructor_3_1(
        __return,
        (Box::leak(Box::new((*args))) as *mut node_t),
    );
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct node_t {
    pub left: *mut node_t,
    pub right: *mut node_t,
    pub value: i32,
}
pub unsafe fn find_1(mut node: *mut node_t, mut value: i32) -> *mut node_t {
    if ((value) < ((*node).value)) && (!(((*node).left).is_null())) {
        return find_1((*node).left, value);
    } else if ((value) > ((*node).value)) && (!(((*node).right).is_null())) {
        return find_1((*node).right, value);
    } else if ((value) == ((*node).value)) {
        return node;
    }
    return std::ptr::null_mut();
}
pub unsafe fn insert_2(mut node: *mut node_t, mut new_node: *mut node_t) -> *mut node_t {
    if (node).is_null() {
        return new_node;
    }
    if (((*new_node).value) < ((*node).value)) {
        (*node).left = insert_2((*node).left, new_node);
    } else if (((*new_node).value) > ((*node).value)) {
        (*node).right = insert_2((*node).right, new_node);
    }
    return node;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(
        tree,
        (std_unique_ptr_node_t__std_default_delete_node_t__),
        |tree| {
            temporary!(__tmp_0: node_t = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_0 = node_t {
                        left: std::ptr::null_mut(),
                        right: std::ptr::null_mut(),
                        value: 0,
                    }
                );
                make_unique_0(tree, RvalueRef::bind(&mut __tmp_0))
            })
        }
    );
    object!(
        n1,
        (std_unique_ptr_node_t__std_default_delete_node_t__),
        |n1| {
            temporary!(__tmp_1: node_t = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_1 = node_t {
                        left: std::ptr::null_mut(),
                        right: std::ptr::null_mut(),
                        value: 1,
                    }
                );
                make_unique_0(n1, RvalueRef::bind(&mut __tmp_1))
            })
        }
    );
    object!(
        n2,
        (std_unique_ptr_node_t__std_default_delete_node_t__),
        |n2| {
            temporary!(__tmp_2: node_t = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_2 = node_t {
                        left: std::ptr::null_mut(),
                        right: std::ptr::null_mut(),
                        value: 2,
                    }
                );
                make_unique_0(n2, RvalueRef::bind(&mut __tmp_2))
            })
        }
    );
    object!(
        n3,
        (std_unique_ptr_node_t__std_default_delete_node_t__),
        |n3| {
            temporary!(__tmp_3: node_t = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_3 = node_t {
                        left: std::ptr::null_mut(),
                        right: std::ptr::null_mut(),
                        value: 3,
                    }
                );
                make_unique_0(n3, RvalueRef::bind(&mut __tmp_3))
            })
        }
    );
    object!(
        n4,
        (std_unique_ptr_node_t__std_default_delete_node_t__),
        |n4| {
            temporary!(__tmp_4: node_t = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_4 = node_t {
                        left: std::ptr::null_mut(),
                        right: std::ptr::null_mut(),
                        value: 4,
                    }
                );
                make_unique_0(n4, RvalueRef::bind(&mut __tmp_4))
            })
        }
    );
    let mut ptr1: *mut node_t =
        (&mut (*((std_unique_ptr_node_t__std_default_delete_node_t__::operator_deref(
            LvalueRef::bind(&raw const tree),
        ))
        .as_ptr() as *mut node_t)) as *mut node_t);
    ptr1 = insert_2(
        ptr1,
        (&mut (*((std_unique_ptr_node_t__std_default_delete_node_t__::operator_deref(
            LvalueRef::bind(&raw const n1),
        ))
        .as_ptr() as *mut node_t)) as *mut node_t),
    );
    ptr1 = insert_2(
        ptr1,
        (&mut (*((std_unique_ptr_node_t__std_default_delete_node_t__::operator_deref(
            LvalueRef::bind(&raw const n2),
        ))
        .as_ptr() as *mut node_t)) as *mut node_t),
    );
    ptr1 = insert_2(
        ptr1,
        (&mut (*((std_unique_ptr_node_t__std_default_delete_node_t__::operator_deref(
            LvalueRef::bind(&raw const n3),
        ))
        .as_ptr() as *mut node_t)) as *mut node_t),
    );
    ptr1 = insert_2(
        ptr1,
        (&mut (*((std_unique_ptr_node_t__std_default_delete_node_t__::operator_deref(
            LvalueRef::bind(&raw const n4),
        ))
        .as_ptr() as *mut node_t)) as *mut node_t),
    );
    assert!(
        ((((*find_1(ptr1, 0,)).value) == (0))
            && (((*find_1(ptr1, 1,)).value) == (1))
            && (((*find_1(ptr1, 2,)).value) == (2))
            && (((*find_1(ptr1, 3,)).value) == (3))
            && (((*find_1(ptr1, 4,)).value) == (4))
            && ((find_1(ptr1, 5,)).is_null()))
    );
    return 0;
}
impl MoveAssignable for std_unique_ptr_node_t__std_default_delete_node_t__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_node_t__std_default_delete_node_t__::move_assign is never defined"
        )
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
