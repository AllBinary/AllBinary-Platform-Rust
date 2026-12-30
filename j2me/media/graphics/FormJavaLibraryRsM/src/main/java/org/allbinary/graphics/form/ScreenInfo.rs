// Generated Code Do Not Modify
// package org.allbinary.graphics.form
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct ScreenInfo {
    pub SMALL_WIDTH: i32,
    pub SMALL_HEIGHT: i32,
    pub MEDIUM_WIDTH: i32,
    pub MEDIUM_HEIGHT: i32,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of ScreenInfo
impl crate::java::lang::JavaCycles::JavaTrace for ScreenInfo {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
    }
    fn java_clear(&mut self) {
    }
}

pub static ScreenInfo_instance: crate::JavaStatic<Option<Rc<RefCell<ScreenInfo>>>> = crate::JavaStatic::new(|| ScreenInfo::new());

impl ScreenInfo {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
            SMALL_WIDTH: 0,
            SMALL_HEIGHT: 0,
            MEDIUM_WIDTH: 0,
            MEDIUM_HEIGHT: 0,
        };
        this.SMALL_WIDTH = 320;
        this.SMALL_HEIGHT = 240;
        this.MEDIUM_WIDTH = 800;
        this.MEDIUM_HEIGHT = 600;
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct())))
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<ScreenInfo>>> {
        return ScreenInfo_instance.with(Clone::clone).clone();
    }
}

