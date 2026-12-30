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
// package org.allbinary.game.layer.resources
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::game::configuration::GameConfigurationCentral::GameConfigurationCentral;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::logic::string::StringUtil::StringUtil;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::java::lang::Exception::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct BasicGameResources {
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub RESOURCE: String,
    pub RESOURCE_DESTROY: String,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of BasicGameResources
impl crate::java::lang::JavaCycles::JavaTrace for BasicGameResources {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.logUtil, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.logUtil);
    }
}

pub static BasicGameResources_stringBuffer: crate::JavaStatic<Option<Rc<RefCell<StringMaker>>>> = crate::JavaStatic::new(|| StringMaker::new());

impl BasicGameResources {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            logUtil: None,
            RESOURCE: String::new(),
            RESOURCE_DESTROY: String::new(),
        };
        this.logUtil = LogUtil::getInstance();
        this.RESOURCE = ({ let java_field = jcall!(StringUtil::getInstance()).EMPTY_STRING.clone(); java_field }).clone();
        this.RESOURCE_DESTROY = ({ let java_field = jcall!(StringUtil::getInstance()).EMPTY_STRING.clone(); java_field }).clone();
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct()))))
    }
    

    pub fn init(&mut self, mut ROOT: String, mut SIZE: Vec<String>) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut scale: i32 = ((jcall!(({ let java_field = jcall!(GameConfigurationCentral::getInstance()).SCALE.clone(); java_field })).getValue()).unwrap() as i32);
            if scale > 1 && scale - 1 < (SIZE.len() as i32) {
                { let java_arguments = (ROOT.clone(), SIZE[(scale - 1) as usize].clone(),); crate::org::allbinary::game::layer::resources::BasicGameResources::BasicGameResourcesDyn::append(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::layer::resources::BasicGameResources::BasicGameResourcesDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0, java_arguments.1) };
            } else {
                panic!("{:?}", format!("{}: {:?}", "Exception", ({ let java_argument = jcall!(StringMaker::new()).append(String::from("Invalid Value: ")).appendint(scale.clone()).toString(); java_argument })));
            }
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            let mut commonStrings: Option<Rc<RefCell<CommonStrings>>> = CommonStrings::getInstance();
            jcall!(self.logUtil).put(({ let java_field = jcall!(commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(commonStrings).INIT.clone(); java_field }).clone(), crate::java_into_object(e.clone()));
            }
        }
    }
    

    // throws Exception
    pub fn append(&mut self, mut ROOT: String, mut sizeString: String) {
        let mut DESTROY: String = String::from("_destroy");
        let mut string: String = { let java_arguments = (); crate::org::allbinary::game::layer::resources::BasicGameResources::BasicGameResourcesDyn::getString(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::layer::resources::BasicGameResources::BasicGameResourcesDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        { let java_receiver = BasicGameResources_stringBuffer.with(Clone::clone).clone(); let java_arguments = (0, jcall!(BasicGameResources_stringBuffer.with(Clone::clone)).length(),); jcall!(java_receiver).delete(java_arguments.0, java_arguments.1); };
        jcall!(BasicGameResources_stringBuffer.with(Clone::clone)).append(ROOT.clone());
        jcall!(BasicGameResources_stringBuffer.with(Clone::clone)).append(string.clone());
        jcall!(BasicGameResources_stringBuffer.with(Clone::clone)).append(sizeString.clone());
        self.RESOURCE = { let java_value = (jcall!(BasicGameResources_stringBuffer.with(Clone::clone)).toString()).clone(); java_value };
        { let java_receiver = BasicGameResources_stringBuffer.with(Clone::clone).clone(); let java_arguments = (0, jcall!(BasicGameResources_stringBuffer.with(Clone::clone)).length(),); jcall!(java_receiver).delete(java_arguments.0, java_arguments.1); };
        jcall!(BasicGameResources_stringBuffer.with(Clone::clone)).append(ROOT.clone());
        jcall!(BasicGameResources_stringBuffer.with(Clone::clone)).append(DESTROY.clone());
        jcall!(BasicGameResources_stringBuffer.with(Clone::clone)).append(string.clone());
        jcall!(BasicGameResources_stringBuffer.with(Clone::clone)).append(sizeString.clone());
        self.RESOURCE_DESTROY = { let java_value = (jcall!(BasicGameResources_stringBuffer.with(Clone::clone)).toString()).clone(); java_value };
    }
    

    // throws Exception
    pub fn getString(&mut self) -> String {
        return jcall!(GameGraphicsResourceUtil::GameGraphicsResourceUtil::getInstance()).getName();
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " BasicGameResources ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::layer::resources::BasicGameResources::BasicGameResourcesDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::layer::resources::BasicGameResources::BasicGameResourcesDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            logUtil: None,
            RESOURCE: String::new(),
            RESOURCE_DESTROY: String::new(),
        }
    }
}
pub trait BasicGameResourcesDyn: std::any::Any {
    fn as_BasicGameResources(&self) -> &BasicGameResources;
    fn as_BasicGameResources_mut(&mut self) -> &mut BasicGameResources;
    fn init(&mut self, mut ROOT: String, mut SIZE: Vec<String>) { BasicGameResources::init(self.as_BasicGameResources_mut(), ROOT, SIZE) }
    fn append(&mut self, mut ROOT: String, mut sizeString: String) { BasicGameResources::append(self.as_BasicGameResources_mut(), ROOT, sizeString) }
    fn getString(&mut self) -> String { BasicGameResources::getString(self.as_BasicGameResources_mut()) }
}
impl BasicGameResourcesDyn for BasicGameResources {
    fn as_BasicGameResources(&self) -> &BasicGameResources { self }
    fn as_BasicGameResources_mut(&mut self) -> &mut BasicGameResources { self }
}


