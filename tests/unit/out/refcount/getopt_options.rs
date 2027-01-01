extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn run_0(mut argc: i32, mut argv: Ptr<Ptr<i8>>, mut shorts: Ptr<i8>) {
    let mut c: i32 = 0_i32;
    libcc2rs::c_optind().write(0);
    'loop_: while ({
        c = libcc2rs::c_getopt(
            argc,
            (argv).clone(),
            (shorts).clone(),
            Ptr::null(),
            Ptr::null(),
            false,
        );
        c
    }) != -1_i32
    {
        printf!(
            b"%d:%s:%d:%d ",
            c,
            if !(libcc2rs::c_optarg().read()).is_null() {
                libcc2rs::c_optarg().read()
            } else {
                Ptr::<i8>::from_string_literal(b"-")
            },
            libcc2rs::c_optind().read(),
            if (c == ('?' as i32)) || (c == (':' as i32)) {
                libcc2rs::c_optopt().read()
            } else {
                0
            }
        );
    }
    printf!(b"|");
    {
        let mut i: i32 = libcc2rs::c_optind().read();
        'loop_: while i < argc {
            'for_body: {
                printf!(b" %s", elem!(argv, i).read());
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn run_long_1(mut argc: i32, mut argv: Ptr<Ptr<i8>>, mut shorts: Ptr<i8>, mut only: i32) {
    let mut c: i32 = 0_i32;
    let index: Value<i32> = Rc::new(RefCell::new(-1_i32));
    verbose_2.with(|rc| *rc.borrow_mut() = 0);
    libcc2rs::c_optind().write(0);
    'loop_: while ({
        c = if only != 0 {
            libcc2rs::c_getopt(
                argc,
                (argv).clone(),
                (shorts).clone(),
                options_3.with(|v| v.decay()),
                index.as_pointer(),
                true,
            )
        } else {
            libcc2rs::c_getopt(
                argc,
                (argv).clone(),
                (shorts).clone(),
                options_3.with(|v| v.decay()),
                index.as_pointer(),
                false,
            )
        };
        c
    }) != -1_i32
    {
        printf!(
            b"%d:%s:%d:%d:%d ",
            c,
            if !(libcc2rs::c_optarg().read()).is_null() {
                libcc2rs::c_optarg().read()
            } else {
                Ptr::<i8>::from_string_literal(b"-")
            },
            libcc2rs::c_optind().read(),
            { *index.borrow() },
            if (c == ('?' as i32)) || (c == (':' as i32)) {
                libcc2rs::c_optopt().read()
            } else {
                0
            }
        );
    }
    printf!(b"| %d", verbose_2.with(|rc| *rc.borrow()));
    {
        let mut i: i32 = libcc2rs::c_optind().read();
        'loop_: while i < argc {
            'for_body: {
                printf!(b" %s", elem!(argv, i).read());
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
thread_local!(
    static verbose_2: Value<i32> = Rc::new(RefCell::new(0_i32));
);
thread_local!(
    static options_3: Value<Box<[libcc2rs::GetoptOption]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([
            {
                let mut __record: libcc2rs::GetoptOption = Default::default();
                __record.name = Ptr::<i8>::from_string_literal(b"verbose");
                __record.flag = verbose_2.with(|v| v.as_pointer());
                __record.val = 7;
                __record
            },
            {
                let mut __record: libcc2rs::GetoptOption = Default::default();
                __record.name = Ptr::<i8>::from_string_literal(b"output");
                __record.has_arg = 1;
                __record.flag = Ptr::<i32>::null();
                __record.val = 'o' as i32;
                __record
            },
            {
                let mut __record: libcc2rs::GetoptOption = Default::default();
                __record.name = Ptr::<i8>::from_string_literal(b"optional");
                __record.has_arg = 2;
                __record.flag = Ptr::<i32>::null();
                __record.val = 'p' as i32;
                __record
            },
            {
                let mut __record: libcc2rs::GetoptOption = Default::default();
                __record.name = Ptr::<i8>::from_string_literal(b"version");
                __record.flag = Ptr::<i32>::null();
                __record.val = 'V' as i32;
                __record
            },
            Default::default(),
        ])));
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        let argv: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
            Ptr::<i8>::from_string_literal(b"prog"),
            Ptr::<i8>::from_string_literal(b"-a"),
            Ptr::<i8>::from_string_literal(b"x"),
            Ptr::<i8>::from_string_literal(b"-bval"),
            Ptr::<i8>::from_string_literal(b"-c"),
            Ptr::<i8>::from_string_literal(b"arg"),
            Ptr::<i8>::from_string_literal(b"y"),
            Ptr::<i8>::from_string_literal(b"-abz"),
            Ptr::<i8>::from_string_literal(b"z"),
            Ptr::<i8>::null(),
        ])));
        let mut argc: i32 = (((80usize as usize).wrapping_div(8usize as usize) as usize)
            .wrapping_sub(1_usize)) as i32;
        {
            run_0(argc, argv.decay(), Ptr::<i8>::from_string_literal(b"ab:c:"))
        };
    }
    {
        let argv: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
            Ptr::<i8>::from_string_literal(b"prog"),
            Ptr::<i8>::from_string_literal(b"x"),
            Ptr::<i8>::from_string_literal(b"-a"),
            Ptr::<i8>::from_string_literal(b"--"),
            Ptr::<i8>::from_string_literal(b"-b"),
            Ptr::<i8>::from_string_literal(b"y"),
            Ptr::<i8>::null(),
        ])));
        let mut argc: i32 = (((56usize as usize).wrapping_div(8usize as usize) as usize)
            .wrapping_sub(1_usize)) as i32;
        {
            run_0(argc, argv.decay(), Ptr::<i8>::from_string_literal(b"ab:"))
        };
    }
    {
        let argv: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
            Ptr::<i8>::from_string_literal(b"prog"),
            Ptr::<i8>::from_string_literal(b"x"),
            Ptr::<i8>::from_string_literal(b"-a"),
            Ptr::<i8>::null(),
        ])));
        let mut argc: i32 = (((32usize as usize).wrapping_div(8usize as usize) as usize)
            .wrapping_sub(1_usize)) as i32;
        {
            run_0(argc, argv.decay(), Ptr::<i8>::from_string_literal(b"+ab:"))
        };
    }
    {
        let argv: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
            Ptr::<i8>::from_string_literal(b"prog"),
            Ptr::<i8>::from_string_literal(b"x"),
            Ptr::<i8>::from_string_literal(b"-a"),
            Ptr::<i8>::from_string_literal(b"y"),
            Ptr::<i8>::null(),
        ])));
        let mut argc: i32 = (((40usize as usize).wrapping_div(8usize as usize) as usize)
            .wrapping_sub(1_usize)) as i32;
        {
            run_0(argc, argv.decay(), Ptr::<i8>::from_string_literal(b"-ab:"))
        };
    }
    {
        let argv: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
            Ptr::<i8>::from_string_literal(b"prog"),
            Ptr::<i8>::from_string_literal(b"-z"),
            Ptr::<i8>::from_string_literal(b"-b"),
            Ptr::<i8>::null(),
        ])));
        let mut argc: i32 = (((32usize as usize).wrapping_div(8usize as usize) as usize)
            .wrapping_sub(1_usize)) as i32;
        {
            run_0(argc, argv.decay(), Ptr::<i8>::from_string_literal(b"ab:"))
        };
    }
    {
        let argv: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
            Ptr::<i8>::from_string_literal(b"prog"),
            Ptr::<i8>::from_string_literal(b"-z"),
            Ptr::<i8>::from_string_literal(b"-b"),
            Ptr::<i8>::null(),
        ])));
        let mut argc: i32 = (((32usize as usize).wrapping_div(8usize as usize) as usize)
            .wrapping_sub(1_usize)) as i32;
        {
            run_0(argc, argv.decay(), Ptr::<i8>::from_string_literal(b":ab:"))
        };
    }
    {
        let argv: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
            Ptr::<i8>::from_string_literal(b"prog"),
            Ptr::<i8>::from_string_literal(b"-dfoo"),
            Ptr::<i8>::from_string_literal(b"-d"),
            Ptr::<i8>::from_string_literal(b"foo"),
            Ptr::<i8>::from_string_literal(b"-"),
            Ptr::<i8>::null(),
        ])));
        let mut argc: i32 = (((48usize as usize).wrapping_div(8usize as usize) as usize)
            .wrapping_sub(1_usize)) as i32;
        {
            run_0(argc, argv.decay(), Ptr::<i8>::from_string_literal(b"d::"))
        };
    }
    {
        let argv: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
            Ptr::<i8>::from_string_literal(b"prog"),
            Ptr::<i8>::from_string_literal(b"--verbose"),
            Ptr::<i8>::from_string_literal(b"in"),
            Ptr::<i8>::from_string_literal(b"--output=f"),
            Ptr::<i8>::from_string_literal(b"--out"),
            Ptr::<i8>::from_string_literal(b"g"),
            Ptr::<i8>::from_string_literal(b"-ofile"),
            Ptr::<i8>::from_string_literal(b"--optional"),
            Ptr::<i8>::from_string_literal(b"h"),
            Ptr::<i8>::from_string_literal(b"--optional=i"),
            Ptr::<i8>::null(),
        ])));
        let mut argc: i32 = (((88usize as usize).wrapping_div(8usize as usize) as usize)
            .wrapping_sub(1_usize)) as i32;
        {
            run_long_1(
                argc,
                argv.decay(),
                Ptr::<i8>::from_string_literal(b"o:p::"),
                0,
            )
        };
    }
    {
        let argv: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
            Ptr::<i8>::from_string_literal(b"prog"),
            Ptr::<i8>::from_string_literal(b"--ver"),
            Ptr::<i8>::from_string_literal(b"--nope"),
            Ptr::<i8>::from_string_literal(b"--verbose=3"),
            Ptr::<i8>::from_string_literal(b"--output"),
            Ptr::<i8>::null(),
        ])));
        let mut argc: i32 = (((48usize as usize).wrapping_div(8usize as usize) as usize)
            .wrapping_sub(1_usize)) as i32;
        {
            run_long_1(argc, argv.decay(), Ptr::<i8>::from_string_literal(b"o:"), 0)
        };
    }
    {
        let argv: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
            Ptr::<i8>::from_string_literal(b"prog"),
            Ptr::<i8>::from_string_literal(b"--v"),
            Ptr::<i8>::from_string_literal(b"--version"),
            Ptr::<i8>::from_string_literal(b"--"),
            Ptr::<i8>::from_string_literal(b"-o"),
            Ptr::<i8>::from_string_literal(b"q"),
            Ptr::<i8>::null(),
        ])));
        let mut argc: i32 = (((56usize as usize).wrapping_div(8usize as usize) as usize)
            .wrapping_sub(1_usize)) as i32;
        {
            run_long_1(argc, argv.decay(), Ptr::<i8>::from_string_literal(b"o:"), 0)
        };
    }
    {
        let argv: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
            Ptr::<i8>::from_string_literal(b"prog"),
            Ptr::<i8>::from_string_literal(b"-verbose"),
            Ptr::<i8>::from_string_literal(b"-output"),
            Ptr::<i8>::from_string_literal(b"f"),
            Ptr::<i8>::from_string_literal(b"-o"),
            Ptr::<i8>::from_string_literal(b"g"),
            Ptr::<i8>::from_string_literal(b"-x"),
            Ptr::<i8>::null(),
        ])));
        let mut argc: i32 = (((64usize as usize).wrapping_div(8usize as usize) as usize)
            .wrapping_sub(1_usize)) as i32;
        {
            run_long_1(argc, argv.decay(), Ptr::<i8>::from_string_literal(b"o:"), 1)
        };
    }
    libcc2rs::c_opterr().write(0);
    {
        let argv: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
            Ptr::<i8>::from_string_literal(b"prog"),
            Ptr::<i8>::from_string_literal(b"--nope"),
            Ptr::<i8>::from_string_literal(b"-q"),
            Ptr::<i8>::null(),
        ])));
        let mut argc: i32 = (((32usize as usize).wrapping_div(8usize as usize) as usize)
            .wrapping_sub(1_usize)) as i32;
        {
            run_long_1(argc, argv.decay(), Ptr::<i8>::from_string_literal(b""), 0)
        };
    }
    let mut p: Ptr<i32> = libcc2rs::c_optind();
    p.write(5);
    printf!(b"%d\n", libcc2rs::c_optind().read());
    return 0;
}
pub fn __cpp2rust_init_globals() {}
