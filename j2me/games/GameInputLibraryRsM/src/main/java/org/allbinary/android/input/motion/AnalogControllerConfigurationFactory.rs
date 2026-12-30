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
// package org.allbinary.android.input.motion
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::android::input::motion::event::AnalogControllerConfigurationEvent::AnalogControllerConfigurationEvent;
use crate::org::allbinary::android::input::motion::event::AnalogControllerConfigurationEventHandler::AnalogControllerConfigurationEventHandler;
use crate::org::allbinary::logic::math::ScaleFactorFactory::ScaleFactorFactory;
use crate::java::lang::Exception::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct AnalogControllerConfigurationFactory {
    pub SCALE_FACTOR: i32,
    pub SCALE_VALUE: i32,
    pub available: bool,
    pub analogControllerConfigurationEvent: Option<Rc<RefCell<AnalogControllerConfigurationEvent>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of AnalogControllerConfigurationFactory
impl crate::java::lang::JavaCycles::JavaTrace for AnalogControllerConfigurationFactory {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.analogControllerConfigurationEvent, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.analogControllerConfigurationEvent);
    }
}

pub static AnalogControllerConfigurationFactory_instance: crate::JavaStatic<Option<Rc<RefCell<AnalogControllerConfigurationFactory>>>> = crate::JavaStatic::new(|| AnalogControllerConfigurationFactory::new());

impl AnalogControllerConfigurationFactory {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<AnalogControllerConfigurationFactory>>> {
        return AnalogControllerConfigurationFactory_instance.with(Clone::clone).clone();
    }
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            SCALE_FACTOR: 0,
            SCALE_VALUE: 0,
            available: false,
            analogControllerConfigurationEvent: None,
        };
        this.SCALE_FACTOR = ({ let java_field = jcall!(ScaleFactorFactory::getInstance()).DEFAULT_SCALE_FACTOR.clone(); java_field }).clone();
        this.SCALE_VALUE = ({ let java_field = jcall!(ScaleFactorFactory::getInstance()).DEFAULT_SCALE_VALUE.clone(); java_field }).clone();
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        let this = Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())));
        jcall!(this).analogControllerConfigurationEvent = AnalogControllerConfigurationEvent::new((|java_value: Option<Rc<RefCell<_>>>| java_value.map(|reference| Rc::new(RefCell::new(Box::new(Some(reference)) as Box<dyn std::any::Any>))))(this.clone()));
        this
    }
    

    pub fn isAvailable(&mut self) -> bool {
        return self.available.clone();
    }
    

    // throws Exception
    pub fn setAvailable(&mut self, mut available: bool) {
        self.available = available.clone();
        jcall!(AnalogControllerConfigurationEventHandler::getInstance()).fireEvent(self.analogControllerConfigurationEvent.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>));
    }
}

