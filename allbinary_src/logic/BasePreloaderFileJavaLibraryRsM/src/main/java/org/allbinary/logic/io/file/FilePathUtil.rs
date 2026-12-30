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
use crate::org::allbinary::logic::io::path::AbPathData::AbPathData;
use crate::org::allbinary::logic::string::StringValidationUtil::StringValidationUtil;
use super::FilePathData::FilePathData;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

//Used to correct user input for paths
pub struct FilePathUtil {
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of FilePathUtil
impl crate::java::lang::JavaCycles::JavaTrace for FilePathUtil {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
    }
    fn java_clear(&mut self) {
    }
}


impl FilePathUtil {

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
    

    pub fn adjust(mut path: String) -> String {
        let mut abPathData: Option<Rc<RefCell<AbPathData>>> = AbPathData::getInstance();
        let mut stringValidationUtil: Option<Rc<RefCell<StringValidationUtil>>> = StringValidationUtil::getInstance();
        let mut filePathData: Option<Rc<RefCell<FilePathData>>> = FilePathData::getInstance();
        if jcall!(stringValidationUtil).isEmpty(path.clone()) {
            return ({ let java_field = jcall!(filePathData).PATH_START.clone(); java_field }).clone();
        }
        path = { let java_value = (path.replace(&(({ let java_field = jcall!(abPathData).SEPARATORCHAR.clone(); java_field })).to_string(), &(({ let java_field = jcall!(filePathData).SEPARATORCHAR.clone(); java_field })).to_string())).clone(); java_value };
        return path.clone();
    }
}

