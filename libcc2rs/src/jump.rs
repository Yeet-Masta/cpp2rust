// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// setjmp and longjmp. A jump is a panic, whose payload names the call of the
// function to return to, and the call to setjmp in it.

use std::cell::{Cell, RefCell};
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};

use crate::{Flow, Ptr};

struct LongJump {
    frame: u64,
    label: u64,
    value: i32,
}

thread_local! {
    static NEXT_FRAME: Cell<u64> = const { Cell::new(1) };
    // The calls that haven't returned.
    static FRAMES: RefCell<Vec<u64>> = const { RefCell::new(Vec::new()) };
}

// A call of a function that calls setjmp.
pub struct JumpFrame {
    id: u64,
    // The call to setjmp that returns again, and the value that it returns.
    target: Cell<Option<(u64, i32)>>,
}

impl JumpFrame {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        let id = NEXT_FRAME.replace(NEXT_FRAME.get() + 1);
        FRAMES.with_borrow_mut(|frames| frames.push(id));
        JumpFrame {
            id,
            target: Cell::new(None),
        }
    }

    // Executes the body, which starts at the target. Returns None if it has to
    // be executed again, after a jump.
    pub fn run<R>(&self, body: impl FnOnce() -> Flow<R>) -> Option<Flow<R>> {
        let payload = match catch_unwind(AssertUnwindSafe(body)) {
            Ok(flow) => return Some(flow),
            Err(payload) => payload,
        };
        match payload.downcast::<LongJump>() {
            Ok(jump) if jump.frame == self.id => {
                self.target.set(Some((jump.label, jump.value)));
                None
            }
            Ok(jump) => resume_unwind(jump),
            Err(payload) => resume_unwind(payload),
        }
    }

    pub fn enters(&self, label: u64) -> bool {
        self.target.get().is_some_and(|(target, _)| target == label)
    }

    fn enter(&self, label: u64) -> Option<i32> {
        let (_, value) = self.target.get().filter(|(target, _)| *target == label)?;
        self.target.set(None);
        Some(value)
    }

    pub fn set(&self, label: u64, env: Ptr<u64>) -> i32 {
        self.enter(label).unwrap_or_else(|| {
            env.write(self.id);
            env.offset(1).write(label);
            0
        })
    }

    /// # Safety
    /// The pointer is to the frame and the label of a jmp_buf.
    pub unsafe fn set_unsafe(&self, label: u64, env: *mut u64) -> i32 {
        self.enter(label).unwrap_or_else(|| {
            unsafe {
                env.write(self.id);
                env.add(1).write(label);
            }
            0
        })
    }
}

impl Drop for JumpFrame {
    fn drop(&mut self) {
        FRAMES.with_borrow_mut(|frames| frames.retain(|frame| *frame != self.id));
    }
}

pub fn long_jump(frame: u64, label: u64, value: i32) -> ! {
    if !FRAMES.with_borrow(|frames| frames.contains(&frame)) {
        panic!("ub: longjmp to a function that has returned");
    }
    let value = if value == 0 { 1 } else { value };
    resume_unwind(Box::new(LongJump {
        frame,
        label,
        value,
    }))
}
