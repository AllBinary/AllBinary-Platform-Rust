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
// package org.allbinary.logic.java.exception
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
// use crate::java::io::ByteArrayOutputStream::ByteArrayOutputStream;
use crate::java::io::PrintStream::PrintStream;
use crate::java::lang::Exception::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

//ActualPlatform
pub struct ExceptionUtil {
    pub NONE: String,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of ExceptionUtil
impl crate::java::lang::JavaCycles::JavaTrace for ExceptionUtil {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
    }
    fn java_clear(&mut self) {
    }
}

pub static ExceptionUtil_instance: crate::JavaStatic<Option<Rc<RefCell<ExceptionUtil>>>> = crate::JavaStatic::new(|| ExceptionUtil::new());
pub static ExceptionUtil_PRETEND_EXCEPTION: crate::JavaStatic<String> = crate::JavaStatic::new(|| format!("{}: {:?}", "Exception", (String::from("Not Really An Exception"))));

impl ExceptionUtil {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<ExceptionUtil>>> {
        return ExceptionUtil_instance.with(Clone::clone).clone();
    }
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            NONE: String::new(),
        };
        this.NONE = String::from("No Stack Trace");
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct())))
    }
    

    pub fn getStackTrace(&mut self, mut e: String) -> String {
        if true {
            let mut byteArrayOutputStream: Option<Rc<RefCell<crate::java::io::OutputStream::OutputStream>>> = crate::java::io::OutputStream::OutputStream::new();
            let mut printStream: () = ();
            jcall!(byteArrayOutputStream).writeText(format!("{}\n", e));
            let mut output: String = jcall!(byteArrayOutputStream).toString();
            return output.clone().clone();
        }
        return self.NONE.clone();
    }
}

