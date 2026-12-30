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
// package org.allbinary.logic.communication.log
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::org::allbinary::logic::communication::log::LogFormatUtil::LogFormatUtil;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct Log {
    pub logFormatUtil: Option<Rc<RefCell<LogFormatUtil>>>,
    pub specialMessage: String,
    pub anyType: Option<Rc<RefCell<Box<dyn std::any::Any>>>>,
    pub functionName: String,
    pub exception: Option<Rc<RefCell<Box<dyn std::any::Any>>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of Log
impl crate::java::lang::JavaCycles::JavaTrace for Log {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.logFormatUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.anyType, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.exception, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.logFormatUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.anyType);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.exception);
    }
}


impl Log {
    

    pub fn new_struct(mut specialMessage: String, mut anyType: Option<Rc<RefCell<Box<dyn std::any::Any>>>>, mut functionName: String, mut exception: Option<Rc<RefCell<Box<dyn std::any::Any>>>>) -> Self {
        let mut this = Self {
            logFormatUtil: None,
            specialMessage: String::new(),
            anyType: None,
            functionName: String::new(),
            exception: None,
        };
        this.logFormatUtil = LogFormatUtil::getInstance();
        this.specialMessage = specialMessage.clone();
        this.anyType = anyType.clone();
        this.functionName = functionName.clone();
        this.exception = exception.clone();
        this
    }

    pub fn new(mut specialMessage: String, mut anyType: Option<Rc<RefCell<Box<dyn std::any::Any>>>>, mut functionName: String, mut exception: Option<Rc<RefCell<Box<dyn std::any::Any>>>>) -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(specialMessage, anyType, functionName, exception))))
    }
    

    pub fn getSpecialMessage(&mut self) -> String {
        return self.specialMessage.clone();
    }
    

    pub fn getObject(&mut self) -> Option<Rc<RefCell<Box<dyn std::any::Any>>>> {
        return self.anyType.clone();
    }
    

    pub fn getFunctionName(&mut self) -> String {
        return self.functionName.clone();
    }
    

    pub fn getThrowable(&mut self) -> Option<Rc<RefCell<Box<dyn std::any::Any>>>> {
        return self.exception.clone();
    }
    

    pub fn toString(&mut self) -> String {
        let mut className: String = ({ let java_field = jcall!(CommonStrings::getInstance()).EMPTY.clone(); java_field }).clone();
        let mut clazz: &'static str = std::any::type_name_of_val(&self.anyType);
        if true {
            className = { let java_value = ({ let java_type: &str = &clazz; let java_parts: Vec<&str> = java_type.split("::").collect(); if java_parts.len() >= 3 && java_parts[java_parts.len() - 1] == java_parts[java_parts.len() - 2] { java_parts[1..java_parts.len() - 1].join(".") } else { java_type.to_string() } }).clone(); java_value };
        }
        return jcall!(self.logFormatUtil).get(className.clone(), self.functionName.clone(), self.specialMessage.clone(), crate::java_into_object(self.exception.clone()));
    }
}

