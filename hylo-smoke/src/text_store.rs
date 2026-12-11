use std::{
    collections::HashMap,
    io::{self, Write},
    mem::MaybeUninit,
    sync::{LazyLock, Mutex},
};

struct TextStore {
    next_id: isize,
    values: HashMap<isize, String>,
}

static TEXTS: LazyLock<Mutex<TextStore>> = LazyLock::new(|| {
    Mutex::new(TextStore {
        next_id: 1,
        values: HashMap::new(),
    })
});

fn insert(text: String) -> Option<isize> {
    let mut store = TEXTS.lock().ok()?;
    let id = store.next_id;
    store.next_id = id.checked_add(1)?;
    store.values.insert(id, text);
    Some(id)
}

fn with_text(id: isize, operation: impl FnOnce(&str) -> isize) -> isize {
    let Ok(store) = TEXTS.lock() else {
        return -1;
    };
    store.values.get(&id).map_or(-1, |text| operation(text))
}

#[unsafe(no_mangle)]
pub extern "C" fn rust_text_sample(sample: &isize, out: &mut MaybeUninit<isize>) {
    let text = if *sample == 0 {
        "Hello, Hylo!"
    } else {
        "café"
    };
    out.write(insert(text.to_owned()).unwrap_or(0));
}

#[unsafe(no_mangle)]
pub extern "C" fn rust_text_byte_count(id: &isize, out: &mut MaybeUninit<isize>) {
    out.write(with_text(*id, |text| text.len() as isize));
}

#[unsafe(no_mangle)]
pub extern "C" fn rust_text_read_line(out: &mut MaybeUninit<isize>) {
    let mut text = String::new();
    // Keep EOF distinct from an empty line, which still gets an owned handle.
    let result = match io::stdin().read_line(&mut text) {
        Ok(0) => 0,
        Ok(_) => {
            if let Some(line) = text.strip_suffix('\n') {
                text.truncate(line.strip_suffix('\r').unwrap_or(line).len());
            }
            insert(text).unwrap_or(-1)
        }
        Err(_) => -1,
    };
    out.write(result);
}

#[unsafe(no_mangle)]
pub extern "C" fn rust_text_write_line(id: &isize, out: &mut MaybeUninit<isize>) {
    out.write(with_text(*id, |text| {
        let mut stdout = io::stdout().lock();
        let result = stdout
            .write_all(text.as_bytes())
            .and_then(|()| stdout.write_all(b"\n"))
            .and_then(|()| stdout.flush());
        if result.is_ok() { 0 } else { -1 }
    }));
}

#[unsafe(no_mangle)]
pub extern "C" fn rust_text_release(id: &isize) {
    if let Ok(mut store) = TEXTS.lock() {
        store.values.remove(id);
    }
}
