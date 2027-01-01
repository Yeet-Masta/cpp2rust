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
#[byte_size(24)]
pub struct Node {
    #[offset(0)]
    pub val: i32,
    #[offset(8)]
    #[byte_size(8)]
    pub next: Ptr<Node>,
    #[offset(16)]
    #[byte_size(8)]
    pub prev: Ptr<Node>,
}
impl Node {
    pub fn SetNext(this: LvalueRef<Self>, mut n: Ptr<Node>) {
        let this = this.as_pointer();
        field!(this, next).write((n).clone());
    }
    pub fn SetPrev(this: LvalueRef<Self>, mut p: Ptr<Node>) {
        let this = this.as_pointer();
        field!(this, prev).write((p).clone());
    }
}
pub fn Find_0(mut head: Ptr<Node>, mut idx: i32) -> Ptr<Node> {
    let mut curr: Ptr<Node> = (head).clone();
    {
        let mut i: i32 = 0;
        'loop_: while (i < idx) {
            'for_body: {
                curr = field!(curr, next).cloned();
            }
            i.postfix_inc();
        }
    }
    return curr;
}
pub fn FindBack_1(mut tail: Ptr<Node>, mut idx: i32) -> Ptr<Node> {
    let mut curr: Ptr<Node> = (tail).clone();
    {
        let mut i: i32 = 0;
        'loop_: while (i < idx) {
            'for_body: {
                curr = field!(curr, prev).cloned();
            }
            i.postfix_inc();
        }
    }
    return curr;
}
pub fn Append_2(head: LvalueRef<Node>, new_node: LvalueRef<Node>) {
    let head = head.as_pointer();
    let new_node = new_node.as_pointer();
    let mut curr: Ptr<Node> = (head).clone();
    'loop_: while !((field!(curr, next).cloned()).is_null()) {
        curr = field!(curr, next).cloned();
    }
    ({ Node::SetNext(LvalueRef::bind((curr).clone()), (new_node).clone()) });
    ({ Node::SetPrev(LvalueRef::bind((new_node).clone()), (curr).clone()) });
}
pub fn Delete_3(mut head: Ptr<Node>, mut val: i32) -> Ptr<Node> {
    let mut curr: Ptr<Node> = (head).clone();
    'loop_: while !((curr).is_null()) {
        if ({ field!(curr, val).read() } == { val }) {
            let mut prev: Ptr<Node> = field!(curr, prev).cloned();
            let mut next: Ptr<Node> = field!(curr, next).cloned();
            if !((prev).is_null()) {
                field!(prev, next).write((next).clone());
            }
            if !((next).is_null()) {
                field!(next, prev).write((prev).clone());
            }
            if !((prev).is_null()) {
                return head;
            } else {
                return next;
            }
        }
        curr = field!(curr, next).cloned();
    }
    return head;
}
pub fn Tail_4(mut head: Ptr<Node>) -> Ptr<Node> {
    let mut curr: Ptr<Node> = (head).clone();
    'loop_: while !((field!(curr, next).cloned()).is_null()) {
        curr = field!(curr, next).cloned();
    }
    return curr;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let n0: Value<Node> = Rc::new(RefCell::new(Node {
        val: 5,
        next: Ptr::<Node>::null(),
        prev: Ptr::<Node>::null(),
    }));
    let mut head: Ptr<Node> = (n0.as_pointer());
    let n1: Value<Node> = Rc::new(RefCell::new(Node {
        val: 4,
        next: Ptr::<Node>::null(),
        prev: Ptr::<Node>::null(),
    }));
    let n2: Value<Node> = Rc::new(RefCell::new(Node {
        val: 3,
        next: Ptr::<Node>::null(),
        prev: Ptr::<Node>::null(),
    }));
    let n3: Value<Node> = Rc::new(RefCell::new(Node {
        val: 2,
        next: Ptr::<Node>::null(),
        prev: Ptr::<Node>::null(),
    }));
    let n4: Value<Node> = Rc::new(RefCell::new(Node {
        val: 1,
        next: Ptr::<Node>::null(),
        prev: Ptr::<Node>::null(),
    }));
    let n5: Value<Node> = Rc::new(RefCell::new(Node {
        val: 0,
        next: Ptr::<Node>::null(),
        prev: Ptr::<Node>::null(),
    }));
    let n6: Value<Node> = Rc::new(RefCell::new(Node {
        val: -1_i32,
        next: Ptr::<Node>::null(),
        prev: Ptr::<Node>::null(),
    }));
    let n7: Value<Node> = Rc::new(RefCell::new(Node {
        val: -2_i32,
        next: Ptr::<Node>::null(),
        prev: Ptr::<Node>::null(),
    }));
    ({
        Append_2(
            LvalueRef::bind((head).clone()),
            LvalueRef::bind(n1.as_pointer()),
        )
    });
    ({
        Append_2(
            LvalueRef::bind((head).clone()),
            LvalueRef::bind(n2.as_pointer()),
        )
    });
    ({
        Append_2(
            LvalueRef::bind((head).clone()),
            LvalueRef::bind(n3.as_pointer()),
        )
    });
    ({
        Append_2(
            LvalueRef::bind((head).clone()),
            LvalueRef::bind(n4.as_pointer()),
        )
    });
    ({
        Append_2(
            LvalueRef::bind((head).clone()),
            LvalueRef::bind(n5.as_pointer()),
        )
    });
    ({
        Append_2(
            LvalueRef::bind((head).clone()),
            LvalueRef::bind(n6.as_pointer()),
        )
    });
    ({
        Append_2(
            LvalueRef::bind((head).clone()),
            LvalueRef::bind(n7.as_pointer()),
        )
    });
    head = ({ Delete_3((head).clone(), 5) });
    head = ({ Delete_3((head).clone(), 0) });
    head = ({ Delete_3((head).clone(), -2_i32) });
    let mut tail: Ptr<Node> = ({ Tail_4((head).clone()) });
    assert!((field!(({ Find_0((head).clone(), 0,) }), val).read() == 4));
    assert!((field!(({ Find_0((head).clone(), 1,) }), val).read() == 3));
    assert!((field!(({ Find_0((head).clone(), 2,) }), val).read() == 2));
    assert!((field!(({ Find_0((head).clone(), 3,) }), val).read() == 1));
    assert!((field!(({ Find_0((head).clone(), 4,) }), val).read() == -1_i32));
    assert!((({ Find_0((head).clone(), 5,) }).is_null()));
    assert!((field!(({ FindBack_1((tail).clone(), 0,) }), val).read() == -1_i32));
    assert!((field!(({ FindBack_1((tail).clone(), 1,) }), val).read() == 1));
    assert!((field!(({ FindBack_1((tail).clone(), 2,) }), val).read() == 2));
    assert!((field!(({ FindBack_1((tail).clone(), 3,) }), val).read() == 3));
    assert!((field!(({ FindBack_1((tail).clone(), 4,) }), val).read() == 4));
    assert!(((field!(({ FindBack_1((tail).clone(), 4,) }), prev).cloned()).is_null()));
    assert!((field!(field!(({ Find_0((head).clone(), 0,) }), next).cloned(), val).read() == 3));
    assert!(
        (field!(
            field!(
                field!(({ Find_0((head).clone(), 1,) }), next).cloned(),
                next
            )
            .cloned(),
            val
        )
        .read()
            == 1)
    );
    assert!((field!(field!(({ Find_0((head).clone(), 2,) }), prev).cloned(), val).read() == 3));
    assert!(((field!(({ Find_0((head).clone(), 4,) }), next).cloned()).is_null()));
    assert!(
        (field!(
            field!(
                field!(({ FindBack_1((tail).clone(), 1,) }), prev).cloned(),
                prev
            )
            .cloned(),
            val
        )
        .read()
            == 3)
    );
    field!(field!(({ Find_0((head).clone(), 0,) }), next).cloned(), val).write(30);
    assert!((field!(({ Find_0((head).clone(), 1,) }), val).read() == 30));
    let __rhs = (field!(({ Find_0((head).clone(), 0,) }), val).read()
        + field!(({ Find_0((head).clone(), 3,) }), val).read());
    field!(field!(({ Find_0((head).clone(), 1,) }), next).cloned(), val).write(__rhs);
    assert!((field!(({ Find_0((head).clone(), 2,) }), val).read() == (4 + 1)));
    let mut sum: i32 = ((((field!(({ Find_0((head).clone(), 0,) }), val).read()
        + field!(({ Find_0((head).clone(), 1,) }), val).read())
        + field!(({ Find_0((head).clone(), 2,) }), val).read())
        + field!(({ Find_0((head).clone(), 3,) }), val).read())
        + field!(({ Find_0((head).clone(), 4,) }), val).read());
    assert!((sum == ((((4 + 30) + 5) + 1) + -1_i32)));
    assert!(
        (({ field!(({ Find_0((head).clone(), 0,) }), val).read() } + {
            field!(({ FindBack_1((tail).clone(), 0,) }), val).read()
        }) == (4 + -1_i32))
    );
    assert!(
        ({ field!(field!(({ Find_0((head).clone(), 2,) }), next).cloned(), val).read() } == {
            field!(({ FindBack_1((tail).clone(), 1,) }), val).read()
        })
    );
    assert!(
        ({ field!(({ Find_0((head).clone(), 0,) }), prev).cloned() } == {
            field!(({ FindBack_1((tail).clone(), 4,) }), prev).cloned()
        })
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
