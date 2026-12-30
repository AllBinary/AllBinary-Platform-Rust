// Generated Code Do Not Modify
// package org.allbinary.graphics.opengles
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::khronos::opengles::GL10::GL10;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::string::CommonStrings::CommonStrings;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct OpenGLProcessor {
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub commonStrings: Option<Rc<RefCell<CommonStrings>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of OpenGLProcessor
impl crate::java::lang::JavaCycles::JavaTrace for OpenGLProcessor {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.logUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.commonStrings, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.logUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.commonStrings);
    }
}


impl OpenGLProcessor {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
            logUtil: None,
            commonStrings: None,
        };
        this.logUtil = LogUtil::getInstance();
        this.commonStrings = CommonStrings::getInstance();
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
    

    pub fn process(&mut self, mut gl: Option<Rc<RefCell<dyn GL10>>>) {
    }
}
pub trait OpenGLProcessorDyn: std::any::Any {
    fn as_OpenGLProcessor(&self) -> &OpenGLProcessor;
    fn as_OpenGLProcessor_mut(&mut self) -> &mut OpenGLProcessor;
    fn process(&mut self, mut gl: Option<Rc<RefCell<dyn GL10>>>) { OpenGLProcessor::process(self.as_OpenGLProcessor_mut(), gl) }
}
impl OpenGLProcessorDyn for OpenGLProcessor {
    fn as_OpenGLProcessor(&self) -> &OpenGLProcessor { self }
    fn as_OpenGLProcessor_mut(&mut self) -> &mut OpenGLProcessor { self }
}


