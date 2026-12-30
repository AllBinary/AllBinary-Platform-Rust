// Generated Code Do Not Modify
// package org.allbinary.graphics.opengles.shader
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::khronos::opengles::GL10::GL10;
use crate::org::allbinary::string::CommonStrings::CommonStrings;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct OpenGLObject3dProcessor {
    pub commonStrings: Option<Rc<RefCell<CommonStrings>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of OpenGLObject3dProcessor
impl crate::java::lang::JavaCycles::JavaTrace for OpenGLObject3dProcessor {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.commonStrings, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.commonStrings);
    }
}


impl OpenGLObject3dProcessor {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
            commonStrings: None,
        };
        this.commonStrings = CommonStrings::getInstance();
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
    

    pub fn process(&mut self, mut gl: Option<Rc<RefCell<dyn GL10>>>, mut object3d: Option<Rc<RefCell<Box<dyn std::any::Any>>>>) {
    }
    

    // Java overloaded method: Rust needs a different name
    pub fn process3(&mut self, mut gl: Option<Rc<RefCell<dyn GL10>>>, mut object3d: Option<Rc<RefCell<Box<dyn std::any::Any>>>>, mut index: i32) {
    }
}
pub trait OpenGLObject3dProcessorDyn: std::any::Any {
    fn as_OpenGLObject3dProcessor(&self) -> &OpenGLObject3dProcessor;
    fn as_OpenGLObject3dProcessor_mut(&mut self) -> &mut OpenGLObject3dProcessor;
    fn process(&mut self, mut gl: Option<Rc<RefCell<dyn GL10>>>, mut object3d: Option<Rc<RefCell<Box<dyn std::any::Any>>>>) { OpenGLObject3dProcessor::process(self.as_OpenGLObject3dProcessor_mut(), gl, object3d) }
    fn process3(&mut self, mut gl: Option<Rc<RefCell<dyn GL10>>>, mut object3d: Option<Rc<RefCell<Box<dyn std::any::Any>>>>, mut index: i32) { OpenGLObject3dProcessor::process3(self.as_OpenGLObject3dProcessor_mut(), gl, object3d, index) }
}
impl OpenGLObject3dProcessorDyn for OpenGLObject3dProcessor {
    fn as_OpenGLObject3dProcessor(&self) -> &OpenGLObject3dProcessor { self }
    fn as_OpenGLObject3dProcessor_mut(&mut self) -> &mut OpenGLObject3dProcessor { self }
}


