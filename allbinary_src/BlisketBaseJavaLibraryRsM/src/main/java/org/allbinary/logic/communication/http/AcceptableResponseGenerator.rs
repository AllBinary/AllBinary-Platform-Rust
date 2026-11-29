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
// use crate::javax::servlet::http::HttpServletRequest::HttpServletRequest;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::org::allbinary::logic::communication::log::config::r#type::LogConfigTypeFactory::LogConfigTypeFactory;
use crate::org::allbinary::logic::communication::log::config::r#type::LogConfigTypes::LogConfigTypes;
use crate::java::lang::Exception::*;
use super::AcceptableResponseUtil::AcceptableResponseUtil;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct AcceptableResponseGenerator {
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
}

pub static AcceptableResponseGenerator_instance: crate::JavaStatic<Option<Rc<RefCell<AcceptableResponseGenerator>>>> = crate::JavaStatic::new(|| AcceptableResponseGenerator::new());

impl AcceptableResponseGenerator {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<AcceptableResponseGenerator>>> {
        return AcceptableResponseGenerator_instance.with(Clone::clone).clone();
    }
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            logUtil: None,
        };
        this.logUtil = LogUtil::getInstance();
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct())))
    }
    

    // throws Exception
    pub fn get(&mut self, mut httpServletRequest: Option<Rc<RefCell<HttpServletRequest>>>) -> String {
        let mut commonStrings: Option<Rc<RefCell<CommonStrings>>> = CommonStrings::getInstance();
        let java_try_result = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut acceptableResponseUtil: Option<Rc<RefCell<AcceptableResponseUtil>>> = AcceptableResponseUtil::getInstance();
            let mut acceptable: String = jcall!(httpServletRequest).getHeader(String::from("accept"));
            let mut result: String = jcall!(acceptableResponseUtil).getTagName(0);
            if jcall!(unsafe { crate::org::allbinary::logic::communication::log::config::r#type::LogConfigTypes::LogConfigTypes_LOGGING.clone() }).contains(crate::java_into_object(({ let java_field = jcall!(LogConfigTypeFactory::getInstance()).HTTP.clone(); java_field }).clone())) {
                jcall!(self.logUtil).putF(format!("{}{}", String::from("Request Type: "), acceptable), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(commonStrings).GET.clone(); java_field }).clone());
            }
            if true {
                let mut size: i32 = jcall!(acceptableResponseUtil).size();
                for index in (0..size) {
                    if (acceptable.cmp(&jcall!(acceptableResponseUtil).get(index.clone())) as i32) == 0 {
                        result = { let java_value = (jcall!(acceptableResponseUtil).getTagName(index.clone())).clone(); java_value };
                    }
                }
            }
            if jcall!(unsafe { crate::org::allbinary::logic::communication::log::config::r#type::LogConfigTypes::LogConfigTypes_LOGGING.clone() }).contains(crate::java_into_object(({ let java_field = jcall!(LogConfigTypeFactory::getInstance()).HTTP.clone(); java_field }).clone())) {
                jcall!(self.logUtil).putF(format!("{}{}", String::from("Response Type: "), result), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(commonStrings).GET.clone(); java_field }).clone());
            }
            return Some(result.clone());
        })) {
            Ok(java_return) => java_return,
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            if jcall!(unsafe { crate::org::allbinary::logic::communication::log::config::r#type::LogConfigTypes::LogConfigTypes_LOGGING.clone() }).contains(crate::java_into_object(({ let java_field = jcall!(LogConfigTypeFactory::getInstance()).HTTPERROR.clone(); java_field }).clone())) {
                jcall!(self.logUtil).put(({ let java_field = jcall!(commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(commonStrings).GET.clone(); java_field }).clone(), crate::java_into_object(e.clone()));
            }
            panic!("{:?}", e);
            None
            }
        };if let Some(java_return) = java_try_result { return java_return; }unreachable!("try statement")
    }
}

