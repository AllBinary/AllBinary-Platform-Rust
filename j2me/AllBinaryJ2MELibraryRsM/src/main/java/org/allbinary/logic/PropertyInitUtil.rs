// 
// AllBinary Open License Version 1 
// Copyright (c) 2026 AllBinary 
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
// package org.allbinary.logic
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::string::CommonStrings::CommonStrings;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct PropertyInitUtil {
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of PropertyInitUtil
impl crate::java::lang::JavaCycles::JavaTrace for PropertyInitUtil {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
    }
    fn java_clear(&mut self) {
    }
}

pub static PropertyInitUtil_instance: crate::JavaStatic<Option<Rc<RefCell<PropertyInitUtil>>>> = crate::JavaStatic::new(|| PropertyInitUtil::new());

impl PropertyInitUtil {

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
    

    pub fn getInstance(mut value: i32) -> Option<Rc<RefCell<PropertyInitUtil>>> {
        let mut commonStrings: Option<Rc<RefCell<CommonStrings>>> = CommonStrings::getInstance();
        let mut logUtil: Option<Rc<RefCell<LogUtil>>> = LogUtil::getInstance();
        jcall!(logUtil).putF(jcall!(StringMaker::new()).append(String::from("PropertyInitUtil: ")).appendint(value.clone()).toString(), crate::java_into_object(logUtil.clone()), ({ let java_field = jcall!(commonStrings).CONSTRUCTOR.clone(); java_field }).clone());
        return PropertyInitUtil_instance.with(Clone::clone).clone();
    }
}

