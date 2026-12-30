// Generated Code Do Not Modify
// package org.apache.xmlrpc
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::java::lang::Exception::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct XmlRpcException {
    pub base: Exception,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of XmlRpcException
impl crate::java::lang::JavaCycles::JavaTrace for XmlRpcException {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
    }
}


impl XmlRpcException {
    

    pub fn new_struct(mut code: i32, mut message: String) -> Self {
        let mut this = Self {
            base: Exception::new_struct1(message.clone()),
        };
        // super(...) is in the struct literal above
        this
    }

    pub fn new(mut code: i32, mut message: String) -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(code, message))))
    }
}
impl std::ops::Deref for XmlRpcException {
    type Target = Exception;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for XmlRpcException {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



