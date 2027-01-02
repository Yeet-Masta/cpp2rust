extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static in_place_index_0: Value<std_in_place_index_t_0_> =
        Rc::new(RefCell::new(<std_in_place_index_t_0_>::default()));
);
pub type O = i32;
pub const O_A: O = 0;
pub const O_B: O = 1;
pub fn operator_shl_1(os: LvalueRef<Stream>, mut o: O) -> LvalueRef<Stream> {
    let os = os.as_pointer();
    return LvalueRef::bind({
        let mut __tmp_0 = {
            {
                let __idx0 = (o as i32) as usize;
                n_2.with(|rc| rc.borrow()[__idx0].clone())
            }
        };
        os.with_mut(|__v: &mut Stream| __v.put_c_string(&(__tmp_0)));
        (os).clone()
    });
}
thread_local!(
    static n_2: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Ptr::<i8>::from_string_literal(b"a"),
        Ptr::<i8>::from_string_literal(b"b"),
    ])));
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let line: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"x;y")).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_line = DestroyGuard::new(&line);
    {
        let mut c: usize = (*line.borrow()).find_chars(&[';' as i8], 0_usize);
        if c != usize::MAX {
            {
                (*line.borrow_mut()).replace_chars(c, usize::MAX, &[]);
            };
        }
    }
    let used: Value<usize> = Rc::new(RefCell::new(0_usize));
    {
        temporary!(__tmp_3: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (({
            operator_shl_1(
                LvalueRef::bind({
                    {
                        {
                            {
                                let mut __tmp_2 = {
                                    {
                                        temporary!(
                                            __tmp_3 = Rc::new(RefCell::new({
                                                let mut __bytes =
                                                    (Ptr::<i8>::from_string_literal(b"0x1f"))
                                                        .to_c_bytes();
                                                __bytes.push(0);
                                                __bytes
                                            }))
                                        );
                                        stoi_3(
                                            LvalueRef::bind(__tmp_3.as_pointer()),
                                            used.as_pointer(),
                                            0,
                                        )
                                    }
                                };
                                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_2));
                            };
                            {
                                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                    __v.put({ (*used.borrow()) as u64 })
                                });
                            }
                        };
                        {
                            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                __v.put_str(&string_bytes(&(*line.borrow())))
                            });
                            libcc2rs::cout()
                        }
                    }
                }),
                O_B,
            )
        })
        .as_pointer(),)
        {
            (__tmp_1,) => {
                __tmp_1.with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
    let in_: Value<Stream> = Rc::new(RefCell::new({
        temporary!(__tmp_4: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Stream::from_bytes(
            string_bytes(
                &(*temporary!(
                    __tmp_4 = Rc::new(RefCell::new({
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"q 1")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                )
                .upgrade()
                .deref()),
            ),
            (Stream::IN) | Stream::IN,
        )
    }));
    let _dtor_in_ = DestroyGuard::new(&in_);
    let w: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_w = DestroyGuard::new(&w);
    if (*{
        (*in_.borrow_mut()).extract_string(&mut (*w.borrow_mut()));
        in_.as_pointer()
    }
    .upgrade()
    .deref())
    .is_failed()
    {
        return 1;
    }
    {
        let a: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_a = DestroyGuard::new(&a);
        if !(*{
            (*in_.borrow_mut()).extract_string(&mut (*a.borrow_mut()));
            in_.as_pointer()
        }
        .upgrade()
        .deref())
        .is_failed()
        {
            {
                {
                    libcc2rs::cout()
                        .with_mut(|__v: &mut Stream| __v.put_str(&string_bytes(&(*a.borrow()))));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
                }
            };
        }
    }
    let z: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __s = {
            let mut __s = vec!['\"' as i8];
            __s.extend_from_slice(&(*w.borrow()));
            __s
        };
        __s.append_chars(&['\"' as i8]);
        __s
    }));
    let _dtor_z = DestroyGuard::new(&z);
    {
        {
            libcc2rs::cout()
                .with_mut(|__v: &mut Stream| __v.put_str(&string_bytes(&(*z.borrow()))));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    0
}
pub fn stoi_3(string: LvalueRef<Const<Vec<i8>>>, mut end: Ptr<usize>, mut base: i32) -> i32 {
    let string = string.const_cast();
    let mut begin: Ptr<i8> = string.decay();
    let after: Value<Ptr<i8>> = Rc::new(RefCell::new(Ptr::<i8>::null()));
    let mut saved: i32 = libcc2rs::cpp2rust_errno().read();
    libcc2rs::cpp2rust_errno().write(0);
    let mut value: i64 = libcc2rs::c_strtol((begin).clone(), after.as_pointer(), base);
    if { (*after.borrow()).clone() } == { (begin).clone() } {
        std::process::abort();
    }
    if ((libcc2rs::cpp2rust_errno().read()) == libc::ERANGE) || (value != ((value as i32) as i64)) {
        std::process::abort();
    }
    libcc2rs::cpp2rust_errno().write(saved);
    if !((end).is_null()) {
        end.write({ (((*after.borrow()).clone() - (begin).clone()) as i64) as usize });
    }
    return value as i32;
}
#[derive(
    Clone,
    Copy,
    Default,
    ByteRepr,
    VaArg,
    FnPtrArg,
    ZeroInitialization,
    Destructible,
    TriviallyDestructible,
)]
#[byte_size(1)]
pub struct std_in_place_index_t_0_;
pub fn __cpp2rust_init_globals() {
    let _ = in_place_index_0.with(|_| ());
}
