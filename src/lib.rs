mod clock;
mod settings;

use settings::Settings;
use std::cell::RefCell;

const BUFFER_SIZE: usize = 256 * 1024;

thread_local! {
    static SETTINGS: RefCell<Settings> = RefCell::new(Settings::new(0));
    static BUFFER: RefCell<Vec<u8>> = RefCell::new(vec![0; BUFFER_SIZE]);
}

fn read(len: usize) -> String {
    BUFFER.with_borrow(|buffer| String::from_utf8_lossy(&buffer[..len.min(BUFFER_SIZE)]).into_owned())
}

fn write(text: &str) -> usize {
    let len = text.len().min(BUFFER_SIZE);
    BUFFER.with_borrow_mut(|buffer| buffer[..len].copy_from_slice(&text.as_bytes()[..len]));
    len
}

#[no_mangle]
pub extern "C" fn buffer() -> *mut u8 {
    BUFFER.with_borrow_mut(|buffer| buffer.as_mut_ptr())
}

#[no_mangle]
pub extern "C" fn load(len: usize, now: f64) {
    SETTINGS.set(Settings::parse(&read(len), now as u64));
}

#[no_mangle]
pub extern "C" fn serialize() -> usize {
    write(&SETTINGS.with_borrow(Settings::serialize))
}

#[no_mangle]
pub extern "C" fn enabled() -> bool {
    SETTINGS.with_borrow(Settings::enabled)
}

#[no_mangle]
pub extern "C" fn hides_list() -> bool {
    SETTINGS.with_borrow(Settings::hides_list)
}

#[no_mangle]
pub extern "C" fn hides_chat(len: usize) -> bool {
    let name = read(len);
    SETTINGS.with_borrow(|settings| settings.hides_chat(&name))
}

#[no_mangle]
pub extern "C" fn toggle_enabled(now: f64) -> bool {
    SETTINGS.with_borrow_mut(|settings| settings.toggle_enabled(now as u64))
}

#[no_mangle]
pub extern "C" fn toggle_list() -> bool {
    SETTINGS.with_borrow_mut(Settings::toggle_list)
}

#[no_mangle]
pub extern "C" fn toggle_chat(len: usize) -> bool {
    let name = read(len);
    SETTINGS.with_borrow_mut(|settings| settings.toggle_chat(&name))
}

#[no_mangle]
pub extern "C" fn first_new(len: usize, month_first: bool) -> i32 {
    let prefixes = read(len);
    SETTINGS
        .with_borrow(|settings| settings.first_new(&prefixes, month_first))
        .map_or(-1, |index| index as i32)
}

#[no_mangle]
pub extern "C" fn stylesheet(len: usize) -> usize {
    let open_chat = read(len);
    write(&SETTINGS.with_borrow(|settings| settings.stylesheet(&open_chat)))
}
