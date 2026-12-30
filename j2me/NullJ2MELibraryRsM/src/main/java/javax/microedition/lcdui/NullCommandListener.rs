// Generated Code Do Not Modify
// package javax.microedition.lcdui
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use super::CommandListener::CommandListener;
use super::Command::Command;
use super::Displayable::Displayable;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct NullCommandListener {
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of NullCommandListener
impl crate::java::lang::JavaCycles::JavaTrace for NullCommandListener {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
    }
    fn java_clear(&mut self) {
    }
}

pub static NullCommandListener_NULL_COMMAND_LISTENER: crate::JavaStatic<Option<Rc<RefCell<dyn NullCommandListenerDyn>>>> = crate::JavaStatic::new(|| NullCommandListener::new().map(|reference| reference as Rc<RefCell<dyn NullCommandListenerDyn>>));
impl CommandListener for NullCommandListener {
    fn commandAction(&mut self, mut c: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Command::CommandDyn>>>, mut d: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>>) { Self::commandAction(self, c, d) }
}

impl NullCommandListener {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
        };
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct())))
    }
    

    pub fn commandAction(&mut self, mut c: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Command::CommandDyn>>>, mut d: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>>) {
    }
}
pub trait NullCommandListenerDyn: std::any::Any + crate::javax::microedition::lcdui::CommandListener::CommandListener {
    fn as_NullCommandListener(&self) -> &NullCommandListener;
    fn as_NullCommandListener_mut(&mut self) -> &mut NullCommandListener;
}
impl NullCommandListenerDyn for NullCommandListener {
    fn as_NullCommandListener(&self) -> &NullCommandListener { self }
    fn as_NullCommandListener_mut(&mut self) -> &mut NullCommandListener { self }
}


