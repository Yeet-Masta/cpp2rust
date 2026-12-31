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
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct itimerspec {
    #[offset(0)]
    #[byte_size(16)]
    pub it_interval: libcc2rs::Timespec,
    #[offset(16)]
    #[byte_size(16)]
    pub it_value: libcc2rs::Timespec,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct sigval {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl sigval {
    pub fn sival_int(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn sival_ptr(this: Ptr<Self>) -> Ptr<AnyPtr> {
        this.reinterpret_cast()
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_node_t_ {}
impl std_default_delete_node_t_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<node_t>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((24usize > 0_usize), "sizeof(T) > 0");;
        p.delete();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_node_t_ptr__std_default_delete_node_t___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<node_t>,
}
impl std___unique_ptr_data_node_t_ptr__std_default_delete_node_t___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<node_t>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<node_t>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_node_t_> =
            Rc::new(RefCell::new(<std_default_delete_node_t_>::default()));
        std_default_delete_node_t_::operator_call(
            LvalueRef::bind(deleter.as_pointer()),
            (p).clone(),
        );
    }
}
impl std_unique_ptr_node_t__std_default_delete_node_t__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<node_t>) {
        std___unique_ptr_data_node_t_ptr__std_default_delete_node_t___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_node_t__std_default_delete_node_t__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_node_t_ptr__std_default_delete_node_t___true_,
}
impl std_unique_ptr_node_t__std_default_delete_node_t__ {
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<node_t> {
        let this = this.const_cast();
        return LvalueRef::bind(this.with(|__s| __s.data_.pointer_.clone()));
    }
}
impl Destructible for std_unique_ptr_node_t__std_default_delete_node_t__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((this.with(|__s| __s.data_.pointer_.clone())).is_null()) {
            ({
                std___unique_ptr_data_node_t_ptr__std_default_delete_node_t___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    this.with(|__s| __s.data_.pointer_.clone()),
                )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<node_t>::null());
    }
}
pub fn make_unique_0(
    __return: Ptr<std_unique_ptr_node_t__std_default_delete_node_t__>,
    args: RvalueRef<node_t>,
) {
    let args = args.as_pointer();
    std_unique_ptr_node_t__std_default_delete_node_t__::constructor_3_1(__return.clone(), {
        Ptr::alloc((*args.upgrade().deref()).clone())
    });
    return;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(24)]
pub struct node_t {
    #[offset(0)]
    #[byte_size(8)]
    pub left: Ptr<node_t>,
    #[offset(8)]
    #[byte_size(8)]
    pub right: Ptr<node_t>,
    #[offset(16)]
    pub value: i32,
}
pub fn find_1(mut node: Ptr<node_t>, mut value: i32) -> Ptr<node_t> {
    if ({ value } < { node.with(|__s| __s.value) })
        && (!((node.with(|__s| __s.left.clone())).is_null()))
    {
        return ({ find_1(node.with(|__s| __s.left.clone()), value) });
    } else if ({ value } > { node.with(|__s| __s.value) })
        && (!((node.with(|__s| __s.right.clone())).is_null()))
    {
        return ({ find_1(node.with(|__s| __s.right.clone()), value) });
    } else if ({ value } == { node.with(|__s| __s.value) }) {
        return node;
    }
    return Ptr::<node_t>::null();
}
pub fn insert_2(mut node: Ptr<node_t>, mut new_node: Ptr<node_t>) -> Ptr<node_t> {
    if (node).is_null() {
        return new_node;
    }
    if ({ new_node.with(|__s| __s.value) } < { node.with(|__s| __s.value) }) {
        let __rhs = ({ insert_2(node.with(|__s| __s.left.clone()), (new_node).clone()) });
        field!(node, left).write(__rhs);
    } else if ({ new_node.with(|__s| __s.value) } > { node.with(|__s| __s.value) }) {
        let __rhs = ({ insert_2(node.with(|__s| __s.right.clone()), (new_node).clone()) });
        field!(node, right).write(__rhs);
    }
    return node;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(
        tree,
        (std_unique_ptr_node_t__std_default_delete_node_t__),
        |tree| {
            temporary!(__tmp_0: Value<node_t > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_0 = Rc::new(RefCell::new(node_t {
                        left: Ptr::<node_t>::null(),
                        right: Ptr::<node_t>::null(),
                        value: 0,
                    }))
                );
                make_unique_0(tree.clone(), RvalueRef::bind(__tmp_0.as_pointer()))
            })
        }
    );
    object!(
        n1,
        (std_unique_ptr_node_t__std_default_delete_node_t__),
        |n1| {
            temporary!(__tmp_1: Value<node_t > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_1 = Rc::new(RefCell::new(node_t {
                        left: Ptr::<node_t>::null(),
                        right: Ptr::<node_t>::null(),
                        value: 1,
                    }))
                );
                make_unique_0(n1.clone(), RvalueRef::bind(__tmp_1.as_pointer()))
            })
        }
    );
    object!(
        n2,
        (std_unique_ptr_node_t__std_default_delete_node_t__),
        |n2| {
            temporary!(__tmp_2: Value<node_t > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_2 = Rc::new(RefCell::new(node_t {
                        left: Ptr::<node_t>::null(),
                        right: Ptr::<node_t>::null(),
                        value: 2,
                    }))
                );
                make_unique_0(n2.clone(), RvalueRef::bind(__tmp_2.as_pointer()))
            })
        }
    );
    object!(
        n3,
        (std_unique_ptr_node_t__std_default_delete_node_t__),
        |n3| {
            temporary!(__tmp_3: Value<node_t > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_3 = Rc::new(RefCell::new(node_t {
                        left: Ptr::<node_t>::null(),
                        right: Ptr::<node_t>::null(),
                        value: 3,
                    }))
                );
                make_unique_0(n3.clone(), RvalueRef::bind(__tmp_3.as_pointer()))
            })
        }
    );
    object!(
        n4,
        (std_unique_ptr_node_t__std_default_delete_node_t__),
        |n4| {
            temporary!(__tmp_4: Value<node_t > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_4 = Rc::new(RefCell::new(node_t {
                        left: Ptr::<node_t>::null(),
                        right: Ptr::<node_t>::null(),
                        value: 4,
                    }))
                );
                make_unique_0(n4.clone(), RvalueRef::bind(__tmp_4.as_pointer()))
            })
        }
    );
    let mut ptr1: Ptr<node_t> = (({
        std_unique_ptr_node_t__std_default_delete_node_t__::operator_deref(LvalueRef::bind(
            tree.as_pointer(),
        ))
    })
    .as_pointer());
    ptr1 = ({
        insert_2(
            (ptr1).clone(),
            (({
                std_unique_ptr_node_t__std_default_delete_node_t__::operator_deref(LvalueRef::bind(
                    n1.as_pointer(),
                ))
            })
            .as_pointer()),
        )
    });
    ptr1 = ({
        insert_2(
            (ptr1).clone(),
            (({
                std_unique_ptr_node_t__std_default_delete_node_t__::operator_deref(LvalueRef::bind(
                    n2.as_pointer(),
                ))
            })
            .as_pointer()),
        )
    });
    ptr1 = ({
        insert_2(
            (ptr1).clone(),
            (({
                std_unique_ptr_node_t__std_default_delete_node_t__::operator_deref(LvalueRef::bind(
                    n3.as_pointer(),
                ))
            })
            .as_pointer()),
        )
    });
    ptr1 = ({
        insert_2(
            (ptr1).clone(),
            (({
                std_unique_ptr_node_t__std_default_delete_node_t__::operator_deref(LvalueRef::bind(
                    n4.as_pointer(),
                ))
            })
            .as_pointer()),
        )
    });
    assert!(
        ((({ find_1((ptr1).clone(), 0,) }).with(|__s| __s.value) == 0)
            && (({ find_1((ptr1).clone(), 1,) }).with(|__s| __s.value) == 1)
            && (({ find_1((ptr1).clone(), 2,) }).with(|__s| __s.value) == 2)
            && (({ find_1((ptr1).clone(), 3,) }).with(|__s| __s.value) == 3)
            && (({ find_1((ptr1).clone(), 4,) }).with(|__s| __s.value) == 4)
            && (({ find_1((ptr1).clone(), 5,) }).is_null()))
    );
    return 0;
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
impl MoveAssignable for std_unique_ptr_node_t__std_default_delete_node_t__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_node_t__std_default_delete_node_t__::move_assign is never defined"
        )
    }
}
pub fn __cpp2rust_init_globals() {}
