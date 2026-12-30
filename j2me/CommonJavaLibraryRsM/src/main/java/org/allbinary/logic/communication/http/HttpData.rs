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
// package org.allbinary.logic.communication.http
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

pub struct HttpData {
    pub EQUALS: String,
    pub PARAM_SEP: String,
    pub URL_PARAM_SEP: String,
    pub URL_LABEL: String,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of HttpData
impl crate::java::lang::JavaCycles::JavaTrace for HttpData {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
    }
    fn java_clear(&mut self) {
    }
}

pub static HttpData_instance: crate::JavaStatic<Option<Rc<RefCell<HttpData>>>> = crate::JavaStatic::new(|| HttpData::new());

impl HttpData {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<HttpData>>> {
        return HttpData_instance.with(Clone::clone).clone();
    }
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            EQUALS: String::new(),
            PARAM_SEP: String::new(),
            URL_PARAM_SEP: String::new(),
            URL_LABEL: String::new(),
        };
        this.URL_LABEL = String::from("Url: ");
        let mut commonSeps: Option<Rc<RefCell<CommonSeps>>> = CommonSeps::getInstance();
        this.EQUALS = { let java_value = (({ let java_field = jcall!(commonSeps).EQUALS.clone(); java_field })).clone(); java_value }.clone();
        this.PARAM_SEP = { let java_value = (({ let java_field = jcall!(commonSeps).AMPERSAND.clone(); java_field })).clone(); java_value }.clone();
        this.URL_PARAM_SEP = { let java_value = (({ let java_field = jcall!(commonSeps).QUESTION.clone(); java_field })).clone(); java_value }.clone();
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct())))
    }
}

