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
// package org.allbinary.game.configuration.feature
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use super::SensorFeature::SensorFeature;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct SensorFeatureFactory {
    pub NO_ORIENTATION: Option<Rc<RefCell<SensorFeature>>>,
    pub ORIENTATION_SENSORS: Option<Rc<RefCell<SensorFeature>>>,
    pub SIMULATED_ORIENTATION_SENSORS: Option<Rc<RefCell<SensorFeature>>>,
    pub YAW: Option<Rc<RefCell<SensorFeature>>>,
    pub YAW_MINUS_RIGHT_PLUS_LEFT: Option<Rc<RefCell<SensorFeature>>>,
    pub YAW_MINUS_LEFT_PLUS_RIGHT: Option<Rc<RefCell<SensorFeature>>>,
    pub PITCH: Option<Rc<RefCell<SensorFeature>>>,
    pub ROLL: Option<Rc<RefCell<SensorFeature>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of SensorFeatureFactory
impl crate::java::lang::JavaCycles::JavaTrace for SensorFeatureFactory {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.NO_ORIENTATION, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.ORIENTATION_SENSORS, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.SIMULATED_ORIENTATION_SENSORS, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.YAW, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.YAW_MINUS_RIGHT_PLUS_LEFT, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.YAW_MINUS_LEFT_PLUS_RIGHT, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.PITCH, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.ROLL, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.NO_ORIENTATION);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.ORIENTATION_SENSORS);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.SIMULATED_ORIENTATION_SENSORS);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.YAW);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.YAW_MINUS_RIGHT_PLUS_LEFT);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.YAW_MINUS_LEFT_PLUS_RIGHT);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.PITCH);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.ROLL);
    }
}

pub static SensorFeatureFactory_instance: crate::JavaStatic<Option<Rc<RefCell<SensorFeatureFactory>>>> = crate::JavaStatic::new(|| SensorFeatureFactory::new());

impl SensorFeatureFactory {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<SensorFeatureFactory>>> {
        return SensorFeatureFactory_instance.with(Clone::clone).clone();
    }
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            NO_ORIENTATION: None,
            ORIENTATION_SENSORS: None,
            SIMULATED_ORIENTATION_SENSORS: None,
            YAW: None,
            YAW_MINUS_RIGHT_PLUS_LEFT: None,
            YAW_MINUS_LEFT_PLUS_RIGHT: None,
            PITCH: None,
            ROLL: None,
        };
        this.NO_ORIENTATION = SensorFeature::new(String::from("No Orientation"));
        this.ORIENTATION_SENSORS = SensorFeature::new(String::from("Orientation Sensors"));
        this.SIMULATED_ORIENTATION_SENSORS = SensorFeature::new(String::from("Simulated Orientation Sensors"));
        this.YAW = SensorFeature::new(String::from("Yaw"));
        this.YAW_MINUS_RIGHT_PLUS_LEFT = SensorFeature::new(String::from("Yaw -Right +Left"));
        this.YAW_MINUS_LEFT_PLUS_RIGHT = SensorFeature::new(String::from("Yaw -Left +Right "));
        this.PITCH = SensorFeature::new(String::from("Pitch"));
        this.ROLL = SensorFeature::new(String::from("Roll"));
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
}

