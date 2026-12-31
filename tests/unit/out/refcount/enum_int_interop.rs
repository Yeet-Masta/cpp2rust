extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub type Color = u32;
pub const Color_RED: Color = 0;
pub const Color_GREEN: Color = 1;
pub const Color_BLUE: Color = 2;
pub type Option_ = u32;
pub const Option__OPT_NONE: Option_ = 0;
pub const Option__OPT_A: Option_ = 10;
pub const Option__OPT_B: Option_ = 20;
pub const Option__OPT_C: Option_ = 30;
pub type Tag_ = u32;
pub const Tag__TAG_ZERO: Tag_ = 0;
pub const Tag__TAG_ONE: Tag_ = 1;
pub const Tag__TAG_TWO: Tag_ = 2;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct Entry_ {
    #[offset(0)]
    #[byte_size(8)]
    pub name: Ptr<i8>,
    #[offset(8)]
    pub color: Color,
    #[offset(12)]
    pub opt: Option_,
}
thread_local!(
    pub static global_color_0: Value<Color> = Rc::new(RefCell::new(Color_GREEN));
);
thread_local!(
    pub static global_opt_1: Value<Option_> = Rc::new(RefCell::new(Option__OPT_B));
);
thread_local!(
    pub static global_tag_2: Value<Tag_> = Rc::new(RefCell::new(Tag__TAG_TWO));
);
thread_local!(
    pub static entries_3: Value<Box<[Entry_]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Entry_ {
            name: Ptr::<i8>::from_string_literal(b"first"),
            color: Color_RED,
            opt: Option__OPT_NONE,
        },
        Entry_ {
            name: Ptr::<i8>::from_string_literal(b"second"),
            color: Color_GREEN,
            opt: Option__OPT_A,
        },
        Entry_ {
            name: Ptr::<i8>::from_string_literal(b"third"),
            color: Color_BLUE,
            opt: Option__OPT_C,
        },
    ])));
);
pub fn as_int_4(mut c: Color) -> i32 {
    return (c as i32);
}
pub fn classify_option_5(mut option: i32) -> i32 {
    'switch: {
        match { option } {
            __v if __v == (Option__OPT_NONE as i32) => {
                return -1_i32;
            }
            __v if __v == (Option__OPT_A as i32) => {
                return 1;
            }
            __v if __v == (Option__OPT_B as i32) => {
                return 2;
            }
            __v if __v == (Option__OPT_C as i32) => {
                return 3;
            }
            _ => {
                return 0;
            }
        }
    };
    panic!("ub: non-void function does not return a value")
}
pub fn make_color_6(mut n: i32) -> Color {
    return ((n) as Color);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut c: Color = Color_RED;
    assert!(((c as i32) == (Color_RED as i32)));
    assert!(((c as i32) == 0));
    assert!(((c as i32) != 1));
    if ((c as i32) == (Color_GREEN as i32)) {
        return 1;
    }
    'switch: {
        match { (c as i32) } {
            __v if __v == 0 => {
                break 'switch;
            }
            __v if __v == 1 => {
                return 1;
            }
            __v if __v == 2 => {
                return 2;
            }
            _ => {
                return 99;
            }
        }
    };
    let mut x: i32 = (c as i32);
    assert!((x == 0));
    let mut y: i32 = ((c as i32) + 1);
    assert!((y == 1));
    c = ((2) as Color);
    assert!(((c as i32) == (Color_BLUE as i32)));
    assert!(((c as i32) == 2));
    c = ({ make_color_6(1) });
    assert!(((c as i32) == (Color_GREEN as i32)));
    let mut cmp: Color = (((c as i32) + 1) as Color);
    assert!(((cmp as i32) == (Color_BLUE as i32)));
    let mut o: Option_ = Option__OPT_A;
    assert!(((o as i32) == (Option__OPT_A as i32)));
    assert!(((o as i32) == 10));
    let mut oi: i32 = (o as i32);
    assert!((oi == 10));
    o = ((20) as Option_);
    assert!(((o as i32) == (Option__OPT_B as i32)));
    let mut rc: i32 = ({ classify_option_5((o as i32)) });
    assert!((rc == 2));
    rc = ({ classify_option_5(20) });
    assert!((rc == 2));
    rc = ({ classify_option_5((Option__OPT_C as i32)) });
    assert!((rc == 3));
    let mut t: Tag_ = Tag__TAG_ONE;
    assert!(((t as i32) == 1));
    assert!(((t as i32) == (Tag__TAG_ONE as i32)));
    let mut ti: i32 = (t as i32);
    assert!((ti == 1));
    t = ((2) as Tag_);
    assert!(((t as i32) == (Tag__TAG_TWO as i32)));
    'switch: {
        match { (t as i32) } {
            __v if __v == (Tag__TAG_ZERO as i32) => {
                return 90;
            }
            __v if __v == 1 => {
                return 91;
            }
            __v if __v == 2 => {
                break 'switch;
            }
            _ => {}
        }
    };
    let mut extra: i32 = (((Color_RED as i32) + (Color_GREEN as i32)) + (Color_BLUE as i32));
    assert!((extra == ((0 + 1) + 2)));
    assert!(((global_color_0.with(|rc| *rc.borrow()) as i32) == (Color_GREEN as i32)));
    assert!(((global_opt_1.with(|rc| *rc.borrow()) as i32) == (Option__OPT_B as i32)));
    assert!(((global_tag_2.with(|rc| *rc.borrow()) as i32) == (Tag__TAG_TWO as i32)));
    assert!(
        (({ (*entries_3.with(Value::clone).borrow())[(0) as usize].color } as i32)
            == (Color_RED as i32))
    );
    assert!(
        (({ (*entries_3.with(Value::clone).borrow())[(0) as usize].opt } as i32)
            == (Option__OPT_NONE as i32))
    );
    assert!(
        (({ (*entries_3.with(Value::clone).borrow())[(1) as usize].color } as i32)
            == (Color_GREEN as i32))
    );
    assert!(
        (({ (*entries_3.with(Value::clone).borrow())[(1) as usize].opt } as i32)
            == (Option__OPT_A as i32))
    );
    assert!(
        (({ (*entries_3.with(Value::clone).borrow())[(2) as usize].color } as i32)
            == (Color_BLUE as i32))
    );
    assert!(
        (({ (*entries_3.with(Value::clone).borrow())[(2) as usize].opt } as i32)
            == (Option__OPT_C as i32))
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = global_color_0.with(|_| ());
    let _ = global_opt_1.with(|_| ());
    let _ = global_tag_2.with(|_| ());
    let _ = entries_3.with(|_| ());
}
