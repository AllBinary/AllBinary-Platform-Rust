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
// package org.allbinary.data.resource
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::java::io::InputStream::InputStream;
use crate::org::allbinary::logic::NullUtil::NullUtil;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::string::CommonSeps::CommonSeps;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::java::lang::Thread::*;
use crate::java::lang::Exception::*;
use crate::java::lang::ClassLoader::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

//J2SE - J2ME
pub struct ResourceUtil {
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of ResourceUtil
impl crate::java::lang::JavaCycles::JavaTrace for ResourceUtil {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.logUtil, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.logUtil);
    }
}

pub static mut ResourceUtil_classLoader: std::cell::LazyCell<Option<Rc<RefCell<Box<dyn std::any::Any>>>>> = std::cell::LazyCell::new(|| ({ let java_field = jcall!(NullUtil::getInstance()).NULL_OBJECT.clone(); java_field }).clone());
pub static ResourceUtil_instance: crate::JavaStatic<Option<Rc<RefCell<ResourceUtil>>>> = crate::JavaStatic::new(|| ResourceUtil::new());

impl ResourceUtil {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<ResourceUtil>>> {
        return ResourceUtil_instance.with(Clone::clone).clone();
    }
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            logUtil: None,
        };
        this.logUtil = LogUtil::getInstance();
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
    

    pub fn setLoadingPaths(&mut self, mut path: String, mut ext: String) {
        { let java_receiver = self.logUtil.clone(); let java_arguments = (({ let java_field = jcall!(CommonStrings::getInstance()).NOT_IMPLEMENTED.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("setLoadingPaths"),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
    }
    

    pub fn setClassLoader(&mut self, mut classLoader: Option<Rc<RefCell<ClassLoader>>>) {
        { let java_receiver = self.logUtil.clone(); let java_arguments = (jcall!(StringMaker::new()).append(String::from("Resource Loader: ")).append({ let java_type: &str = &std::any::type_name_of_val(&classLoader); let java_parts: Vec<&str> = java_type.split("::").collect(); if java_parts.len() >= 3 && java_parts[java_parts.len() - 1] == java_parts[java_parts.len() - 2] { java_parts[1..java_parts.len() - 1].join(".") } else { java_type.to_string() } }).toString(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("setClassLoader"),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
        unsafe { *ResourceUtil_classLoader = crate::java_into_object(classLoader.clone()) };
    }
    

    // throws Exception
    pub fn getResourceAsStream(&mut self, mut resource: String) -> Option<Rc<RefCell<dyn crate::java::io::InputStream::InputStreamDyn>>> {
        let mut inputStream: Option<Rc<RefCell<dyn crate::java::io::InputStream::InputStreamDyn>>> = self.getResourceAsStreamAtStart(resource.clone(), 2);
        if inputStream.is_none() {
            inputStream = self.getResourceAsStreamAtStart(resource.clone(), 1);
            if inputStream.is_none() {
                panic!("{:?}", format!("{}: {:?}", "Exception", (jcall!(StringMaker::new()).append(String::from("Unable to obtain: ")).append(resource.clone()).toString())));
            }
        }
        return inputStream.clone();
    }
    

    // throws Exception
    pub fn getResourceAsStreamAtStart(&mut self, mut resource: String, mut startIndex: i32) -> Option<Rc<RefCell<dyn crate::java::io::InputStream::InputStreamDyn>>> {
        let mut commonSeps: Option<Rc<RefCell<CommonSeps>>> = CommonSeps::getInstance();
        let mut index: i32 = resource.find(&({ let java_field = jcall!(commonSeps).COLON.clone(); java_field }).clone()).map(|index| index as i32).unwrap_or(-1);
        let mut resourcePath: String = resource[(index + startIndex) as usize..].to_string();
        let mut inputStream: Option<Rc<RefCell<dyn crate::java::io::InputStream::InputStreamDyn>>> = crate::java::lang::ClassLoader::ClassLoader::getSystemResourceAsStream(resourcePath.clone());
        if inputStream.is_some() {
            return inputStream.clone();
        }
        let mut classLoader: Option<Rc<RefCell<ClassLoader>>> = { let java_object = (unsafe { ResourceUtil_classLoader.clone() }).clone(); java_object.as_ref().and_then(|object| object.borrow().downcast_ref::<Option<Rc<RefCell<ClassLoader>>>>().expect("ClassCastException").clone()) };
        inputStream = { let java_value = (jcall!(classLoader).getResourceAsStream(resourcePath.clone())).clone(); java_value };
        if inputStream.is_some() {
            return inputStream.clone();
        }
        inputStream = { let java_value = (jcall!(jcall!(Thread::currentThread()).getContextClassLoader()).getResourceAsStream(resourcePath.clone())).clone(); java_value };
        if inputStream.is_some() {
            return inputStream.clone();
        }
        return inputStream.clone();
    }
    

    pub fn addResource(&mut self, mut resource: String, mut value: Option<i32>) {
    }
}

