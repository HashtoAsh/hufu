//! 线程本地错误缓冲。

use std::cell::RefCell;

thread_local! {
    static LAST_ERROR: RefCell<String> = const { RefCell::new(String::new()) };
}

pub fn set(msg: &str) {
    LAST_ERROR.with(|cell| {
        *cell.borrow_mut() = msg.to_string();
    });
}

pub fn last_error() -> String {
    LAST_ERROR.with(|cell| cell.borrow().clone())
}
