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
// package org.allbinary.input.gyro
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::input::AllBinarySensor::AllBinarySensor;
use crate::org::allbinary::input::NoAllBinarySensor::NoAllBinarySensor;
use crate::java::lang::Exception::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct SensorGameUpdateProcessor {
    pub inputSensor: Option<Rc<RefCell<dyn crate::org::allbinary::input::AllBinarySensor::AllBinarySensorDyn>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of SensorGameUpdateProcessor
impl crate::java::lang::JavaCycles::JavaTrace for SensorGameUpdateProcessor {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.inputSensor, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.inputSensor);
    }
}


impl SensorGameUpdateProcessor {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
            inputSensor: None,
        };
        this.inputSensor = NoAllBinarySensor::getInstance().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::input::AllBinarySensor::AllBinarySensorDyn>>);
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
    

    pub fn setInputSensor(&mut self, mut inputSensor: Option<Rc<RefCell<dyn crate::org::allbinary::input::AllBinarySensor::AllBinarySensorDyn>>>) {
        self.inputSensor = inputSensor.clone();
    }
    

    pub fn getInputSensor(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::input::AllBinarySensor::AllBinarySensorDyn>>> {
        return self.inputSensor.clone();
    }
    

    // throws Exception
    pub fn process(&mut self, mut anyType: Option<Rc<RefCell<Box<dyn std::any::Any>>>>) {
    }
    

    // throws Exception
    pub fn sendNotifications(&mut self, mut anyType: Option<Rc<RefCell<Box<dyn std::any::Any>>>>) {
    }
    

    pub fn isAnySensor(&mut self) -> bool {
        if match (&self.inputSensor, &NoAllBinarySensor::getInstance()) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            return false;
        } else {
            return true;
        }
    }
    

    pub fn setNoSensors(&mut self) {
        { let java_arguments = (NoAllBinarySensor::getInstance().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::input::AllBinarySensor::AllBinarySensorDyn>>),); self.setInputSensor(java_arguments.0) };
    }
}
pub trait SensorGameUpdateProcessorDyn: std::any::Any {
    fn as_SensorGameUpdateProcessor(&self) -> &SensorGameUpdateProcessor;
    fn as_SensorGameUpdateProcessor_mut(&mut self) -> &mut SensorGameUpdateProcessor;
    fn setInputSensor(&mut self, mut inputSensor: Option<Rc<RefCell<dyn crate::org::allbinary::input::AllBinarySensor::AllBinarySensorDyn>>>) { SensorGameUpdateProcessor::setInputSensor(self.as_SensorGameUpdateProcessor_mut(), inputSensor) }
    fn getInputSensor(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::input::AllBinarySensor::AllBinarySensorDyn>>> { SensorGameUpdateProcessor::getInputSensor(self.as_SensorGameUpdateProcessor_mut()) }
    fn process(&mut self, mut anyType: Option<Rc<RefCell<Box<dyn std::any::Any>>>>) { SensorGameUpdateProcessor::process(self.as_SensorGameUpdateProcessor_mut(), anyType) }
    fn sendNotifications(&mut self, mut anyType: Option<Rc<RefCell<Box<dyn std::any::Any>>>>) { SensorGameUpdateProcessor::sendNotifications(self.as_SensorGameUpdateProcessor_mut(), anyType) }
    fn isAnySensor(&mut self) -> bool { SensorGameUpdateProcessor::isAnySensor(self.as_SensorGameUpdateProcessor_mut()) }
    fn setNoSensors(&mut self) { SensorGameUpdateProcessor::setNoSensors(self.as_SensorGameUpdateProcessor_mut()) }
}
impl SensorGameUpdateProcessorDyn for SensorGameUpdateProcessor {
    fn as_SensorGameUpdateProcessor(&self) -> &SensorGameUpdateProcessor { self }
    fn as_SensorGameUpdateProcessor_mut(&mut self) -> &mut SensorGameUpdateProcessor { self }
}


