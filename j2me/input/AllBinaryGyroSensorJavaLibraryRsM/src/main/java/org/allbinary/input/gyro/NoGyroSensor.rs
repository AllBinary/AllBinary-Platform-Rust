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
use crate::org::allbinary::input::AllBinarySensorListener::AllBinarySensorListener;
use crate::org::allbinary::logic::math::Orientation::Orientation;
use crate::java::lang::Exception::*;
use super::AllBinaryOrientationSensor::AllBinaryOrientationSensor;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct NoGyroSensor {
    pub base: AllBinaryOrientationSensor,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of NoGyroSensor
impl crate::java::lang::JavaCycles::JavaTrace for NoGyroSensor {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
    }
}

impl AllBinarySensorListener for NoGyroSensor {
    fn onSensorChange(&mut self) { Self::onSensorChange(self) }
}

impl NoGyroSensor {
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            base: AllBinaryOrientationSensor::new_struct(),
        };
        jcall!(this.logUtil).putF(({ let java_field = jcall!(this.commonStrings).START.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(this.commonStrings).CONSTRUCTOR.clone(); java_field }).clone());
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
    

    // throws Exception
    pub fn getOrientation(&mut self) -> Option<Rc<RefCell<Orientation>>> {
        return unsafe { crate::org::allbinary::logic::math::Orientation::Orientation_NONE.clone() }.clone();
    }
    

    pub fn onSensorChange(&mut self) {
    }
}
impl std::ops::Deref for NoGyroSensor {
    type Target = AllBinaryOrientationSensor;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for NoGyroSensor {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::input::gyro::AllBinaryOrientationSensor::AllBinaryOrientationSensorDyn for NoGyroSensor {
    fn as_AllBinaryOrientationSensor(&self) -> &crate::org::allbinary::input::gyro::AllBinaryOrientationSensor::AllBinaryOrientationSensor { &self.base }
    fn as_AllBinaryOrientationSensor_mut(&mut self) -> &mut crate::org::allbinary::input::gyro::AllBinaryOrientationSensor::AllBinaryOrientationSensor { &mut self.base }
    fn getOrientation(&mut self) -> Option<Rc<RefCell<Orientation>>> { Self::getOrientation(self) }
}
impl crate::org::allbinary::input::AllBinarySensor::AllBinarySensorDyn for NoGyroSensor {
    fn as_AllBinarySensor(&self) -> &crate::org::allbinary::input::AllBinarySensor::AllBinarySensor { &self.base.base }
    fn as_AllBinarySensor_mut(&mut self) -> &mut crate::org::allbinary::input::AllBinarySensor::AllBinarySensor { &mut self.base.base }
}


