extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static s_0: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([0, 1, 2, 3])));
);
thread_local!(
    pub static hash_1: Value<Box<[i32]>> =
        Rc::new(RefCell::new((0..8).map(|_| 0_i32).collect::<Box<[i32]>>()));
);
thread_local!(
    pub static count_2: Value<i32> = Rc::new(RefCell::new(0_i32));
);
pub fn get_3(mut i: i32) -> i32 {
    return {
        let __idx0 = (i) as usize;
        s_0.with(|rc| rc.borrow()[__idx0])
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut l: [i32; 4] = [0, 1, 2, 3];
    index_first!(
        *s_0.with(Value::clone).borrow_mut(),
        1 + ({
            let __idx0 = (1) as usize;
            s_0.with(|rc| rc.borrow()[__idx0])
        })
    ) = {
        let __idx0 = (1) as usize;
        s_0.with(|rc| rc.borrow()[__idx0])
    };
    index_first!(*s_0.with(Value::clone).borrow_mut(), {
        let __idx0 = (0) as usize;
        s_0.with(|rc| rc.borrow()[__idx0])
    }) = 7;
    l[(1 + l[(1) as usize]) as usize] = l[(1) as usize];
    l[(l[(0) as usize]) as usize] = 7;
    index_first!(*s_0.with(Value::clone).borrow_mut(), { get_3(1,) }) = 9;
    let __rhs = { get_3(2) };
    index_first!(*s_0.with(Value::clone).borrow_mut(), ({ get_3(1,) }) & 3) += __rhs;
    let __rhs = count_2.with(|rc| *rc.borrow());
    (*hash_1.with(Value::clone).borrow_mut())
        [((*count_2.with(Value::clone).borrow_mut()).postfix_inc()) as usize] = __rhs;
    index_first!(
        *hash_1.with(Value::clone).borrow_mut(),
        ({
            let __idx0 = (0) as usize;
            hash_1.with(|rc| rc.borrow()[__idx0])
        }) + 1
    ) += 5;
    l[(l[(1) as usize]) as usize].postfix_inc();
    {
        let mut i: i32 = 0;
        'loop_: while i < 4 {
            'for_body: {
                printf!(
                    b"%d %d %d\n",
                    {
                        let __idx0 = (i) as usize;
                        s_0.with(|rc| rc.borrow()[__idx0])
                    },
                    l[(i) as usize],
                    {
                        let __idx0 = (i) as usize;
                        hash_1.with(|rc| rc.borrow()[__idx0])
                    }
                );
            }
            i.postfix_inc();
        }
    }
    return 0;
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(56)]
pub struct T {
    #[offset(0)]
    pub k: i32,
    #[offset(4)]
    #[byte_size(16)]
    #[array_len(4)]
    pub tab: Box<[i32]>,
    #[offset(20)]
    #[byte_size(36)]
    #[array_len(3, 3)]
    pub m: Box<[Box<[i32]>]>,
}
thread_local!(
    pub static t_4: Value<T> = <Value<T>>::default();
);
thread_local!(
    pub static tp_5: Value<Ptr<T>> = Rc::new(RefCell::new(t_4.with(|v| v.as_pointer())));
);
pub fn more_6(mut q: Ptr<T>) {
    let boxed: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([3, 2, 1, 0])));
    let mut bp: Ptr<i32> = boxed.decay();
    index_first!(
        *grid_7.with(Value::clone).borrow_mut(),
        {
            let __idx0 = (0) as usize;
            let __idx1 = (0) as usize;
            grid_7.with(|rc| rc.borrow()[__idx0][__idx1])
        },
        {
            let __idx0 = (1) as usize;
            let __idx1 = (2) as usize;
            grid_7.with(|rc| rc.borrow()[__idx0][__idx1])
        }
    ) += {
        let __idx0 = (0) as usize;
        let __idx1 = (1) as usize;
        grid_7.with(|rc| rc.borrow()[__idx0][__idx1])
    };
    index_first!(
        *grid_7.with(Value::clone).borrow_mut(),
        { get_3(1,) },
        ({
            let __idx0 = (1) as usize;
            let __idx1 = (2) as usize;
            grid_7.with(|rc| rc.borrow()[__idx0][__idx1])
        }) - 2
    )
    .postfix_inc();
    array_elem!(q, tab, field!(q, k).read() + 1).write(5);
    array_elem!(
        t_4.with(|v| v.as_pointer()),
        tab,
        (array_elem!(t_4.with(|v| v.as_pointer()), tab, 1).read()) - 3
    )
    .write(array_elem!(t_4.with(|v| v.as_pointer()), tab, 1).read());
    index_first!(
        (*t_4.with(Value::clone).borrow_mut()).m,
        { (*t_4.with(Value::clone).borrow()).k },
        (array_elem!(t_4.with(|v| v.as_pointer()), tab, 2).read()) - 4
    )
    .postfix_dec();
    index_first!(*boxed.borrow_mut(), elem!(bp, 3).read()) = 8;
    index_first!(*boxed.borrow_mut(), (bp.read()) - 7) |= 16;
    index_first!(*boxed.borrow_mut(), (*boxed.borrow())[(3) as usize] + 2).prefix_dec();
    printf!(
        b"%d %d %d %d %d\n",
        {
            let __idx0 = (1) as usize;
            let __idx1 = (2) as usize;
            grid_7.with(|rc| rc.borrow()[__idx0][__idx1])
        },
        array_elem!(t_4.with(|v| v.as_pointer()), tab, 1).read(),
        array_elem!(t_4.with(|v| v.as_pointer()), tab, 2).read(),
        (*t_4.with(Value::clone).borrow()).m[(0) as usize][(1) as usize],
        ((*boxed.borrow())[(0) as usize] + ((*boxed.borrow())[(1) as usize] * 100))
            + ((*boxed.borrow())[(2) as usize] * 10000)
    );
}
thread_local!(
    static grid_7: Value<Box<[Box<[i32]>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Box::<[_]>::from([1, 2, 0]),
        Box::<[_]>::from([0, 1, 2]),
        Box::<[_]>::from([0; 3]),
    ])));
);
pub fn run_8() {
    {
        more_6(t_4.with(|v| v.as_pointer()))
    };
}
pub fn __cpp2rust_init_globals() {
    run_8();
    let _ = s_0.with(|_| ());
    let _ = hash_1.with(|_| ());
    let _ = count_2.with(|_| ());
    let _ = t_4.with(|_| ());
    let _ = tp_5.with(|_| ());
}
