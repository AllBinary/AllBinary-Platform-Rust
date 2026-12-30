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
use crate::java::io::BufferedReader::BufferedReader;
use crate::java::io::FileReader::FileReader;
use crate::org::allbinary::logic::io::file::AbFile::AbFile;
use crate::org::allbinary::logic::io::file::AbFileNativeUtil::AbFileNativeUtil;
use crate::java::lang::Exception::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct BufferedLineReader {
    pub tmpIn: Option<Rc<RefCell<BufferedReader>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of BufferedLineReader
impl crate::java::lang::JavaCycles::JavaTrace for BufferedLineReader {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.tmpIn, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.tmpIn);
    }
}


impl BufferedLineReader {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn new_struct(mut file: Option<Rc<RefCell<AbFile>>>) -> Self {
        let mut this = Self {
            tmpIn: None,
        };
        this.tmpIn = { let java_value = (BufferedReader::new(FileReader::new(AbFileNativeUtil::get(file.clone())))).clone(); java_value };
        this
    }

    pub fn new(mut file: Option<Rc<RefCell<AbFile>>>) -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(file))))
    }
    

    pub fn readUpToLines(&mut self, mut readAheadIndex: i64) {
    }
    

    // throws Exception
    pub fn readLine(&mut self) -> String {
        return jcall!(self.tmpIn).readLine();
    }
    

    // throws Exception
    pub fn ready(&mut self) -> bool {
        return jcall!(self.tmpIn).ready();
    }
    

    pub fn getSize(&mut self) -> i64 {
        return 0_i64;
    }
    

    pub fn getCurrent(&mut self) -> i32 {
        return 0;
    }
}

