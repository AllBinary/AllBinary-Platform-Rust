// 
// AllBinary Open License Version 1 
// Copyright (c) 2025 AllBinary 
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
use crate::org::allbinary::string::CommonSeps::CommonSeps;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct FileUnamedUtil {
    pub commonSeps: Option<Rc<RefCell<CommonSeps>>>,
}

pub static FileUnamedUtil_instance: crate::JavaStatic<Option<Rc<RefCell<FileUnamedUtil>>>> = crate::JavaStatic::new(|| FileUnamedUtil::new());

impl FileUnamedUtil {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
            commonSeps: None,
        };
        this.commonSeps = CommonSeps::getInstance();
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct())))
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<FileUnamedUtil>>> {
        return FileUnamedUtil_instance.with(Clone::clone).clone();
    }
    

    pub fn process(&mut self, mut string: String) -> String {
        let mut simplifiedString: String = string.to_lowercase();
        simplifiedString = { let java_value = (simplifiedString.replace(&(({ let java_field = jcall!(self.commonSeps).SPACE.clone(); java_field })).to_string(), &(({ let java_field = jcall!(self.commonSeps).UNDERSCORE.clone(); java_field })).to_string())).clone(); java_value };
        simplifiedString = { let java_value = (simplifiedString.replace(&(({ let java_field = jcall!(self.commonSeps).DASH.clone(); java_field })).to_string(), &(({ let java_field = jcall!(self.commonSeps).UNDERSCORE.clone(); java_field })).to_string())).clone(); java_value };
        return simplifiedString.clone();
    }
}

