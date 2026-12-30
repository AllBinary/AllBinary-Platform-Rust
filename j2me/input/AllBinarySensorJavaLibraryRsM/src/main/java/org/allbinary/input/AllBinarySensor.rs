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
// package org.allbinary.input
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::logic::communication::log::ForcedLogUtil::ForcedLogUtil;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::java::lang::Exception::*;
use super::AllBinarySensorListener::AllBinarySensorListener;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct AllBinarySensor {
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub commonStrings: Option<Rc<RefCell<CommonStrings>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of AllBinarySensor
impl crate::java::lang::JavaCycles::JavaTrace for AllBinarySensor {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.logUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.commonStrings, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.logUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.commonStrings);
    }
}

pub static AllBinarySensor_NULL_ALLBINARY_SENSOR: crate::JavaStatic<Option<Rc<RefCell<dyn AllBinarySensorDyn>>>> = crate::JavaStatic::new(|| AllBinarySensor::new().map(|reference| reference as Rc<RefCell<dyn AllBinarySensorDyn>>));
pub static mut AllBinarySensor_max: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 100);
impl AllBinarySensorListener for AllBinarySensor {
    fn onSensorChange(&mut self) { Self::onSensorChange(self) }
}

impl AllBinarySensor {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            logUtil: None,
            commonStrings: None,
        };
        this.logUtil = LogUtil::getInstance();
        this.commonStrings = CommonStrings::getInstance();
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct()))))
    }
    

    pub fn init(&mut self) {
    }
    

    // throws Exception
    pub fn update(&mut self) {
    }
    

    pub fn setMax(mut max: i32) {
        unsafe { *AllBinarySensor_max = max.clone() };
    }
    

    pub fn getMax() -> i32 {
        return unsafe { AllBinarySensor_max.clone() }.clone();
    }
    

    pub fn getId(&mut self) -> i32 {
        return AllBinarySensor::getMax();
    }
    

    pub fn shutdown(&mut self) {
        jcall!(self.logUtil).putF(({ let java_field = jcall!(self.commonStrings).START.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("shutdown"));
    }
    

    pub fn onSensorChange(&mut self) {
        ForcedLogUtil::log(({ let java_field = jcall!(self.commonStrings).NOT_IMPLEMENTED.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())));
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn AllBinarySensorListener>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn AllBinarySensorListener>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " AllBinarySensor ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::input::AllBinarySensor::AllBinarySensorDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::input::AllBinarySensor::AllBinarySensorDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            logUtil: None,
            commonStrings: None,
        }
    }
}
pub trait AllBinarySensorDyn: std::any::Any + crate::org::allbinary::input::AllBinarySensorListener::AllBinarySensorListener {
    fn as_AllBinarySensor(&self) -> &AllBinarySensor;
    fn as_AllBinarySensor_mut(&mut self) -> &mut AllBinarySensor;
    fn init(&mut self) { AllBinarySensor::init(self.as_AllBinarySensor_mut()) }
    fn update(&mut self) { AllBinarySensor::update(self.as_AllBinarySensor_mut()) }
    fn getId(&mut self) -> i32 { AllBinarySensor::getId(self.as_AllBinarySensor_mut()) }
    fn shutdown(&mut self) { AllBinarySensor::shutdown(self.as_AllBinarySensor_mut()) }
}
impl AllBinarySensorDyn for AllBinarySensor {
    fn as_AllBinarySensor(&self) -> &AllBinarySensor { self }
    fn as_AllBinarySensor_mut(&mut self) -> &mut AllBinarySensor { self }
}


