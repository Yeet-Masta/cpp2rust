extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static arr_0: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3, 4])));
);
pub fn get_1() -> Ptr<i32> {
    return arr_0.with(|v| v.decay());
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(12)]
pub struct H {
    #[offset(0)]
    #[byte_size(12)]
    #[array_len(3)]
    pub v: Box<[i32]>,
}
impl H {
    pub fn ref_(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        return array_field_ptr!(this, v);
    }
    pub fn cref(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return array_field_ptr!(this, v);
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for H {
    fn default() -> Self {
        {
            H {
                v: Box::<[_]>::from([7, 8, 9]),
            }
        }
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let __decomp_2: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from({
        let __tmp_0 = { get_1() };
        std::array::from_fn::<_, 4, _>(|__i: usize| (elem!(__tmp_0, __i).read()))
    })));
    (*__decomp_2.borrow_mut())[(0) as usize] = 9;
    printf!(
        b"%d %d %d\n",
        (*__decomp_2.borrow())[(0) as usize],
        {
            let __idx0 = (0) as usize;
            arr_0.with(|rc| rc.borrow()[__idx0])
        },
        (*__decomp_2.borrow())[(3) as usize]
    );
    let h: Value<H> = Rc::new(RefCell::new(<H>::default()));
    let __decomp_3: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from({
        let __tmp_1 = { H::ref_(LvalueRef::bind(h.as_pointer())) };
        std::array::from_fn::<_, 3, _>(|__i: usize| (elem!(__tmp_1, __i).read()))
    })));
    (*__decomp_3.borrow_mut())[(0) as usize] = 1;
    let __decomp_4: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from({
        let __tmp_2 = { H::cref(LvalueRef::bind(h.as_pointer())) };
        std::array::from_fn::<_, 3, _>(|__i: usize| (elem!(__tmp_2, __i).read()))
    })));
    let __decomp_5: Ptr<i32> = { H::ref_(LvalueRef::bind(h.as_pointer())) };
    elem!(__decomp_5, 0).write(5);
    printf!(
        b"%d %d %d %d\n",
        array_elem!(h.as_pointer(), v, 0).read(),
        (*__decomp_4.borrow())[(0) as usize],
        (*__decomp_3.borrow())[(2) as usize],
        elem!(__decomp_5, 2).read()
    );
    let __decomp_6: Value<Box<[i32]>> = Rc::new(RefCell::new({
        temporary!(__tmp_4: Value<H > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Box::<[_]>::from({
            let __tmp_3 = {
                H::ref_(LvalueRef::bind(temporary!(
                    __tmp_4 = Rc::new(RefCell::new(<H>::default()))
                )))
            };
            std::array::from_fn::<_, 3, _>(|__i: usize| (elem!(__tmp_3, __i).read()))
        })
    }));
    printf!(
        b"%d\n",
        ((*__decomp_6.borrow())[(0) as usize] + (*__decomp_6.borrow())[(1) as usize])
            + (*__decomp_6.borrow())[(2) as usize]
    );
    let __decomp_7: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from({
        let __tmp_5 = {
            FnPtr::<fn() -> Ptr<i32>>::new(|| -> Ptr<i32> {
                {
                    return k_8.with(|v| v.decay());
                }
            })
            .call()
        };
        std::array::from_fn::<_, 2, _>(|__i: usize| (elem!(__tmp_5, __i).read()))
    })));
    printf!(
        b"%d %d\n",
        (*__decomp_7.borrow())[(0) as usize],
        (*__decomp_7.borrow())[(1) as usize]
    );
    let mut w: Ptr<Box<[i32]>> = ({ get_1() }).to_array(4);
    index!(w, 1).write(20);
    let mut e: i32 = ({ get_1() }).read();
    printf!(
        b"%d %d\n",
        {
            let __idx0 = (1) as usize;
            arr_0.with(|rc| rc.borrow()[__idx0])
        },
        e
    );
    0
}
thread_local!(
    static k_8: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([3, 4])));
);
pub fn __cpp2rust_init_globals() {
    let _ = arr_0.with(|_| ());
}
