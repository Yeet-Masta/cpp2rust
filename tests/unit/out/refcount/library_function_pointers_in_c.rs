extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static t_0: Value<Box<[FnPtr<fn(Ptr<i8>, Ptr<i8>) -> i32>]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([FnPtr::<
            fn(Ptr<i8>, Ptr<i8>) -> i32,
        >::new(
            strcmp_pointer_1
        )])));
);
thread_local!(
    pub static u_2: Value<Box<[FnPtr<fn(i32) -> i32>]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([
            FnPtr::<fn(i32) -> i32>::new(toupper_pointer_3),
            FnPtr::<fn(i32) -> i32>::new(tolower_pointer_4),
        ])));
);
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct ops {
    #[offset(0)]
    #[byte_size(8)]
    pub al: FnPtr<fn(usize) -> AnyPtr>,
    #[offset(8)]
    #[byte_size(8)]
    pub fr: FnPtr<fn(AnyPtr)>,
    #[offset(16)]
    #[byte_size(8)]
    pub m: FnPtr<fn(f64) -> f64>,
    #[offset(24)]
    #[byte_size(8)]
    pub len: FnPtr<fn(Ptr<i8>) -> usize>,
}
thread_local!(
    pub static o_5: Value<ops> = Rc::new(RefCell::new(ops {
        al: FnPtr::<fn(usize) -> AnyPtr>::new(c_malloc),
        fr: FnPtr::<fn(AnyPtr)>::new(c_free),
        m: FnPtr::<fn(f64) -> f64>::new(sqrt_pointer_8),
        len: FnPtr::<fn(Ptr<i8>) -> usize>::new(strlen_pointer_9),
    }));
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut p: Ptr<i8> = ({ { (*o_5.with(Value::clone).borrow()).al.clone() }.call(4_usize) })
        .reinterpret_cast::<i8>();
    {
        let mut __s = (Ptr::<i8>::from_string_literal(b"abc")).to_c_u8_bytes();
        __s.push(0);
        (p).write_c_bytes(&__s);
        ((p).clone())
    };
    printf!(
        b"%d %c%c %g %zu\n",
        ({
            ({
                let __idx0 = (0) as usize;
                t_0.with(|rc| rc.borrow()[__idx0].clone())
            })
            .call(
                Ptr::<i8>::from_string_literal(b"a"),
                Ptr::<i8>::from_string_literal(b"a"),
            )
        }),
        ({
            ({
                let __idx0 = (0) as usize;
                u_2.with(|rc| rc.borrow()[__idx0].clone())
            })
            .call(('x' as i32))
        }),
        ({
            ({
                let __idx0 = (1) as usize;
                u_2.with(|rc| rc.borrow()[__idx0].clone())
            })
            .call(('Y' as i32))
        }),
        ({ { (*o_5.with(Value::clone).borrow()).m.clone() }.call(9_f64,) }),
        ({ { (*o_5.with(Value::clone).borrow()).len.clone() }.call((p).clone(),) })
    );
    ({ { (*o_5.with(Value::clone).borrow()).fr.clone() }.call((p).to_any()) });
    let mut c: FnPtr<fn(Ptr<i8>, Ptr<i8>) -> i32> =
        FnPtr::<fn(Ptr<i8>, Ptr<i8>) -> i32>::new(strcmp_pointer_1);
    printf!(
        b"%d\n",
        ((({
            c.call(
                Ptr::<i8>::from_string_literal(b"b"),
                Ptr::<i8>::from_string_literal(b"a"),
            )
        }) > 0) as i32)
    );
    return 0;
}
pub fn strcmp_pointer_1(mut arg0: Ptr<i8>, mut arg1: Ptr<i8>) -> i32 {
    return {
        let mut __it1 = (arg0).to_c_string_iterator();
        let mut __it2 = (arg1).to_c_string_iterator();
        loop {
            let __c1 = __it1.next();
            let __c2 = __it2.next();
            if __c1 != __c2 {
                break (__c1.unwrap_or(0) as u8 as i32) - (__c2.unwrap_or(0) as u8 as i32);
            }
            if __c1.is_none() {
                break 0;
            }
        }
    };
}
pub fn toupper_pointer_3(mut arg0: i32) -> i32 {
    return if (0..=255).contains(&(arg0)) {
        ((arg0) as u8).to_ascii_uppercase() as i32
    } else {
        (arg0)
    };
}
pub fn tolower_pointer_4(mut arg0: i32) -> i32 {
    return libcc2rs::ctype::tolower((arg0));
}
pub fn sqrt_pointer_8(mut arg0: f64) -> f64 {
    return (arg0).sqrt();
}
pub fn strlen_pointer_9(mut arg0: Ptr<i8>) -> usize {
    return (arg0).to_c_string_iterator().count();
}
pub fn __cpp2rust_init_globals() {
    let _ = t_0.with(|_| ());
    let _ = u_2.with(|_| ());
    let _ = o_5.with(|_| ());
}
