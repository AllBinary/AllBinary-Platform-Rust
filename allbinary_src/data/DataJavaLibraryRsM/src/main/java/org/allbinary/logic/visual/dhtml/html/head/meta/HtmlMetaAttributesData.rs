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
// package org.allbinary.logic.visual.dhtml.html.head.meta
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct HtmlMetaAttributesData {
    pub NAME_VALUE: String,
    pub HTTP_EQUIV_VALUE: String,
}

pub static HtmlMetaAttributesData_instance: crate::JavaStatic<Option<Rc<RefCell<HtmlMetaAttributesData>>>> = crate::JavaStatic::new(|| HtmlMetaAttributesData::new());

impl HtmlMetaAttributesData {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<HtmlMetaAttributesData>>> {
        return HtmlMetaAttributesData_instance.with(Clone::clone).clone();
    }
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            NAME_VALUE: String::new(),
            HTTP_EQUIV_VALUE: String::new(),
        };
        this.NAME_VALUE = String::from("name");
        this.HTTP_EQUIV_VALUE = String::from("http-equiv");
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct())))
    }
}

