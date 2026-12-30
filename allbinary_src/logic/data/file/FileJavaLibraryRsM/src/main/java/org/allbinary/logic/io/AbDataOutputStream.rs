//
// AllBinary Open License Version 1
// Copyright (c) 2011 AllBinary
// 
// By agreeing to this license you and any business entity you represent are
// legally bound to the AllBinary Open License Version 1 legal agreement.
// 
// You may obtain the AllBinary Open License Version 1 legal agreement from
// AllBinary or the root directory of AllBinary's AllBinary Platform repository.
// 
// Created By: Travis Berthelot
//  
// Generated Code Do Not Modify
// package org.allbinary.logic.io
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::java::io::DataOutputStream::DataOutputStream;
use crate::java::io::OutputStream::OutputStream;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct AbDataOutputStream {
    pub base: DataOutputStream,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of AbDataOutputStream
impl crate::java::lang::JavaCycles::JavaTrace for AbDataOutputStream {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
    }
}

impl crate::java::io::Closeable::Closeable for AbDataOutputStream {
    fn close(&mut self) { self.base.close() }
}

impl AbDataOutputStream {
    

    pub fn new_struct(mut out: Option<Rc<RefCell<dyn crate::java::io::OutputStream::OutputStreamDyn>>>) -> Self {
        let mut this = Self {
            base: DataOutputStream::new_struct(out.clone()),
        };
        // super(...) is in the struct literal above
        this
    }

    pub fn new(mut out: Option<Rc<RefCell<dyn crate::java::io::OutputStream::OutputStreamDyn>>>) -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(out))))
    }
}
impl std::ops::Deref for AbDataOutputStream {
    type Target = DataOutputStream;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for AbDataOutputStream {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::java::io::OutputStream::OutputStreamDyn for AbDataOutputStream {
    fn as_OutputStream(&self) -> &crate::java::io::OutputStream::OutputStream { &self.base.base }
    fn as_OutputStream_mut(&mut self) -> &mut crate::java::io::OutputStream::OutputStream { &mut self.base.base }
}


