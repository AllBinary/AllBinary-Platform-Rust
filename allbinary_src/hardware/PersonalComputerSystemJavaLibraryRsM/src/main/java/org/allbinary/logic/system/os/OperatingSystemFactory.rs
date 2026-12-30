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
// package org.allbinary.logic.system.os
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::logic::communication::log::Log::Log;
use crate::org::allbinary::logic::communication::log::LogFactory::LogFactory;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::logic::communication::log::config::r#type::LogConfigTypeFactory::LogConfigTypeFactory;
use crate::org::allbinary::logic::communication::log::config::r#type::LogConfigTypes::LogConfigTypes;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::logic::string::StringUtil::StringUtil;
use crate::org::allbinary::logic::system::os::linux::LinuxOperatingSystemFactory::LinuxOperatingSystemFactory;
use crate::org::allbinary::logic::system::os::solaris::SolarisOperatingSystemFactory::SolarisOperatingSystemFactory;
use crate::org::allbinary::logic::system::os::windows::WindowsOperatingSystemFactory::WindowsOperatingSystemFactory;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::java::lang::Exception::*;
use super::GenericOperatingSystem::GenericOperatingSystem;
use super::OperatingSystems::OperatingSystems;
use super::SystemProperties::SystemProperties;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct OperatingSystemFactory {
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub commonStrings: Option<Rc<RefCell<CommonStrings>>>,
    pub genericOperatingSystem: Option<Rc<RefCell<dyn crate::org::allbinary::logic::system::os::GenericOperatingSystem::GenericOperatingSystemDyn>>>,
    pub hasDetected: bool,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of OperatingSystemFactory
impl crate::java::lang::JavaCycles::JavaTrace for OperatingSystemFactory {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.logUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.commonStrings, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.genericOperatingSystem, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.logUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.commonStrings);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.genericOperatingSystem);
    }
}

pub static OperatingSystemFactory_instance: crate::JavaStatic<Option<Rc<RefCell<OperatingSystemFactory>>>> = crate::JavaStatic::new(|| OperatingSystemFactory::new());

impl OperatingSystemFactory {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<OperatingSystemFactory>>> {
        return OperatingSystemFactory_instance.with(Clone::clone).clone();
    }
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            logUtil: None,
            commonStrings: None,
            genericOperatingSystem: None,
            hasDetected: false,
        };
        this.logUtil = LogUtil::getInstance();
        this.commonStrings = CommonStrings::getInstance();
        this.genericOperatingSystem = crate::org::allbinary::logic::system::os::NoOperatingSystem::NoOperatingSystem_NO_OPERATING_SYSTEM.with(Clone::clone).clone();
        this.hasDetected = false;
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
    

    // synchronized
    pub fn getOperatingSystemInstance(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::logic::system::os::GenericOperatingSystem::GenericOperatingSystemDyn>>> {
        let java_try_result = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut operatingSystems: Option<Rc<RefCell<OperatingSystems>>> = OperatingSystems::getInstance();
            let mut systemProperties: Option<Rc<RefCell<SystemProperties>>> = SystemProperties::getInstance();
            let mut osName: String = jcall!(systemProperties).getName();
            let mut osArch: String = jcall!(systemProperties).getArch();
            let mut osVersion: String = jcall!(systemProperties).getVersion();
            if !self.hasDetected {
                jcall!(self.logUtil).putF(format!("{}{}", String::from("osName: "), osName), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStrings).GET_INSTANCE.clone(); java_field }).clone());
                self.hasDetected = true;
                if osName.find(&({ let java_field = jcall!(operatingSystems).LINUX.clone(); java_field }).clone()).map(|index| index as i32).unwrap_or(-1) >= 0 {
                    if { let java_receiver = unsafe { crate::org::allbinary::logic::communication::log::config::r#type::LogConfigTypes::LogConfigTypes_LOGGING.clone() }.clone(); let java_arguments = (crate::java_into_object(({ let java_field = jcall!(LogConfigTypeFactory::getInstance()).FACTORYERROR.clone(); java_field }).clone()),); let java_result = jcall!(java_receiver).contains(java_arguments.0); java_result } {
                        jcall!(self.logUtil).putF(String::from("Found a Linux OS"), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStrings).GET_INSTANCE.clone(); java_field }).clone());
                    }
                    self.genericOperatingSystem = { let java_value = (jcall!(LinuxOperatingSystemFactory::getInstance()).getOperatingSystemInstance()).clone(); java_value };
                } else if osName.find(&({ let java_field = jcall!(operatingSystems).WINDOWS.clone(); java_field }).clone()).map(|index| index as i32).unwrap_or(-1) >= 0 {
                    if { let java_receiver = unsafe { crate::org::allbinary::logic::communication::log::config::r#type::LogConfigTypes::LogConfigTypes_LOGGING.clone() }.clone(); let java_arguments = (crate::java_into_object(({ let java_field = jcall!(LogConfigTypeFactory::getInstance()).FACTORYERROR.clone(); java_field }).clone()),); let java_result = jcall!(java_receiver).contains(java_arguments.0); java_result } {
                        jcall!(self.logUtil).putF(String::from("Found a Windows OS"), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStrings).GET_INSTANCE.clone(); java_field }).clone());
                    }
                    self.genericOperatingSystem = { let java_value = (jcall!(WindowsOperatingSystemFactory::getInstance()).getOperatingSystemInstance()).clone(); java_value };
                } else if osName.find(&({ let java_field = jcall!(operatingSystems).SOLARIS.clone(); java_field }).clone()).map(|index| index as i32).unwrap_or(-1) >= 0 {
                    if { let java_receiver = unsafe { crate::org::allbinary::logic::communication::log::config::r#type::LogConfigTypes::LogConfigTypes_LOGGING.clone() }.clone(); let java_arguments = (crate::java_into_object(({ let java_field = jcall!(LogConfigTypeFactory::getInstance()).FACTORYERROR.clone(); java_field }).clone()),); let java_result = jcall!(java_receiver).contains(java_arguments.0); java_result } {
                        jcall!(self.logUtil).putF(String::from("Found a Solaris OS"), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStrings).GET_INSTANCE.clone(); java_field }).clone());
                    }
                    self.genericOperatingSystem = { let java_value = (jcall!(SolarisOperatingSystemFactory::getInstance()).getOperatingSystemInstance()).clone(); java_value };
                } else {
                    panic!("{:?}", format!("{}: {:?}", "Exception", (jcall!(StringMaker::new()).append(String::from("OS Not Supported: ")).append(osName.clone()).toString())));
                }
                let mut log: Option<Rc<RefCell<Log>>> = LogFactory::getInstanceF(jcall!(StringMaker::new()).append(String::from("OperatingSystem Info: ")).append(jcall!(StringUtil::getInstance()).toString(crate::java_into_object(self.genericOperatingSystem.clone()))).toString(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStrings).GET_INSTANCE.clone(); java_field }).clone());
                println!("{}", jcall!(log).toString());
                jcall!(self.logUtil).putL(log.clone());
            }
            return Some(self.genericOperatingSystem.clone());
        })) {
            Ok(java_return) => java_return,
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            if { let java_receiver = unsafe { crate::org::allbinary::logic::communication::log::config::r#type::LogConfigTypes::LogConfigTypes_LOGGING.clone() }.clone(); let java_arguments = (crate::java_into_object(({ let java_field = jcall!(LogConfigTypeFactory::getInstance()).FACTORYERROR.clone(); java_field }).clone()),); let java_result = jcall!(java_receiver).contains(java_arguments.0); java_result } {
                jcall!(self.logUtil).put(({ let java_field = jcall!(self.commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStrings).GET_INSTANCE.clone(); java_field }).clone(), crate::java_into_object(e.clone()));
            }
            return crate::org::allbinary::logic::system::os::NoOperatingSystem::NoOperatingSystem_NO_OPERATING_SYSTEM.with(Clone::clone).clone();
            None
            }
        };if let Some(java_return) = java_try_result { return java_return; }unreachable!("try statement")
    }
}

