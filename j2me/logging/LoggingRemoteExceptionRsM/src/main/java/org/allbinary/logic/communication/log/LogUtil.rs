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
use crate::java::io::IOException::IOException;
use crate::org::apache::xmlrpc::XmlRpcException::XmlRpcException;
use crate::org::allbinary::string::CommonSeps::CommonSeps;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::logic::system::security::licensing::AbeClientInformationInterface::AbeClientInformationInterface;
use crate::org::allbinary::canvas::SpecialMessageUtil::SpecialMessageUtil;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::org::allbinary::time::TimeDelayHelper::TimeDelayHelper;
use crate::org::allbinary::util::ABHashtable::ABHashtable;
use crate::java::lang::RuntimeException::*;
use super::Log::Log;
use super::XmlRpcRemoteLogClient::XmlRpcRemoteLogClient;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

//ActualPlatform
pub struct LogUtil {
    pub MESSAGE: String,
    pub isFirstException: bool,
    pub timeDelayHelper: Option<Rc<RefCell<dyn crate::org::allbinary::time::TimeDelayHelper::TimeDelayHelperDyn>>>,
    pub abeClientInformation: Option<Rc<RefCell<dyn AbeClientInformationInterface>>>,
    pub stringBuffer: Option<Rc<RefCell<StringMaker>>>,
}

pub static LogUtil_instance: crate::JavaStatic<Option<Rc<RefCell<LogUtil>>>> = crate::JavaStatic::new(|| LogUtil::new());

impl LogUtil {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<LogUtil>>> {
        return LogUtil_instance.with(Clone::clone).clone();
    }
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            MESSAGE: String::new(),
            isFirstException: false,
            timeDelayHelper: None,
            abeClientInformation: None,
            stringBuffer: None,
        };
        this.MESSAGE = String::from("message");
        this.isFirstException = true;
        this.timeDelayHelper = TimeDelayHelper::new(200000).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::time::TimeDelayHelper::TimeDelayHelperDyn>>);
        this.stringBuffer = StringMaker::new();
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct())))
    }
    

    pub fn putL(&mut self, mut log: Option<Rc<RefCell<Log>>>) {
        if log.is_none() {
            return;
        }
        let mut specialMessage: String = jcall!(log).getSpecialMessage();
        let mut anyType: Option<Rc<RefCell<Box<dyn std::any::Any>>>> = jcall!(log).getObject();
        let mut functionName: String = jcall!(log).getFunctionName();
        let mut exception: Option<Rc<RefCell<Box<dyn std::any::Any>>>> = jcall!(log).getThrowable();
        self.put(specialMessage.clone(), crate::java_into_object(anyType.clone()), functionName.clone(), crate::java_into_object(exception.clone()));
    }
    

    pub fn putF(&mut self, mut specialMessage: String, mut anyType: Option<Rc<RefCell<Box<dyn std::any::Any>>>>, mut functionName: String) {
    }
    

    pub fn putFS(&mut self, mut specialMessage: String, mut className: String, mut functionName: String) {
    }
    

    pub fn put(&mut self, mut specialMessage: String, mut anyType: Option<Rc<RefCell<Box<dyn std::any::Any>>>>, mut functionName: String, mut exception: Option<Rc<RefCell<Box<dyn std::any::Any>>>>) {
        if exception.is_some() {
            if ({ let java_type: &str = &std::any::type_name_of_val(&exception); let java_parts: Vec<&str> = java_type.split("::").collect(); if java_parts.len() >= 3 && java_parts[java_parts.len() - 1] == java_parts[java_parts.len() - 2] { java_parts[1..java_parts.len() - 1].join(".") } else { java_type.to_string() } }.cmp(&jcall!(std::any::type_name::<XmlRpcException>()).getName()) as i32) == 0 {
                return;
            }
            if ({ let java_type: &str = &std::any::type_name_of_val(&exception); let java_parts: Vec<&str> = java_type.split("::").collect(); if java_parts.len() >= 3 && java_parts[java_parts.len() - 1] == java_parts[java_parts.len() - 2] { java_parts[1..java_parts.len() - 1].join(".") } else { java_type.to_string() } }.cmp(&jcall!(std::any::type_name::<IOException>()).getName()) as i32) == 0 {
                return;
            }
            if self.isFirstException || jcall!(self.timeDelayHelper).isTimeTNT() {
                let mut className: String = ({ let java_field = jcall!(CommonStrings::getInstance()).EMPTY.clone(); java_field }).clone();
                self.isFirstException = false;
                if anyType.is_some() && true {
                    className = { let java_value = ({ let java_type: &str = &std::any::type_name_of_val(&anyType); let java_parts: Vec<&str> = java_type.split("::").collect(); if java_parts.len() >= 3 && java_parts[java_parts.len() - 1] == java_parts[java_parts.len() - 2] { java_parts[1..java_parts.len() - 1].join(".") } else { java_type.to_string() } }.clone()).clone(); java_value };
                }
                let mut message: String = jcall!(LogFormatUtil::LogFormatUtil::getInstance()).get(className.clone(), functionName.clone(), specialMessage.clone(), crate::java_into_object(exception.clone()));
                match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    println!("{}", String::from("Eeeek"));
                    if self.abeClientInformation.is_none() {
                        panic!("{:?}", format!("{}: {:?}", "RuntimeException", ()));
                    }
                    let mut hashtable: Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>> = jcall!(self.abeClientInformation).toHashtable();
                    { let java_receiver = self.stringBuffer.clone(); let java_arguments = (0, jcall!(self.stringBuffer).length(),); jcall!(java_receiver).delete(java_arguments.0, java_arguments.1); };
                    jcall!(self.stringBuffer).append(message.clone());
                    { let java_receiver = self.stringBuffer.clone(); let java_arguments = (({ let java_field = jcall!(CommonSeps::getInstance()).SPACE.clone(); java_field }).clone(),); jcall!(java_receiver).append(java_arguments.0); };
                    { let java_receiver = self.stringBuffer.clone(); let java_arguments = (jcall!(SpecialMessageUtil::getInstance()).get(),); jcall!(java_receiver).append(java_arguments.0); };
                    jcall!(hashtable).put(crate::java_into_object(self.MESSAGE.clone()), crate::java_into_object(jcall!(self.stringBuffer).toString()));
                    jcall!(XmlRpcRemoteLogClient::new(self.abeClientInformation.clone())).get(crate::java_into_object(hashtable.clone()));
                })) {
                    Ok(_) => {}
                    Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

                    println!("{}", String::from("Exception"));
                    eprintln!("{:?}", e);
                    }
                }
            }
        }
    }
}

