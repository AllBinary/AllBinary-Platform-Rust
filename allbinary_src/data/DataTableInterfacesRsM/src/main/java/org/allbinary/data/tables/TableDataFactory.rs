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
// package org.allbinary.data.tables
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::string::CommonPhoneStrings::CommonPhoneStrings;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct TableDataFactory {
    pub INTEGER_MAX_VALUE_STRING: String,
    pub ZERO_STRING: String,
}

pub static TableDataFactory_instance: crate::JavaStatic<Option<Rc<RefCell<TableDataFactory>>>> = crate::JavaStatic::new(|| TableDataFactory::new());

impl TableDataFactory {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
            INTEGER_MAX_VALUE_STRING: String::new(),
            ZERO_STRING: String::new(),
        };
        this.INTEGER_MAX_VALUE_STRING = (i32::MAX.clone()).to_string();
        this.ZERO_STRING = ({ let java_field = jcall!(CommonPhoneStrings::getInstance()).ZERO.clone(); java_field }).clone();
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct())))
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<TableDataFactory>>> {
        return TableDataFactory_instance.with(Clone::clone).clone();
    }
}

