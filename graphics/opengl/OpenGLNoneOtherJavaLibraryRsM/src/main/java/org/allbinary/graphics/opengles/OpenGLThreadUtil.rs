// Generated Code Do Not Modify
// package org.allbinary.graphics.opengles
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

pub struct OpenGLThreadUtil {
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of OpenGLThreadUtil
impl crate::java::lang::JavaCycles::JavaTrace for OpenGLThreadUtil {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
    }
    fn java_clear(&mut self) {
    }
}

pub static OpenGLThreadUtil_instance: crate::JavaStatic<Option<Rc<RefCell<OpenGLThreadUtil>>>> = crate::JavaStatic::new(|| OpenGLThreadUtil::new());

impl OpenGLThreadUtil {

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
    

    pub fn getInstance() -> Option<Rc<RefCell<OpenGLThreadUtil>>> {
        return OpenGLThreadUtil_instance.with(Clone::clone).clone();
    }
    

    pub fn set(&mut self, mut glSurfaceView: Option<Rc<RefCell<Box<dyn std::any::Any>>>>) {
    }
    

    pub fn onPause(&mut self) {
    }
    

    pub fn onResume(&mut self) {
    }
}

