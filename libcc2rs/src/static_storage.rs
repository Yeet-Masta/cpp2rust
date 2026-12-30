// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use std::sync::Mutex;

use crate::run_thread_destructors;

struct ExitHandler(Box<dyn FnOnce()>);

// The handlers run in the thread that ends the program.
unsafe impl Send for ExitHandler {}

static EXIT_HANDLERS: Mutex<Vec<ExitHandler>> = Mutex::new(Vec::new());

pub fn register_static_destructor(destructor: fn()) {
    register_exit_handler(Box::new(destructor));
}

// Like atexit. The handlers are called in reverse order, together with the
// destructors of the static objects.
pub fn register_exit_handler(handler: Box<dyn FnOnce()>) {
    EXIT_HANDLERS.lock().unwrap().push(ExitHandler(handler));
}

pub fn run_static_destructors() {
    loop {
        let handler = EXIT_HANDLERS.lock().unwrap().pop();
        match handler {
            Some(ExitHandler(handler)) => handler(),
            None => return,
        }
    }
}

// Ends the program without destroying the static objects.
pub fn cpp2rust_quick_exit(code: i32) -> ! {
    unsafe { libc::_exit(code) }
}

pub fn cpp2rust_exit(code: i32) -> ! {
    run_thread_destructors();
    run_static_destructors();
    std::process::exit(code)
}
