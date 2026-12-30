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
// package org.allbinary.logic.system.security.licensing
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::logic::string::StringUtil::StringUtil;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use super::ClientInformation::ClientInformation;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct ClientInformationFactory {
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of ClientInformationFactory
impl crate::java::lang::JavaCycles::JavaTrace for ClientInformationFactory {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
    }
    fn java_clear(&mut self) {
    }
}


impl ClientInformationFactory {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
        };
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(Rc::new(RefCell::new(Self::new_struct()))))
    }
    

    pub fn getInstance(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::logic::system::security::licensing::ClientInformation::ClientInformationDyn>>> {
        let mut logUtil: Option<Rc<RefCell<LogUtil>>> = LogUtil::getInstance();
        let mut commonStrings: Option<Rc<RefCell<CommonStrings>>> = CommonStrings::getInstance();
        jcall!(logUtil).putF(({ let java_field = jcall!(commonStrings).NOT_IMPLEMENTED.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(commonStrings).GET_INSTANCE.clone(); java_field }).clone());
        let mut stringUtil: Option<Rc<RefCell<StringUtil>>> = StringUtil::getInstance();
        return ClientInformation::new(({ let java_field = jcall!(stringUtil).NULL_STRING.clone(); java_field }).clone(), ({ let java_field = jcall!(stringUtil).NULL_STRING.clone(); java_field }).clone(), ({ let java_field = jcall!(stringUtil).NULL_STRING.clone(); java_field }).clone(), ({ let java_field = jcall!(stringUtil).NULL_STRING.clone(); java_field }).clone()).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::logic::system::security::licensing::ClientInformation::ClientInformationDyn>>);
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " ClientInformationFactory ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::logic::system::security::licensing::ClientInformationFactory::ClientInformationFactoryDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::logic::system::security::licensing::ClientInformationFactory::ClientInformationFactoryDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
        }
    }
}
pub trait ClientInformationFactoryDyn: std::any::Any {
    fn as_ClientInformationFactory(&self) -> &ClientInformationFactory;
    fn as_ClientInformationFactory_mut(&mut self) -> &mut ClientInformationFactory;
    fn getInstance(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::logic::system::security::licensing::ClientInformation::ClientInformationDyn>>> { ClientInformationFactory::getInstance(self.as_ClientInformationFactory_mut()) }
}
impl ClientInformationFactoryDyn for ClientInformationFactory {
    fn as_ClientInformationFactory(&self) -> &ClientInformationFactory { self }
    fn as_ClientInformationFactory_mut(&mut self) -> &mut ClientInformationFactory { self }
}


