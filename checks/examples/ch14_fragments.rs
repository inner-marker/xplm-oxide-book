// Chapter 14, Datarefs Backed by Closures: the fragments, checked here. Not a whole program in
// the book.
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use xplm_oxide::prelude::*;

#[xplm_plugin(
    name = "Chapter 14 fragments",
    signature = "com.example.ch14-fragments",
    description = "The chapter's fragments, compiled."
)]
#[derive(Default)]
pub struct MyPlugin {
    published: Vec<PublishedDataRef>,
}

fn read_only() -> Result<PublishedDataRef, PublishError> {
    // How many times it has been read: a read closure can keep state of its own.
    let reads = Cell::new(0);
    PublishedDataRef::builder("example/ch14/read_count")
        .read_int(move || {
            reads.set(reads.get() + 1);
            reads.get()
        })
        .register()
}

fn captured_setting() -> Result<PublishedDataRef, PublishError> {
    // A setting kept in an `Rc<Cell<_>>` instead of the plugin struct.
    let volume = Rc::new(Cell::new(1.0_f32));
    let (read, write) = (Rc::clone(&volume), Rc::clone(&volume));
    PublishedDataRef::builder("example/ch14/volume")
        .read_float(move || read.get())
        .write_float(move |value| {
            if !value.is_nan() {
                write.set(value.clamp(0.0, 1.0));
            }
        })
        .register()
}

fn writable_array() -> Result<PublishedDataRef, PublishError> {
    // Four switch positions, which other plugins can read and set.
    let switches = Rc::new(RefCell::new(vec![0.0_f32; 4]));
    let (read, write) = (Rc::clone(&switches), Rc::clone(&switches));
    PublishedDataRef::builder("example/ch14/switches")
        .read_float_array(move |out| {
            if let Ok(switches) = read.try_borrow() {
                out.extend_from_slice(&switches);
            }
        })
        .write_float_array(move |offset, values| {
            let Ok(mut switches) = write.try_borrow_mut() else {
                return;
            };
            // Only the values that fall inside the array; a write past its end is cut short.
            let slots = switches.iter_mut().skip(offset);
            for (slot, value) in slots.zip(values) {
                *slot = *value;
            }
        })
        .register()
}

impl Plugin for MyPlugin {
    fn plugin_start(&mut self) {
        for result in [read_only(), captured_setting(), writable_array()] {
            match result {
                Ok(dataref) => self.published.push(dataref),
                Err(err) => log!("published: {err}\n"),
            }
        }
    }

    fn plugin_stop(&mut self) {
        self.published.clear();
    }

    fn plugin_enable(&mut self) {}
    fn plugin_disable(&mut self) {}
    fn plugin_receive_message(&mut self, _msg: PluginMessage) {}
}
