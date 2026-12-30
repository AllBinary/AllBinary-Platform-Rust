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
// package org.allbinary.input.accelerometer
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::game::configuration::feature::Features::Features;
use crate::org::allbinary::game::configuration::feature::SensorFeatureFactory::SensorFeatureFactory;
use crate::org::allbinary::input::gyro::AllBinaryOrientationSensor::AllBinaryOrientationSensor;
use crate::java::lang::Exception::*;
use super::NoAccelerometerSensor::NoAccelerometerSensor;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct AccelerometerSensorFactory {
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of AccelerometerSensorFactory
impl crate::java::lang::JavaCycles::JavaTrace for AccelerometerSensorFactory {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
    }
    fn java_clear(&mut self) {
    }
}

pub static mut AccelerometerSensorFactory_allBinaryAccelerometerSensor: std::cell::LazyCell<Option<Rc<RefCell<dyn crate::org::allbinary::input::gyro::AllBinaryOrientationSensor::AllBinaryOrientationSensorDyn>>>> = std::cell::LazyCell::new(|| crate::org::allbinary::input::gyro::AllBinaryOrientationSensor::AllBinaryOrientationSensor_NULL_ALLBINARY_ORIENTATION_SENSOR.with(Clone::clone).clone());

impl AccelerometerSensorFactory {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
        };
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct())))
    }
    

    // throws Exception
    pub fn init() {
        let mut features: Option<Rc<RefCell<Features>>> = Features::getInstance();
        let mut sensorFeatureFactory: Option<Rc<RefCell<SensorFeatureFactory>>> = SensorFeatureFactory::getInstance();
        if jcall!(features).isFeature(({ let java_field = jcall!(sensorFeatureFactory).ORIENTATION_SENSORS.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>)) {
            { eprintln!("java.lang.Exception: {}", String::from("No Orientation Sensors")); return; }
        } else if jcall!(features).isFeature(({ let java_field = jcall!(sensorFeatureFactory).SIMULATED_ORIENTATION_SENSORS.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>)) {
            { eprintln!("java.lang.Exception: {}", String::from("No Simulation Sensors")); return; }
        } else if jcall!(features).isFeature(({ let java_field = jcall!(sensorFeatureFactory).NO_ORIENTATION.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>)) {
            unsafe { *AccelerometerSensorFactory_allBinaryAccelerometerSensor = NoAccelerometerSensor::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::input::gyro::AllBinaryOrientationSensor::AllBinaryOrientationSensorDyn>>) };
        } else {
            { eprintln!("java.lang.Exception: {}", String::from("Not Such SensorFeature")); return; }
        }
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<dyn crate::org::allbinary::input::gyro::AllBinaryOrientationSensor::AllBinaryOrientationSensorDyn>>> {
        return unsafe { AccelerometerSensorFactory_allBinaryAccelerometerSensor.clone() }.clone();
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
        }
    }
}

