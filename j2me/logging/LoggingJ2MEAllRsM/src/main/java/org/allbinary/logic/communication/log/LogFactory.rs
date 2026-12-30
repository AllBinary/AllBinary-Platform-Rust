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
use crate::org::allbinary::logic::NullUtil::NullUtil;
use crate::org::allbinary::logic::string::StringUtil::StringUtil;
use super::Log::Log;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

//ActualPlatform
pub struct LogFactory {
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of LogFactory
impl crate::java::lang::JavaCycles::JavaTrace for LogFactory {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
    }
    fn java_clear(&mut self) {
    }
}


impl LogFactory {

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
    

    pub fn getInstanceD() -> Option<Rc<RefCell<Log>>> {
        let mut stringUtil: Option<Rc<RefCell<StringUtil>>> = StringUtil::getInstance();
        let mut nullUtil: Option<Rc<RefCell<NullUtil>>> = NullUtil::getInstance();
        return Log::new(({ let java_field = jcall!(stringUtil).EMPTY_STRING.clone(); java_field }).clone(), crate::java_into_object(({ let java_field = jcall!(nullUtil).NULL_OBJECT.clone(); java_field }).clone()), ({ let java_field = jcall!(stringUtil).EMPTY_STRING.clone(); java_field }).clone(), crate::java_into_object(({ let java_field = jcall!(nullUtil).NULL_OBJECT.clone(); java_field }).clone()));
    }
    

    pub fn getInstanceNoF(mut specialMessage: String, mut anyType: Option<Rc<RefCell<Box<dyn std::any::Any>>>>, mut exception: Option<Rc<RefCell<Box<dyn std::any::Any>>>>) -> Option<Rc<RefCell<Log>>> {
        return Log::new(specialMessage.clone(), crate::java_into_object(anyType.clone()), ({ let java_field = jcall!(StringUtil::getInstance()).EMPTY_STRING.clone(); java_field }).clone(), crate::java_into_object(exception.clone()));
    }
    

    pub fn getInstance(mut specialMessage: String, mut anyType: Option<Rc<RefCell<Box<dyn std::any::Any>>>>, mut functionName: String, mut exception: Option<Rc<RefCell<Box<dyn std::any::Any>>>>) -> Option<Rc<RefCell<Log>>> {
        return Log::new(specialMessage.clone(), crate::java_into_object(anyType.clone()), functionName.clone(), crate::java_into_object(exception.clone()));
    }
    

    pub fn getInstanceF(mut specialMessage: String, mut anyType: Option<Rc<RefCell<Box<dyn std::any::Any>>>>, mut functionName: String) -> Option<Rc<RefCell<Log>>> {
        let mut nullUtil: Option<Rc<RefCell<NullUtil>>> = NullUtil::getInstance();
        return Log::new(specialMessage.clone(), crate::java_into_object(anyType.clone()), functionName.clone(), crate::java_into_object(({ let java_field = jcall!(nullUtil).NULL_OBJECT.clone(); java_field }).clone()));
    }
}

