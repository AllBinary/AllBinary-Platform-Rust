// 
// AllBinary Open License Version 1 
// Copyright (c) 2022 AllBinary 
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
// package org.allbinary.logic.communication.log.config.type
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use super::LogConfigType::LogConfigType;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct LogConfigTypeFactory {
    pub NO_DESCRIPTION: String,
    pub OS: Option<Rc<RefCell<LogConfigType>>>,
    pub FACTORYERROR: Option<Rc<RefCell<LogConfigType>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of LogConfigTypeFactory
impl crate::java::lang::JavaCycles::JavaTrace for LogConfigTypeFactory {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.OS, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.FACTORYERROR, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.OS);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.FACTORYERROR);
    }
}

pub static LogConfigTypeFactory_instance: crate::JavaStatic<Option<Rc<RefCell<LogConfigTypeFactory>>>> = crate::JavaStatic::new(|| LogConfigTypeFactory::new());

impl LogConfigTypeFactory {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<LogConfigTypeFactory>>> {
        return LogConfigTypeFactory_instance.with(Clone::clone).clone();
    }
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            NO_DESCRIPTION: String::new(),
            OS: None,
            FACTORYERROR: None,
        };
        this.NO_DESCRIPTION = String::from("No Description");
        this.OS = LogConfigType::new(String::from("Operating System"), this.NO_DESCRIPTION.clone());
        this.FACTORYERROR = LogConfigType::new(String::from("Factory Error"), this.NO_DESCRIPTION.clone());
        jcall!(unsafe { crate::org::allbinary::logic::communication::log::config::r#type::LogConfigTypes::LogConfigTypes_LOGGING.clone() }).add(crate::java_into_object(this.OS.clone()));
        jcall!(unsafe { crate::org::allbinary::logic::communication::log::config::r#type::LogConfigTypes::LogConfigTypes_LOGGING.clone() }).add(crate::java_into_object(this.FACTORYERROR.clone()));
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
}

