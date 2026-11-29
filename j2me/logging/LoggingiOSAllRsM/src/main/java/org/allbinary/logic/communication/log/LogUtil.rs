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
use crate::org::allbinary::logic::TsUtil::TsUtil;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::string::CommonSeps::CommonSeps;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use super::LogFormatUtil::LogFormatUtil;
use super::Log::Log;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

fn java_string_hash(text: &str) -> i32 {
    text.chars().fold(0i32, |hash, character| hash.wrapping_mul(31).wrapping_add(character as i32))
}

//ActualPlatform
pub struct LogUtil {
    pub logFormatUtil: Option<Rc<RefCell<LogFormatUtil>>>,
}

pub static LogUtil_instance: crate::JavaStatic<Option<Rc<RefCell<LogUtil>>>> = crate::JavaStatic::new(|| LogUtil::new());
pub static LogUtil_LOG_SUCCESS: crate::JavaStatic<String> = crate::JavaStatic::new(|| String::from("org.allbinary: "));

impl LogUtil {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<LogUtil>>> {
        return LogUtil_instance.with(Clone::clone).clone();
    }
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            logFormatUtil: None,
        };
        this.logFormatUtil = LogFormatUtil::getInstance();
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct())))
    }
    

    pub fn putL(&mut self, mut log: Option<Rc<RefCell<Log>>>) {
        let mut specialMessage: String = jcall!(log).getSpecialMessage();
        let mut anyType: Option<Rc<RefCell<Box<dyn std::any::Any>>>> = jcall!(log).getObject();
        let mut functionName: String = jcall!(log).getFunctionName();
        let mut exception: Option<Rc<RefCell<Box<dyn std::any::Any>>>> = jcall!(log).getThrowable();
        self.put(specialMessage.clone(), crate::java_into_object(anyType.clone()), functionName.clone(), crate::java_into_object(exception.clone()));
    }
    

    pub fn putF(&mut self, mut specialMessage: String, mut anyType: Option<Rc<RefCell<Box<dyn std::any::Any>>>>, mut functionName: String) {
        let mut className: String = ({ let java_field = jcall!(CommonStrings::getInstance()).EMPTY.clone(); java_field }).clone();
        if true {
            className = { let java_value = (jcall!(StringMaker::new()).append({ let java_type: &str = &std::any::type_name_of_val(&anyType); let java_parts: Vec<&str> = java_type.split("::").collect(); if java_parts.len() >= 3 && java_parts[java_parts.len() - 1] == java_parts[java_parts.len() - 2] { java_parts[1..java_parts.len() - 1].join(".") } else { java_type.to_string() } }).append(({ let java_field = jcall!(CommonSeps::getInstance()).COLON.clone(); java_field }).clone()).append(format!("{:x}", (jcall!(TsUtil::getInstance()).hashCode(anyType.clone())) as i32)).toString().clone()).clone(); java_value };
        }
        let mut message: String = jcall!(self.logFormatUtil).getS(className.clone(), functionName.clone(), specialMessage.clone());
        print!("{}", LogUtil_LOG_SUCCESS.with(Clone::clone).clone());
        println!("{}", message.clone());
    }
    

    pub fn putFS(&mut self, mut specialMessage: String, mut className: String, mut functionName: String) {
        className = { let java_value = (jcall!(StringMaker::new()).append(className.clone()).append(({ let java_field = jcall!(CommonSeps::getInstance()).COLON.clone(); java_field }).clone()).append(format!("{:x}", (jcall!(TsUtil::getInstance()).hashCode(self.base.anyType.clone())) as i32)).toString().clone()).clone(); java_value };
        let mut message: String = jcall!(self.logFormatUtil).getS(className.clone(), functionName.clone(), specialMessage.clone());
        print!("{}", LogUtil_LOG_SUCCESS.with(Clone::clone).clone());
        println!("{}", message.clone());
    }
    

    pub fn put(&mut self, mut specialMessage: String, mut anyType: Option<Rc<RefCell<Box<dyn std::any::Any>>>>, mut functionName: String, mut exception: Option<Rc<RefCell<Box<dyn std::any::Any>>>>) {
        let mut className: String = ({ let java_field = jcall!(CommonStrings::getInstance()).EMPTY.clone(); java_field }).clone();
        if true {
            className = { let java_value = (jcall!(StringMaker::new()).append({ let java_type: &str = &std::any::type_name_of_val(&anyType); let java_parts: Vec<&str> = java_type.split("::").collect(); if java_parts.len() >= 3 && java_parts[java_parts.len() - 1] == java_parts[java_parts.len() - 2] { java_parts[1..java_parts.len() - 1].join(".") } else { java_type.to_string() } }).append(({ let java_field = jcall!(CommonSeps::getInstance()).COLON.clone(); java_field }).clone()).append(format!("{:x}", (jcall!(TsUtil::getInstance()).hashCode(anyType.clone())) as i32)).toString().clone()).clone(); java_value };
        }
        let mut message: String = jcall!(self.logFormatUtil).get(className.clone(), functionName.clone(), specialMessage.clone(), crate::java_into_object(exception.clone()));
        print!("{}", LogUtil_LOG_SUCCESS.with(Clone::clone).clone());
        println!("{}", message.clone());
    }
}

