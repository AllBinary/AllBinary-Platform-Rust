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
// package org.allbinary.logic.io
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::java::io::InputStream::InputStream;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::logic::io::file::AbFile::AbFile;
use crate::org::allbinary::logic::communication::log::config::r#type::LogConfigTypeFactory::LogConfigTypeFactory;
use crate::org::allbinary::logic::communication::log::config::r#type::LogConfigTypes::LogConfigTypes;
use crate::java::lang::Exception::*;
use super::AbFileLocalInputStream::AbFileLocalInputStream;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct CloudStreamUtil {
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
}

pub static CloudStreamUtil_instance: crate::JavaStatic<Option<Rc<RefCell<CloudStreamUtil>>>> = crate::JavaStatic::new(|| CloudStreamUtil::new());

impl CloudStreamUtil {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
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
    

    pub fn getInstance() -> Option<Rc<RefCell<CloudStreamUtil>>> {
        return CloudStreamUtil_instance.with(Clone::clone).clone();
    }
    

    // throws Exception
    pub fn getFile(&mut self, mut file: Option<Rc<RefCell<AbFile>>>) -> Option<Rc<RefCell<dyn crate::java::io::InputStream::InputStreamDyn>>> {
        let mut inputStream: Option<Rc<RefCell<dyn crate::java::io::InputStream::InputStreamDyn>>> = AbFileInputStream::AbFileInputStream::createFromAbFile(file.clone()).map(|reference| reference as Rc<RefCell<dyn crate::java::io::InputStream::InputStreamDyn>>);
        let mut available: i32 = jcall!(inputStream).as_InputStream_mut().available();
        if available > 0 {
            if jcall!(unsafe { crate::org::allbinary::logic::communication::log::config::r#type::LogConfigTypes::LogConfigTypes_LOGGING.clone() }).contains(crate::java_into_object(({ let java_field = jcall!(LogConfigTypeFactory::getInstance()).VIEW.clone(); java_field }).clone())) {
                jcall!(self.logUtil).putF(format!("{}{}", String::from("Cloud File Bytes: "), available), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("processRequest()"));
            }
        }
        return inputStream.clone();
    }
    

    // throws Exception
    pub fn getFileAnyWhere(&mut self, mut file: Option<Rc<RefCell<AbFile>>>) -> Option<Rc<RefCell<dyn crate::java::io::InputStream::InputStreamDyn>>> {
        let mut inputStream: Option<Rc<RefCell<dyn crate::java::io::InputStream::InputStreamDyn>>> = AbFileLocalInputStream::new(file.clone()).map(|reference| reference as Rc<RefCell<dyn crate::java::io::InputStream::InputStreamDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::java::io::InputStream::InputStreamDyn>>);
        let mut available: i32 = jcall!(inputStream).as_InputStream_mut().available();
        if available > 0 {
            if jcall!(unsafe { crate::org::allbinary::logic::communication::log::config::r#type::LogConfigTypes::LogConfigTypes_LOGGING.clone() }).contains(crate::java_into_object(({ let java_field = jcall!(LogConfigTypeFactory::getInstance()).VIEW.clone(); java_field }).clone())) {
                jcall!(self.logUtil).putF(format!("{}{}", String::from("Local File Bytes: "), available), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("processRequest()"));
            }
        } else {
            inputStream = { let java_value = (AbFileInputStream::AbFileInputStream::createFromAbFile(file.clone())).clone(); java_value }.map(|reference| reference as Rc<RefCell<dyn crate::java::io::InputStream::InputStreamDyn>>);
            available = { let java_value = (jcall!(inputStream).as_InputStream_mut().available()).clone(); java_value };
            if available > 0 {
                if jcall!(unsafe { crate::org::allbinary::logic::communication::log::config::r#type::LogConfigTypes::LogConfigTypes_LOGGING.clone() }).contains(crate::java_into_object(({ let java_field = jcall!(LogConfigTypeFactory::getInstance()).VIEWERROR.clone(); java_field }).clone())) {
                    jcall!(self.logUtil).putF(format!("{}{}", String::from("Cloud File Bytes: "), available), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("processRequest()"));
                }
            }
        }
        return inputStream.clone();
    }
    

    // throws Exception
    pub fn getFileLocal(&mut self, mut file: Option<Rc<RefCell<AbFile>>>) -> Option<Rc<RefCell<dyn crate::java::io::InputStream::InputStreamDyn>>> {
        let mut inputStream: Option<Rc<RefCell<dyn crate::java::io::InputStream::InputStreamDyn>>> = AbFileLocalInputStream::new(file.clone()).map(|reference| reference as Rc<RefCell<dyn crate::java::io::InputStream::InputStreamDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::java::io::InputStream::InputStreamDyn>>);
        let mut available: i32 = jcall!(inputStream).as_InputStream_mut().available();
        if available > 0 {
            if jcall!(unsafe { crate::org::allbinary::logic::communication::log::config::r#type::LogConfigTypes::LogConfigTypes_LOGGING.clone() }).contains(crate::java_into_object(({ let java_field = jcall!(LogConfigTypeFactory::getInstance()).VIEW.clone(); java_field }).clone())) {
                jcall!(self.logUtil).putF(format!("{}{}", String::from("Local File Bytes: "), available), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("processRequest()"));
            }
        }
        return inputStream.clone();
    }
}

