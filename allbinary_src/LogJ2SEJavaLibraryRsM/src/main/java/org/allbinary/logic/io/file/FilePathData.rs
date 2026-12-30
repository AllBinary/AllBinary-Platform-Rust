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
// package org.allbinary.logic.io.file
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::java::io::File::File;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct FilePathData {
    pub SEPARATORCHAR: char,
    pub PATH_START: String,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of FilePathData
impl crate::java::lang::JavaCycles::JavaTrace for FilePathData {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
    }
    fn java_clear(&mut self) {
    }
}

pub static FilePathData_instance: crate::JavaStatic<Option<Rc<RefCell<FilePathData>>>> = crate::JavaStatic::new(|| FilePathData::new());

impl FilePathData {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<FilePathData>>> {
        return FilePathData_instance.with(Clone::clone).clone();
    }
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            SEPARATORCHAR: '\0',
            PATH_START: String::new(),
        };
        this.SEPARATORCHAR = std::path::MAIN_SEPARATOR.clone();
        this.PATH_START = std::path::MAIN_SEPARATOR.to_string().clone();
        if std::path::MAIN_SEPARATOR == '\\' {
            this.PATH_START = { let java_value = (format!("{}{}", std::path::MAIN_SEPARATOR.to_string(), std::path::MAIN_SEPARATOR.to_string())).clone(); java_value };
        }
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct())))
    }
}

