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
// package org.allbinary.logic.communication.log.config.type
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::data::tree::dom::DomNodeHelper::DomNodeHelper;
use crate::org::allbinary::data::tree::dom::DomSearchHelper::DomSearchHelper;
use crate::org::allbinary::logic::communication::log::PreLogUtil::PreLogUtil;
use crate::org::allbinary::logic::communication::log::config::LoggingInitInfo::LoggingInitInfo;
use crate::org::allbinary::util::BasicArrayList::BasicArrayList;
use crate::org::allbinary::util::BasicArrayListD::BasicArrayListD;
use crate::org::w3c::dom::Node::Node;
use crate::java::lang::Exception::*;
use super::LogConfigType::LogConfigType;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct LogConfigTypes {
}

pub static LogConfigTypes_JSP_ERROR_NO_FUNCTION: crate::JavaStatic<String> = crate::JavaStatic::new(|| String::from("in JSP Not In Function"));
pub static mut LogConfigTypes_LOGGING: std::cell::LazyCell<Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>> = std::cell::LazyCell::new(|| BasicArrayListD::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>));

impl LogConfigTypes {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    // Java static initializer: call this once at startup
    pub fn static_init() {
        LogConfigTypes::init();
    }
    

    pub fn new_struct() -> Self {
        let mut this = Self {
        };
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct())))
    }
    

    // synchronized
    pub fn init() {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            PreLogUtil::put(String::from("Initialize LogconfigTypes"), crate::java_into_object(String::from("LogConfigTypes")), String::from("init()"));
            LogConfigTypeFactory::LogConfigTypeFactory::getInstance();
            let mut loggingInitInfo: Option<Rc<RefCell<LoggingInitInfo>>> = LoggingInitInfo::new();
            let mut logConfigTypeVector: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> = jcall!(loggingInitInfo).getTypeList();
            PreLogUtil::put(format!("{}{}", String::from("Number Of Log Configs: "), jcall!(loggingInitInfo).getNumberOfLogConfigs()), crate::java_into_object(String::from("LogConfigTypes")), String::from("init()"));
            PreLogUtil::put(format!("{}{}", String::from("Number Of Log Config Type Names: "), jcall!(logConfigTypeVector).size()), crate::java_into_object(String::from("LogConfigTypes")), String::from("init()"));
            jcall!(unsafe { LogConfigTypes_LOGGING.clone() }).addAllList(logConfigTypeVector.clone());
            jcall!(unsafe { LogConfigTypes_LOGGING.clone() }).add(crate::java_into_object(({ let java_field = jcall!(LogConfigTypeFactory::LogConfigTypeFactory::getInstance()).NETBEANS_MODULE.clone(); java_field }).clone()));
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            PreLogUtil::putSE(String::from("Unable to initialize LogConfigTypes"), String::from("LogConfigTypes"), String::from("init()"), crate::java_into_object(e.clone()));
            }
        }
    }
    

    // throws Exception
    pub fn getInstance(mut node: Option<Rc<RefCell<Node>>>) -> Option<Rc<RefCell<LogConfigType>>> {
        let mut nameValueNode: Option<Rc<RefCell<Node>>> = DomSearchHelper::getNode(({ let java_field = jcall!(LogConfigTypeData::LogConfigTypeData::getInstance()).NAME.clone(); java_field }).clone(), jcall!(node).getChildNodes());
        let mut name: String = DomNodeHelper::getTextNodeValue(nameValueNode.clone());
        let mut descriptionValueNode: Option<Rc<RefCell<Node>>> = DomSearchHelper::getNodeNoThrow(({ let java_field = jcall!(LogConfigTypeData::LogConfigTypeData::getInstance()).DESCRIPTION.clone(); java_field }).clone(), jcall!(node).getChildNodes());
        if descriptionValueNode.is_some() {
            let mut description: String = DomNodeHelper::getTextNodeValue(descriptionValueNode.clone());
        }
        let mut availableLogConfigTypes: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> = unsafe { crate::org::allbinary::logic::communication::log::config::r#type::LogConfigType::LogConfigType_availableLogConfigTypes.clone() }.clone();
        let mut size: i32 = jcall!(availableLogConfigTypes).size();
        let mut logConfigType: Option<Rc<RefCell<LogConfigType>>> = None;
        for index in (0..size) {
            logConfigType = { let java_value = ({ let java_object = (jcall!(availableLogConfigTypes).get(index.clone())).clone(); java_object.as_ref().and_then(|object| object.borrow().downcast_ref::<Option<Rc<RefCell<LogConfigType>>>>().expect("ClassCastException").clone()) }).clone(); java_value };
            if (jcall!(logConfigType).getName().cmp(&name.clone()) as i32) == 0 {
                return logConfigType.clone();
            }
        }
        panic!("{:?}", format!("{}: {:?}", "Exception", (format!("{}{}", String::from("No Such LogConfigType: "), name))));
    }

    // Java class initialization: the static initializers, once
    pub fn java_class_init() {
        thread_local! { static JAVA_CLASS_INITIALIZED: std::cell::Cell<bool> = std::cell::Cell::new(false); }
        if JAVA_CLASS_INITIALIZED.with(|initialized| initialized.replace(true)) { return; }
        Self::static_init();
    }
}

