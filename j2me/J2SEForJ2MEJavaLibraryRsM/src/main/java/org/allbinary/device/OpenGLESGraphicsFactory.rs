// Generated Code Do Not Modify
// package org.allbinary.device
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use super::OpenGLESGraphics::OpenGLESGraphics;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct OpenGLESGraphicsFactory {
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of OpenGLESGraphicsFactory
impl crate::java::lang::JavaCycles::JavaTrace for OpenGLESGraphicsFactory {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
    }
    fn java_clear(&mut self) {
    }
}


impl OpenGLESGraphicsFactory {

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
    

    pub fn getOpenGLESGraphicsInstance(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::device::OpenGLESGraphics::OpenGLESGraphicsDyn>>> {
        return OpenGLESNullGraphicsFactory::OpenGLESNullGraphicsFactory::getInstance();
    }
}
pub trait OpenGLESGraphicsFactoryDyn: std::any::Any {
    fn as_OpenGLESGraphicsFactory(&self) -> &OpenGLESGraphicsFactory;
    fn as_OpenGLESGraphicsFactory_mut(&mut self) -> &mut OpenGLESGraphicsFactory;
    fn getOpenGLESGraphicsInstance(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::device::OpenGLESGraphics::OpenGLESGraphicsDyn>>> { OpenGLESGraphicsFactory::getOpenGLESGraphicsInstance(self.as_OpenGLESGraphicsFactory_mut()) }
}
impl OpenGLESGraphicsFactoryDyn for OpenGLESGraphicsFactory {
    fn as_OpenGLESGraphicsFactory(&self) -> &OpenGLESGraphicsFactory { self }
    fn as_OpenGLESGraphicsFactory_mut(&mut self) -> &mut OpenGLESGraphicsFactory { self }
}


